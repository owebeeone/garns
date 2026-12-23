//! A creation is shared at its declaration in its lexical environment.
//! Instance paths distinguish the same declaration under different parents.
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Stop},
};
use garns_decl::{
    cst::first_text,
    declarations::{
        kinds::Kind,
        model::{ScopeId, ScopeRole, SymbolId},
    },
};
use garns_kernel::{
    Category, EnvironmentId, FaultKind, InstanceId, InstanceKey, Term, TermId, dependence::Dep,
};
use std::collections::HashSet;

type Owner = (SymbolId, EnvironmentId);

pub(crate) fn owner(db: &Db<'_>, instance: InstanceId) -> Owner {
    let mut store = db.store();
    let key = store.instance_key(instance);
    (key.declaration, store.component_environment(key.environment, key.declaration, instance))
}

pub(crate) async fn request(cx: &Cx<'_, '_>, id: SymbolId, env: EnvironmentId, site: q::Site) -> Eval<Fact> {
    let db = cx.db();
    let decl = db.symbol(id);
    let at = decl.origin.node().ok_or_else(|| db.fail(FaultKind::Internal, site, Dep::default()))?;
    let key = q::Creation { site: db.site(at, decl.scope), environment: db.env(env), effects: cx.effects() };
    // Deny before lookup, even when an ordinary request already completed.
    if let Err(error) = permit(key) {
        // A member query only knows the declaration site. Its caller owns
        // the written member access that anchors this denial.
        return if site == key.site { Err(error) } else { db.anchor(Err(error), site) };
    }
    cx.read(key, site).await
}

pub(crate) async fn definition(cx: &Cx<'_, '_>, key: q::Creation) -> Eval<TermId> {
    let db = cx.db();
    let loc = db.loc(key.site);
    let target = db
        .g()
        .first(loc.at, "type_ref")
        .ok_or_else(|| db.fail(FaultKind::Internal, key.site, Dep::default()))?;
    let fact = cx.expr(db.site(target, loc.scope), db.eid(key.environment)).await?;
    let term = db.unalias(fact.term);
    if !matches!(
        db.node(term),
        Term::Family { .. }
            | Term::Nominal { category: Category::Module, .. }
            | Term::Bound { category: Category::Module, .. }
    ) {
        return Ok(term);
    }
    let apply = q::Apply {
        receiver: db.term(term),
        environment: key.environment,
        site: key.site,
        formed: None,
        effects: key.effects,
    };
    Ok(db.unalias(cx.read(apply, key.site).await?.term))
}

async fn selected(cx: &Cx<'_, '_>, application: TermId, site: q::Site) -> Eval<Owner> {
    let db = cx.db();
    let selection = q::Selection { application: db.term(application) };
    let result = cx.get(selection, cx.label(site, q::Phase::Source)).await;
    match &result.choice {
        q::Outcome::Known { value: (id, frame), .. } => Ok((db.sid(*id), db.eid(frame.environment))),
        q::Outcome::Failed(f) => Err(Stop::Failed(f.clone())),
        q::Outcome::Pending(_) => Err(db.fail(FaultKind::SchedulerUnsupported, site, Dep::default())),
    }
}

fn permit(key: q::Creation) -> Eval<()> {
    key.permission().map_err(|reported| {
        Stop::Failed(q::FailureReport {
            reasons: q::Failure::one(reported.clone(), Dep::default()),
            reported,
        })
    })
}

pub(crate) async fn produce(cx: &Cx<'_, '_>, key: q::Creation) -> Eval<Fact> {
    let db = cx.db();
    let failure = |kind| db.fail(kind, key.site, Dep::default());
    permit(key)?;
    let loc = db.loc(key.site);
    let symbol = db
        .g()
        .first(loc.at, "name")
        .and_then(first_text)
        .and_then(|name| db.core.names(loc.scope).get(name))
        .ok_or_else(|| failure(FaultKind::Internal))?;
    let definition = definition(cx, key).await?;
    if db.store().contains_dependent(definition) {
        // A library checks open declarations too. Do not allocate or publish
        // a concrete instance for a symbolic creation.
        if db.checks_library() {
            return Ok(Fact::closed(definition));
        }
        return Err(failure(FaultKind::SchedulerUnsupported));
    }
    let Term::Application { family, .. } = db.node(definition) else {
        return Err(failure(FaultKind::CreateDefinition));
    };
    // Intrinsic applications complete without a selectable declaration (DR-9).
    if let Term::Family { symbol, .. } = db.node(db.unalias(family))
        && db.symbol(symbol).origin.node().is_none()
    {
        return Err(failure(FaultKind::SchedulerUnsupported));
    }
    let (declaration, environment) = selected(cx, definition, key.site).await?;
    closed(cx, key.site, (declaration, environment)).await?;
    validate(db, loc.scope, db.symbol(declaration).kind()).map_err(failure)?;

    // The selected environment contains definition bindings. The request
    // environment carries the owning instance, even for a file-scope target.
    let mut store = db.store();
    let role_owner = store.environment_instance(db.eid(key.environment));
    let parent = role_owner.map_or_else(|| store.root_creation(), |id| store.instance_key(id).creation);
    let creation = store.creation(parent, symbol);
    drop(store);
    let instance = db
        .new_instance(
            InstanceKey { declaration, environment, creation, surface: false, role_owner },
            Some(key),
        )
        .map_err(failure)?;
    // Allocate named base views in declaration order before exposing this
    // instance to member requests. Whichever query happens to run first
    // must not decide the canonical address of a shared diamond origin.
    let selected = db.symbol(declaration);
    if let Some(at) = selected.origin.node()
        && let Some(scope) = selected.members()
    {
        for spec in db.g().named(at, "base_spec") {
            let Some(name) = db.g().first(spec, "name").and_then(first_text) else { continue };
            let Some(view) = db.core.names(scope).get(name) else { continue };
            if db.symbol(view).origin.node().is_some_and(|node| std::ptr::eq(node, spec)) {
                let (_, frame) = owner(db, instance);
                request(cx, view, frame, key.site).await?;
            }
        }
    }
    Ok(Fact::closed(db.intern(Term::Component { instance, definition })))
}

