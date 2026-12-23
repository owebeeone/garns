//! Member queries resolve the receiver's declaration and bindings. Lookup
//! failures stay relative to the requester until the referring step projects them.
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Stop},
};
use garns_kernel::{
    Category, EnvironmentId, FaultKind, Term, TermId,
    declarations::{
        kinds::{Kind, Visibility},
        model::{Entity, ScopeId, ScopeRole, SymbolId},
    },
    dependence::Dep,
};

const REQUESTER: q::Site = q::Site(0);

fn declaration(db: &Db<'_>, mut base: TermId) -> Option<SymbolId> {
    loop {
        base = match db.node(db.unalias(base)) {
            Term::Component { definition, .. } => definition,
            Term::Application { family, .. }
            | Term::PendingApplication { family, .. }
            | Term::FamilyView { family, .. } => family,
            Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } | Term::Family { symbol, .. } => {
                return Some(symbol);
            }
            _ => return None,
        };
    }
}

// Surface projects only the public contract of a module. It does not select
// a candidate merely to obtain the family-wide public names.
fn surface(db: &Db<'_>, receiver: TermId) -> Option<Eval<Fact>> {
    let symbol = declaration(db, receiver)?;
    if db.symbol(symbol).kind() != Kind::Module {
        return None;
    }
    if matches!(db.node(receiver), Term::Family { .. })
        && db.candidates.get(&symbol).is_some_and(|v| !v.is_empty())
    {
        return Some(Err(db.fail(FaultKind::FamilySurface, REQUESTER, Dep::default())));
    }
    Some(Ok(Fact::closed(db.intern(Term::Surface(receiver)))))
}

fn inside(db: &Db<'_>, mut scope: ScopeId, owner: SymbolId) -> bool {
    loop {
        let view = db.core.scope(scope);
        if view.role == ScopeRole::Owned(owner) {
            return true;
        }
        let Some(parent) = view.parent else { return false };
        scope = parent;
    }
}

// Lookup and access must agree with the member query's selected body.
// Leave the primary family intact for interface and surface queries.
async fn base_owner(
    cx: &Cx<'_, '_>,
    term: TermId,
    site: q::Site,
    env: EnvironmentId,
) -> Eval<Option<(SymbolId, EnvironmentId)>> {
    let db = cx.db();
    let term = db.unalias(term);
    match db.node(term) {
        Term::Component { instance, .. } => Ok(Some(crate::creation::owner(db, instance))),
        Term::Application { .. } => {
            let key = q::Selection { application: db.term(term) };
            let record = cx.get(key, cx.label(site, q::Phase::Source)).await;
            match &record.choice {
                q::Outcome::Known { value: (id, frame), .. } => Ok(Some((db.sid(*id), db.eid(frame.environment)))),
                q::Outcome::Failed(f) => Err(Stop::Failed(f.clone())),
                q::Outcome::Pending(p) => Err(Stop::Pending(*p)),
            }
        }
        Term::Bound { symbol, environment, .. } => Ok(Some((symbol, environment))),
        _ => Ok(declaration(db, term).map(|id| (id, env))),
    }
}

// The requester and receiver can have different bindings. Start with the
// requester's lexical environment and follow each selected base's own frame.
async fn derives(
    cx: &Cx<'_, '_>,
    mut scope: ScopeId,
    requester: EnvironmentId,
    expected: SymbolId,
) -> bool {
    enum Visit {
        Enter(SymbolId, EnvironmentId),
        Leave(SymbolId),
    }
    let db = cx.db();
    let mut todo = Vec::new();
    loop {
        let layer = db.core.scope(scope);
        if let ScopeRole::Owned(owner) = layer.role {
            todo.push(Visit::Enter(owner, requester));
        }
        let Some(parent) = layer.parent else { break };
        scope = parent;
    }
    // Diamonds can visit a declaration under distinct bindings. Cut a cycle
    // on the current path even when each turn would construct a fresh frame.
    let mut active = std::collections::HashSet::new();
    let mut seen = std::collections::HashSet::new();
    while let Some(visit) = todo.pop() {
        let (owner, env) = match visit {
            Visit::Enter(owner, env) => (owner, env),
            Visit::Leave(owner) => {
                active.remove(&owner);
                continue;
            }
        };
        if owner == expected {
            return true;
        }
        if active.contains(&owner) || !seen.insert((owner, env)) {
            continue;
        }
        let view = db.symbol(owner);
        let Some(at) = view.origin.node() else { continue };
        active.insert(owner);
        todo.push(Visit::Leave(owner));
        for spec in db.g().named(at, "base_spec") {
            let Some(base) = db.g().first(spec, "type_ref") else { continue };
            let site = db.site(base, view.members().unwrap_or(view.scope));
            if let Ok(fact) = cx.expr(site, env).await
                && let Ok(Some((parent, bound))) = base_owner(cx, fact.term, site, env).await
            {
                todo.push(Visit::Enter(parent, bound));
            }
        }
    }
    false
}

async fn lookup(
    cx: &Cx<'_, '_>,
    requester: ScopeId,
    requester_env: EnvironmentId,
    name: &str,
    owner: SymbolId,
    primary: Option<SymbolId>,
    public_only: bool,
) -> Eval<SymbolId> {
    let db = cx.db();
    let find = |id| db.symbol(id).members().and_then(|scope| db.core.names(scope).get(name));
    let missing = || {
        let detail = crate::db::Detail::Member(primary.unwrap_or(owner), db.name(name));
        db.fail_with(FaultKind::Member, REQUESTER, Dep::default(), detail)
    };
    // A specialization may supply its own member. A public parameter of
    // the primary remains available even when the selected body omits it.
    let child = find(owner)
        .or_else(|| {
            let id = find(primary?)?;
            let s = db.symbol(id);
            (s.visibility == Visibility::Public && matches!(s.entity, Entity::Formal(_))).then_some(id)
        })
        .ok_or_else(missing)?;
    if db.symbol(child).visibility != Visibility::Public {
        if public_only {
            return Err(missing());
        }
        if !inside(db, requester, owner)
            && !(db.symbol(child).visibility == Visibility::Protected && derives(cx, requester, requester_env, owner).await)
        {
            return Err(db.fail(FaultKind::Visibility, REQUESTER, Dep::default()));
        }
    }
    Ok(child)
}