fn validate(db: &Db<'_>, mut scope: ScopeId, target: Kind) -> Result<(), FaultKind> {
    use Kind::{Build, Deployment, Module, World};
    if !matches!(target, Module | World | Build | Deployment) {
        return Err(FaultKind::CreateDefinition);
    }
    while let ScopeRole::Owned(id) = db.core.scope(scope).role {
        let owner = db.symbol(id);
        match owner.kind() {
            Module | World | Build | Deployment => {
                return match (target, owner.kind()) {
                    (World, Module | World) => Err(FaultKind::WorldDependency),
                    (Build | Deployment, _) => Err(FaultKind::ConsumerCreation),
                    (Module, Build | Deployment) => Err(FaultKind::ConfigurationKind),
                    _ => Ok(()),
                };
            }
            _ => scope = owner.scope,
        }
    }
    Ok(())
}

// Inspect captured inputs transitively. A family value exposes its own
// formal interface, so only its enclosing declarations must be bound.
async fn closed(cx: &Cx<'_, '_>, site: q::Site, root: Owner) -> Eval<()> {
    #[derive(Clone, Copy, Eq, Hash, PartialEq)]
    enum Input {
        Frame(Owner),
        Value(TermId),
    }
    use Input::{Frame, Value};
    let db = cx.db();
    let open = || db.fail(FaultKind::SchedulerUnsupported, site, Dep::default());
    let parent = |id, env| match db.core.scope(db.symbol(id).scope).role {
        ScopeRole::Owned(id) => Some(Frame((id, env))),
        _ => None,
    };
    let mut visited = HashSet::new();
    let mut todo = vec![Frame(root)];
    while let Some(input) = todo.pop() {
        if !visited.insert(input) {
            continue;
        }
        db.store().frame(0).map_err(|e| db.fail(e.kind, site, Dep::default()))?;
        let term = match input {
            Frame((symbol, env)) => {
                let store = db.store();
                for &formal in &db.symbol(symbol).formals {
                    todo.push(Value(store.binding(env, formal).ok_or_else(open)?));
                }
                todo.extend(parent(symbol, env));
                continue;
            }
            Value(term) => term,
        };
        if db.store().contains_dependent(term) {
            return Err(open());
        }
        match db.node(term) {
            Term::Nominal { symbol, .. } => todo.push(Frame((symbol, db.empty()))),
            Term::Bound { symbol, environment, .. } => todo.push(Frame((symbol, environment))),
            Term::Family { symbol, environment, .. } => todo.extend(parent(symbol, environment)),
            Term::FamilyView { family, formal, environment, .. } => {
                todo.push(Value(family));
                todo.extend(parent(formal, environment));
            }
            Term::Application { family, arguments, category } => {
                todo.push(Value(family));
                todo.extend(db.store().elements(arguments).map(Value));
                if matches!(category, Category::Module | Category::Component) {
                    todo.push(Frame(selected(cx, term, site).await?));
                }
            }
            Term::Component { definition, .. } | Term::Surface(definition) => todo.push(Value(definition)),
            Term::Alias { reference, target } | Term::Declared { reference, target, .. } => {
                todo.extend([Value(reference), Value(target)]);
            }
            Term::Pack(pack) => todo.extend(db.store().elements(pack).map(Value)),
            Term::Sequence { fixed, tail } => {
                todo.extend(db.store().elements(fixed).map(Value));
                todo.extend(tail.map(Value));
            }
            Term::Constant { ty, .. } => todo.push(Value(ty)),
            Term::PackBuiltin(_) => {}
            _ => return Err(open()),
        }
    }
    Ok(())
}