// Preserve requester identity on every hop, including the cached base lookup.
pub(super) async fn inherited(
    cx: &Cx<'_, '_>,
    owner: SymbolId,
    env: EnvironmentId,
    request: impl Fn(q::Term) -> q::Member,
    caller: (ScopeId, EnvironmentId),
    lexical_site: Option<q::Site>,
    parent_key: Option<q::Member>,
) -> Option<Eval<Fact>> {
    let db = cx.db();
    let s = db.symbol(owner);
    let scope = s.members()?;
    let mut found = None;
    let node = s.origin.node()?;
    let body = db.g().first(node, "module_body").unwrap_or(node);
    let direct = db
        .g()
        .named(node, "base_spec")
        .filter_map(|spec| db.g().first(spec, "type_ref"))
        .map(|at| (at, None));
    let shared = db
        .g()
        .named(body, "shared_inherit")
        .filter(|spec| db.g().first(spec, "name").is_none())
        .filter_map(|spec| db.g().first(spec, "path").map(|at| (at, Some(spec))));
    for (at, clause) in direct.chain(shared) {
        if let Some(shared) = clause {
            // The provider's public members are reachable only through a
            // visible sharing edge, including at intermediate hops.
            let visibility = db.g().first(shared, "visibility").and_then(garns_decl::cst::first_text);
            if visibility != Some("public") {
                let (scope, requester_env) = caller;
                if !inside(db, scope, owner)
                    && !(visibility == Some("protected") && derives(cx, scope, requester_env, owner).await)
                {
                    continue;
                }
            }
        }
        let site = db.site(at, scope);
        if lexical_site == Some(site) {
            continue;
        }
        let receiver = match cx.expr(site, env).await {
            Ok(fact) => fact,
            Err(error) => return Some(Err(error)),
        };
        let base = db.unalias(receiver.term);
        let inherit = |answer| db.inherit_capture(receiver, answer);
        let parent = match base_owner(cx, base, site, env).await {
            Ok(Some((parent, _)))
                if matches!(db.node(base), Term::PendingApplication { .. })
                    && db.symbol(parent).kind() == Kind::NameAlias =>
            {
                return Some(inherit(cx.read(request(db.term(base)), site).await));
            }
            Ok(Some((parent, _))) => parent,
            // A dependent alias or nested selection may not have a
            // declaration yet. The member query preserves the symbolic
            // receiver until a concrete selection can check visibility.
            Ok(None) if db.store().contains_dependent(base) => {
                return Some(inherit(cx.read(request(db.term(base)), site).await));
            }
            Ok(None) => continue,
            Err(error) => return Some(Err(error)),
        };
        let mut key = request(db.term(base));
        // An inherited definition contributes members to the existing
        // instance. A shared component keeps its own creation identity.
        key.inherited_from = if !matches!(db.node(base), Term::Component { .. })
            && db.store().environment_instance(env).is_some()
        {
            Some(db.env(env))
        } else {
            None
        };
        let name = db.text(key.name);
        let view = db.symbol(parent);
        let child = view.members().and_then(|scope| db.core.names(scope).get(&name));
        if child.is_none()
            && !view.origin.node().is_some_and(|node| {
                let body = db.g().first(node, "module_body").unwrap_or(node);
                db.g().first(node, "base_spec").is_some()
                    || db.g().named(body, "shared_inherit").any(|spec| db.g().first(spec, "name").is_none())
            })
        {
            continue;
        }
        // An unapplied generic base can expose its lexical declarations.
        // Concrete requests below always go through selection with bindings.
        let result = if matches!(db.node(base), Term::PendingApplication { .. })
            && let Some(id) = child
        {
            if db.symbol(id).visibility != Visibility::Public
                && !(db.symbol(id).visibility == Visibility::Protected
                    && derives(cx, db.scope(key.scope), db.eid(key.requester), parent).await)
            {
                return Some(Err(db.fail(FaultKind::Visibility, site, Dep::default())));
            }
            inherit(super::symbol(cx, id, env, site).await)
        } else {
            let result = cx.read(key, site).await;
            if child.is_none()
                && let Err(Stop::Failed(f)) = &result
                && db.issue(&f.reported) == (FaultKind::Member, REQUESTER)
            {
                continue;
            }
            inherit(result)
        };
        // A diamond may expose the same checked declaration twice. A
        // distinct creation or a different captured fact must stay distinct.
        if let (Some(Ok(prior)), Ok(candidate)) = (&found, &result)
            && prior == candidate
        {
            continue;
        }
        if found.is_some() {
            return Some(Err(db.fail(FaultKind::Member, site, Dep::default())));
        }
        if result.is_ok()
            && let Some(parent) = parent_key
            && let Some(alias) = db.member_alias(key)
        {
            db.retain_member_alias(parent, alias);
        }
        found = Some(result);
    }
    found
}

fn context(db: &Db<'_>, symbol: SymbolId, parent: EnvironmentId) -> (SymbolId, EnvironmentId) {
    (symbol, db.store().owned_environment(parent, symbol, vec![]))
}

pub(crate) async fn member(cx: &Cx<'_, '_>, key: q::Member) -> Eval<Fact> {
    let db = cx.db();
    let mut base = db.unalias(db.tid(key.receiver));
    let name = db.text(key.name);
    if name == "Surface"
        && let Some(answer) = surface(db, base)
    {
        return answer;
    }
    // A declared type keeps its own member namespace, even when its target
    // is transparent for type equivalence.
    while let Term::Declared { reference, .. } = db.node(base) {
        base = db.unalias(reference);
    }
    let public_only = if let Term::Surface(inner) = db.node(base) {
        base = inner;
        true
    } else {
        false
    };
    let mut selected = None;
    let mut primary = None;
    let phase = q::Phase::Member { probe: key.probe, name: key.name };
    let missing = || db.fail(FaultKind::Member, REQUESTER, Dep::default());
    let (owner, env) = match db.node(base) {
        Term::Component { instance, definition } => {
            primary = declaration(db, definition);
            crate::creation::owner(db, instance)
        }
        Term::Application { family, arguments, .. } => {
            let symbol = declaration(db, family).ok_or_else(missing)?;
            if symbol == db.core.type_union() {
                return super::union::lookup(cx, key, family, arguments).await;
            }
            primary = Some(symbol);
            let s = db.symbol(symbol);
            // An intrinsic application has no selected member namespace (DR-9).
            let Some(node) = s.origin.node() else {
                return Err(db.fail(FaultKind::SchedulerUnsupported, REQUESTER, Dep::default()));
            };
            let at = db.site(node, s.scope);
            let record = cx.get(q::Selection { application: db.term(base) }, cx.label(at, phase)).await;
            match &record.choice {
                q::Outcome::Known { value: (id, frame), .. } => {
                    selected = Some(frame.clone());
                    (db.sid(*id), db.eid(frame.environment))
                }
                q::Outcome::Failed(f) => return Err(Stop::Failed(f.clone())),
                q::Outcome::Pending(p) => return Err(Stop::Pending(*p)),
            }
        }
        Term::Nominal { symbol, .. } => context(db, symbol, db.empty()),
        Term::Bound { symbol, environment, .. } | Term::Family { symbol, environment, .. } => {
            context(db, symbol, environment)
        }
        _ if db.store().contains_dependent(base) => {
            let name = db.store().name(&name);
            return Ok(Fact::closed(db.intern(Term::Member { receiver: base, name })));
        }
        _ => return Err(missing()),
    };
    let instance = key.inherited_from.and_then(|frame| db.store().environment_instance(db.eid(frame)));
    let env = if let Some(instance) = instance {
        db.store().component_environment(env, owner, instance)
    } else {
        env
    };
    let requester = db.scope(key.scope);
    if !public_only
        && db.symbol(owner).members().and_then(|scope| db.core.names(scope).get(&name)).is_none()
        && let Some(result) = inherited(
            cx,
            owner,
            env,
            |receiver| q::Member { receiver, ..key },
            (requester, db.eid(key.requester)),
            None,
            Some(key),
        )
        .await
    {
        return result;
    }
    let child = lookup(cx, requester, db.eid(key.requester), &name, owner, primary, public_only).await?;
    let s = db.symbol(child);
    let site = db.site(s.origin.node().ok_or_else(missing)?, s.scope);
    let reference = q::Reference {
        site,
        environment: db.env(env),
        mode: q::ReferenceMode::Symbol(db.sym(child)),
        effects: key.effects,
    };
    let answer = cx.get(reference, cx.label(site, phase.alias_body())).await;
    let result = db.decode(&answer);
    let projected = if let Some(frame) = selected {
        crate::selection::project(db, &frame, result)
    } else {
        result
    };
    if projected.is_ok() && s.kind() == Kind::NameAlias {
        db.retain_member_alias(key, child);
    }
    // D-25. A shared alias can be read by both an ordinary consumer
    // and a probe. Keep its nested member failures projectable until the
    // actual consumer. Ordinary value reads close selected-body faults.
    let forwards = matches!(db.core.scope(requester).role,
        ScopeRole::Owned(id) if db.symbol(id).kind() == Kind::NameAlias);
    if key.probe || forwards { projected } else { projected.map_err(|e| db.close(e)) }
}

// A fixed pattern may read a type through a creation or a transparent
// lexical alias. Leave computed aliases and cycles to the reference producer.
pub(super) fn pattern_instance(db: &Db<'_>, mut id: SymbolId) -> Option<SymbolId> {
    use garns_decl::{cst::after_token, declarations::references::spine};
    let mut seen = std::collections::HashSet::new();
    while db.symbol(id).kind() == Kind::NameAlias {
        let s = db.symbol(id);
        if !s.formals.is_empty() || !seen.insert(id) {
            return None;
        }
        let node = s.origin.node()?;
        if db.g().first(node, "template_requires_clause").is_some()
            || db.g().first(node, "template_requires_all_clause").is_some()
        {
            return None;
        }
        let rhs = after_token(node, "=").or_else(|| db.g().first(node, "path"))?;
        let path = spine(db.g(), rhs).ok()??;
        if !path.steps.is_empty() {
            return None;
        }
        id = db.core.lookup(path.name?, s.scope)?;
    }
    (db.symbol(id).kind() == Kind::Instance).then_some(id)
}

pub(super) async fn project_type(
    cx: &Cx<'_, '_>,
    key: q::Reference,
    id: SymbolId,
    name: &str,
    at: q::Site,
) -> Eval<Fact> {
    let db = cx.db();
    let env = super::lexical(db, id, db.eid(key.environment));
    if cx.registering() {
        // Preserve the head and member for registration identity. Selection
        // re-lowers this pattern after the registry has been completed.
        let receiver = db.intern(Term::Bound { symbol: id, environment: env, category: Category::Component });
        return crate::selection::pattern_member(db, key, receiver, name);
    }
    let decl = db.symbol(id);
    let origin = decl.origin.node().ok_or_else(|| db.fail(FaultKind::Internal, at, Dep::default()))?;
    let site = db.site(origin, decl.scope);
    let creation = q::Creation { site, environment: db.env(env), effects: false };
    let definition = crate::creation::definition(cx, creation).await?;
    if !matches!(db.node(definition), Term::Application { category: Category::Module, .. }) {
        return Err(db.fail(FaultKind::CreateDefinition, site, Dep::default()));
    }
    let member = q::Member {
        receiver: db.term(definition),
        name: db.name(name),
        scope: db.scope_id(db.loc(key.site).scope),
        requester: key.environment,
        inherited_from: None,
        probe: false,
        effects: false,
    };
    let result = db.access(Fact::closed(definition), cx.read(member, at).await, at)?;
    if !independent_type(db, result.term) {
        return Err(db.fail(FaultKind::SchedulerUnsupported, at, Dep::default()));
    }
    Ok(result)
}

// A definition view can prove a closed type such as T=Text or list[T].
// A nominal member bound to the definition (even inside a constructor)
// would lose the future instance's identity. Keep that request unsupported.
fn independent_type(db: &Db<'_>, root: TermId) -> bool {
    let store = db.store();
    if !matches!(store.category(root), Some(Category::Type | Category::Record | Category::Intent)) {
        return false;
    }
    let mut todo = vec![root];
    let mut seen = std::collections::HashSet::new();
    while let Some(id) = todo.pop() {
        let id = store.unalias(id);
        if !seen.insert(id) {
            continue;
        }
        match *store.term(id) {
            Term::Declared { target, transparent: true, .. } => todo.push(target),
            Term::Nominal { .. } | Term::Constant { .. } => {}
            Term::Family { environment, .. } if environment == store.empty_environment() => {}
            Term::Application { family, arguments, .. } => {
                todo.push(family);
                todo.extend(store.elements(arguments));
            }
            Term::Pack(items) => todo.extend(store.elements(items)),
            _ => return false,
        }
    }
    true
}
