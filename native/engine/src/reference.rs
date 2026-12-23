//! Linked lexical and member references. Environment and scope are part of identity.
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Stop, Uses},
};
use garns_decl::cst::{after_token, descendant_tokens};
use garns_kernel as k;
use k::declarations::{
    kinds::{Kind, ParameterKind as P},
    model::{Entity, FormalRole, ScopeRole, SymbolId},
    references::{Spine, Step, spine},
};
use k::{Category, Domain, EnvironmentId, Facet, FaultKind, Term, TermId, dependence::Dep};
fn category(kind: Kind) -> Category {
    match kind {
        Kind::Module
        | Kind::NameAlias
        | Kind::World
        | Kind::Package
        | Kind::Build
        | Kind::Recipe
        | Kind::Deployment
        | Kind::Profile => Category::Module,
        Kind::Concept => Category::Concept,
        Kind::Intent => Category::Intent,
        Kind::Value | Kind::EnumVariant | Kind::Member | Kind::Function => Category::Value,
        Kind::Target | Kind::ResourceKind => Category::Target,
        Kind::Record => Category::Record,
        Kind::Field => Category::Role,
        Kind::Instance => Category::Component,
        Kind::Projection => Category::Projection,
        Kind::Order => Category::Order,
        Kind::Fields => Category::Fields,
        Kind::Policy | Kind::Predicate => Category::Policy,
        _ => Category::Type,
    }
}
pub(crate) fn domain(db: &Db<'_>, id: SymbolId) -> Domain {
    let Entity::Formal(f) = &db.symbol(id).entity else { return Domain::ANY };
    Domain::only(match f.role {
        FormalRole::Pack => return Domain::ANY,
        FormalRole::Module => Category::Module,
        FormalRole::Family { .. } => Category::Family,
        FormalRole::Tagged(tag) => match tag {
            P::Type => {
                return Domain::only(Category::Type)
                    .union(Domain::only(Category::Intent))
                    .union(Domain::only(Category::Record));
            }
            P::Value => Category::Value,
            P::Intent => Category::Intent,
            P::Record => Category::Record,
            P::Component => Category::Component,
            P::Policy => Category::Policy,
            P::Target => Category::Target,
            P::Order => Category::Order,
            P::Projection => Category::Projection,
            P::Role => Category::Role,
            P::Assignments => Category::Assignments,
            P::Fields => Category::Fields,
        },
    })
}
fn lexical(db: &Db<'_>, id: SymbolId, mut env: EnvironmentId) -> EnvironmentId {
    let ScopeRole::Owned(owner) = db.core.scope(db.symbol(id).scope).role else { return db.empty() };
    let store = db.store();
    loop {
        if store.environment_owner(env) == Some(owner) {
            return env;
        }
        let Some(parent) = store.parent_environment(env) else { return env };
        env = parent;
    }
}
pub(crate) async fn symbol(cx: &Cx<'_, '_>, id: SymbolId, env: EnvironmentId, site: q::Site) -> Eval<Fact> {
    let db = cx.db();
    let s = db.symbol(id);
    if let Some(fact) = crate::expansion::builtin_symbol(db, id) {
        return Ok(fact);
    }
    if let Entity::Formal(f) = &s.entity {
        let supplied = db.store().binding(env, id);
        let mut term = match supplied {
            Some(t) => t,
            None if matches!(f.role, FormalRole::Family { .. }) => db.intern(Term::FamilyVariable {
                symbol: id,
                signature: crate::binding::signature_for(cx, id, env, site).await?,
            }),
            None if matches!(f.role, FormalRole::Pack) => db.intern(Term::DependentPack(id)),
            None => db.intern(Term::Variable { symbol: id, domain: domain(db, id) }),
        };
        if matches!(f.role, FormalRole::Family { .. })
            && supplied.is_some()
            && !matches!(db.node(term), Term::FamilyVariable { .. })
        {
            term = db.intern(Term::FamilyView {
                family: term,
                formal: id,
                signature: crate::binding::signature_for(cx, id, env, site).await?,
                environment: env,
            });
        }
        let mut uses = if matches!(f.role, FormalRole::Pack)
            && !matches!(
                db.node(term),
                Term::Pack(_) | Term::DependentPack(_) | Term::PendingExpansion { .. }
            ) {
            crate::expansion::element_root(db, id)
        } else {
            db.root(id)
        };
        if !matches!(f.role, FormalRole::Pack) {
            uses[Facet::Kind] = Dep::default();
        }
        // R1. A formal's validity follows its declared type. For a
        // value constrained by another formal, the latter's value matters.
        if !matches!(f.role, FormalRole::Pack) {
            uses[Facet::Type] = match (f.role, f.constraint) {
                (FormalRole::Tagged(P::Value), Some(node)) => {
                    let at = db.site(node, f.constraint_scope);
                    cx.expr(at, env).await?.deps[Facet::Value]
                }
                (FormalRole::Tagged(P::Value), None) => uses[Facet::Value],
                _ => Dep::default(),
            };
            uses[Facet::Validity] = uses[Facet::Type];
        }
        return Ok(Fact::new(term, uses));
    }
    let env = lexical(db, id, env);
    // A path re-export forwards an existing selection with the caller's
    // permission. Computed aliases still enter the effect-free AliasBody.
    if matches!(s.kind(), Kind::NameAlias | Kind::Shared)
        && let Some(node) = s.origin.node()
        && matches!(db.g().rule(node), "name_alias_decl" | "shared_inherit")
        && let Some(path) = db.g().first(node, "path")
    {
        let source = db.site(path, s.scope);
        if !garns_decl::declarations::references::plain_path(db.g(), path) {
            // Forwarding cannot revive an alias rejected by static admission.
            // Retain its original site so consumers share that diagnosis.
            let detail = crate::db::Detail::StaticPath(db.name(db.g().rule(node)));
            return Err(db.fail_with(FaultKind::Name, source, Dep::default(), detail));
        }
        return cx.expr(db.forwarded_site(source, site), env).await;
    }
    // A non-generic assignment to an existing instance is a path
    // re-export too. Keep computed aliases in the effect-free body.
    if s.kind() == Kind::NameAlias && s.formals.is_empty()
        && let Some(node) = s.origin.node()
        && let Some(body) = after_token(node, "=")
        && let Ok(Some(path)) = spine(db.g(), body)
        && path.steps.is_empty()
        && let Some(target) = path.name.and_then(|name| db.core.lookup(name, s.scope))
        && db.symbol(target).kind() == Kind::Instance
    {
        crate::selection::require_nullary(cx, id, env, site).await?;
        return cx.expr(db.site(body, s.scope), env).await;
    }
    if s.kind() == Kind::Instance {
        return crate::creation::request(cx, id, env, site).await;
    }
    if !s.formals.is_empty() || s.kind() == Kind::Concept {
        return Ok(Fact::closed(db.intern(Term::Family {
            symbol: id,
            environment: env,
            signature: crate::binding::signature_for(cx, id, env, site).await?,
        })));
    }
    if matches!(s.kind(), Kind::NameAlias | Kind::Type | Kind::ValueType | Kind::Intent | Kind::Record | Kind::Trait) {
        crate::selection::require_nullary(cx, id, env, site).await?;
    }
    let category = category(s.kind());
    let term = if env == db.empty() {
        Term::Nominal { symbol: id, category }
    } else {
        Term::Bound { symbol: id, environment: env, category }
    };
    let fact = Fact::closed(db.intern(term));
    definition(cx, id, env, site, fact).await
}
pub(crate) async fn definition(
    cx: &Cx<'_, '_>,
    id: SymbolId,
    env: EnvironmentId,
    site: q::Site,
    reference: Fact,
) -> Eval<Fact> {
    let db = cx.db();
    let s = db.symbol(id);
    if !matches!(s.kind(), Kind::NameAlias | Kind::Type | Kind::ValueType) {
        return Ok(reference);
    }
    let Some(node) = s.origin.node() else { return Ok(reference) };
    let Some(body) = after_token(node, "=").or_else(|| {
        if s.kind() == Kind::NameAlias {
            db.g().first(node, "path")
        } else {
            None
        }
    }) else {
        return Ok(reference);
    };
    let at = db.site(body, s.members().unwrap_or(s.scope));
    if !db.recursive.links_empty()
        && (db.recursive.back_edge(db.loc(site).at, id)
            || spine(db.g(), db.loc(site).at).ok().flatten().is_some_and(|p| {
                p.steps.is_empty() && db.recursive.back_edge(p.root, id)
            }))
    {
        return Ok(reference);
    }
    let instance = q::AliasInstance {
        declaration: q::Family { symbol: db.sym(id), environment: db.env(env) },
        body: at,
    };
    // A direct identity type names an existing resource through its
    // component. Preserve the ordinary caller's permission for that path.
    let result = if cx.effects() && recursive::identity_owner(db, id).is_some() {
        cx.expr(at, env).await
    } else {
        cx.read(q::AliasBody { instance, effects: false }, site).await
    };
    if s.kind() == Kind::NameAlias {
        let mut f = result?;
        // A lexical alias forwards its value. A completed alias application
        // is part of the target and retains its own choice and arguments.
        while let Term::Alias { reference: inner, target } = db.node(f.term) {
            if matches!(db.node(inner), Term::Application { .. }) {
                break;
            }
            f.term = target;
        }
        f.term = db.intern(Term::Alias { reference: reference.term, target: f.term });
        Ok(f)
    } else {
        // R20. A declared type fixes kind and type. Its constructor
        // arguments and member paths still come from the target.
        let mut f = result.map_err(|e| db.close(e))?;
        // A declared constraint gives the type its own identity.
        let transparent = !descendant_tokens(node).any(|token| token.text == "requires");
        f.term = db.intern(Term::Declared { reference: reference.term, target: f.term, transparent });
        for facet in [Facet::Kind, Facet::Type, Facet::Validity] {
            f.deps[facet] = Dep::default();
        }
        Ok(f)
    }
}
pub(crate) async fn reference(cx: &Cx<'_, '_>, key: q::Reference) -> Eval<Fact> {
    let db = cx.db();
    let env = db.eid(key.environment);
    let site = key.site;
    if let q::ReferenceMode::Symbol(id) = key.mode {
        return symbol(cx, db.sid(id), env, site).await;
    }
    if key.mode == q::ReferenceMode::Pattern
        && let Some(pattern) = crate::expansion::pattern(cx, key).await
    {
        return pattern;
    }
    let loc = db.loc(site);
    if key.mode == q::ReferenceMode::Ordinary && db.recursive.declared_empty_record(db, loc.at) {
        return Ok(recursive::empty_record(db));
    }
    let intrinsic = match db.g().rule(loc.at) {
        "external_resource_type" => Some("external resource"),
        "keyless_resource_type" => Some("keyless resource"),
        _ => None,
    };
    if let Some(id) = intrinsic.and_then(|name| db.core.intrinsic(name))
    {
        return symbol(cx, id, db.empty(), site).await;
    }
    if key.mode == q::ReferenceMode::Ordinary && db.recursive.null_type(loc.at)
        && let Some(null) = db.core.intrinsic("null")
    {
        return symbol(cx, null, env, site).await;
    }
    // Type positions use the same constructors as template arguments.
    if key.mode == q::ReferenceMode::Ordinary
        && db.checks_library()
        && matches!(db.g().rule(loc.at), "prefix_optional" | "optional_generic" | "type_expr")
        && let Some(value) = crate::expansion::argument(cx, site, env, false).await
    {
        return value;
    }
    let Some(mut path) = spine(db.g(), loc.at).map_err(|_| db.fail(FaultKind::Name, site, Dep::default()))?
    else {
        return crate::scalar::expression(cx, key).await;
    };
    if let q::ReferenceMode::Prefix(count) = key.mode {
        path.steps.truncate(count as usize);
    }
    let (start, initial) = crate::expansion::indexed(cx, key, &path).await;
    let result = if let Some(value) = initial {
        value
    } else if let Some(name) = path.name {
        // Base labels belong to the derived body. A label equal to its
        // definition's name must not capture that name in the base header.
        let mut binding = db.core.lookup(name, loc.scope);
        if let Some(id) = binding
            && db.symbol(id).scope == loc.scope
            && db.symbol(id).origin.node().is_some_and(|n| db.g().is(n, "base_spec"))
            && let ScopeRole::Owned(owner) = db.core.scope(loc.scope).role
            && let Some(node) = db.symbol(owner).origin.node()
            && db.g().named(node, "base_spec").any(|spec| {
                let Some(base) = db.g().first(spec, "type_ref") else { return false };
                let mut todo = vec![base];
                while let Some(part) = todo.pop() {
                    if std::ptr::eq(part, loc.at) {
                        return true;
                    }
                    todo.extend(garns_decl::cst::nodes(part));
                }
                false
            })
        {
            binding = db.core.scope(loc.scope).parent.and_then(|parent| db.core.lookup(name, parent));
        }
        match binding {
            // A creation named identity can supply the receiver inside
            // identity[identity.R]. Values and families still shadow it.
            Some(id)
                if name == "identity"
                    && matches!(path.steps.first(), Some(Step::Bracket { .. }))
                    && members::pattern_instance(db, id).is_some()
                    && let Some(builtin) = db.core.intrinsic(name) =>
            {
                symbol(cx, builtin, db.empty(), site).await
            }
            Some(id)
                if key.mode == q::ReferenceMode::Pattern
                    && let [Step::Member { name, at }] = path.steps.as_slice()
                    && let Some(instance) = members::pattern_instance(db, id) =>
            {
                return members::project_type(cx, key, instance, name, db.site(at, loc.scope)).await;
            }
            Some(id) => symbol(cx, id, env, site).await,
            None => {
                let member = |receiver| q::Member {
                    receiver,
                    name: db.name(name),
                    scope: db.scope_id(loc.scope),
                    requester: key.environment,
                    inherited_from: None,
                    probe: key.mode == q::ReferenceMode::Probe,
                    effects: key.effects,
                };
                let mut current = Some(loc.scope);
                let mut answer = None;
                while let Some(scope) = current {
                    let layer = db.core.scope(scope);
                    if let ScopeRole::Owned(owner) = layer.role {
                        answer = members::inherited(
                            cx,
                            owner,
                            env,
                            member,
                            (loc.scope, env),
                            Some(site),
                            None,
                        )
                        .await;
                        if answer.is_some() {
                            break;
                        }
                    }
                    current = layer.parent;
                }
                answer.unwrap_or_else(|| {
                    Err(db.fail_with(
                        FaultKind::Name,
                        site,
                        Dep::default(),
                        crate::db::Detail::Name(db.name(name)),
                    ))
                })
            }
        }
    } else {
        cx.expr(db.site(path.root, loc.scope), env).await
    };
    let result = segment(cx, key, &path, start, result).await;
    let result = crate::concepts::implicit(cx, key, result).await?;
    // A bare family in an inheritance clause is an application with no
    // written arguments. Bind defaults in the same frame used by member lookup.
    if key.mode == q::ReferenceMode::Ordinary
        && matches!(db.node(db.unalias(result.term)), Term::Family { .. } | Term::FamilyView { .. } | Term::FamilyVariable { .. })
        && let ScopeRole::Owned(owner) = db.core.scope(loc.scope).role
        && let Some(node) = db.symbol(owner).origin.node()
        && db.g().named(node, "base_spec").any(|spec| {
            db.g().first(spec, "type_ref").is_some_and(|base| std::ptr::eq(base, loc.at))
        })
    {
        let request = q::Apply {
            receiver: db.term(result.term),
            site,
            environment: key.environment,
            formed: None,
            effects: key.effects,
        };
        return db.through(result, cx.read(request, site).await);
    }
    if key.mode == q::ReferenceMode::Probe && db.checks_library() {
        return probe::selected_types(cx, site, result).await;
    }
    Ok(result)
}

// A projection can erase its receiver. Enforce the dependency at the
// written use, in the consumer's scope, before resolving the next suffix.
fn world_access(db: &Db<'_>, site: q::Site, fact: Fact) -> Eval<Fact> {
    let symbol = {
        let store = db.store();
        let mut t = store.unalias(fact.term);
        loop {
            match *store.term(t) {
                Term::Component { instance, .. } => break store.instance_key(instance).declaration,
                Term::Application { family, .. } | Term::PendingApplication { family, .. } => {
                    t = store.unalias(family);
                }
                Term::Family { symbol, .. } | Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } => {
                    break symbol;
                }
                _ => return Ok(fact),
            }
        }
    };
    if db.symbol(symbol).kind() == Kind::World && !db.allows_world(site) {
        return Err(db.fail(FaultKind::WorldDependency, site, Dep::default()));
    }
    Ok(fact)
}

// Resolve the remaining suffixes after the last pack index.
async fn segment<'a>(
    cx: &Cx<'_, 'a>,
    key: q::Reference,
    path: &Spine<'a>,
    start: usize,
    mut result: Eval<Fact>,
) -> Eval<Fact> {
    let db = cx.db();
    let env = db.eid(key.environment);
    let site = key.site;
    let loc = db.loc(site);
    let element = (key.mode == q::ReferenceMode::Form(None)).then_some(site);
    result = result.and_then(|f| world_access(db, site, f));
    for (pos, part) in path.steps.iter().enumerate().skip(start) {
        if key.mode == q::ReferenceMode::Probe {
            // Member and call suffixes may discard a selected application.
            // Keep any reached body error through mandatory operand checks.
            if db.checks_library() && let Ok(receiver) = result {
                result = probe::selected_types(cx, site, receiver).await;
            }
            if let Step::Runtime { at } = part && pos + 1 == path.steps.len() {
                return probe::call(cx, key, at, result).await;
            }
            // A projected member of an open receiver has no known signature.
            // Validate written operands in the mandatory-sibling path below.
            if matches!(part, Step::Bracket { .. })
                && matches!(&result, Ok(f) if matches!(db.node(db.unalias(f.term)), Term::Member { .. }))
            {
                result = Err(db.pending());
            }
        }
        // The receiver and the written operands are independently mandatory.
        // A failed receiver cannot tell us whether a bracket is an index.
        let receiver = match result {
            Ok(v) => v,
            Err(mut failure) => {
                if pos == 0
                    && let Step::Bracket { at, .. } = part
                    && let Some(len) = crate::scalar::list_length(db, db.site(path.root, loc.scope))
                {
                    let suffix = db.site(at, loc.scope);
                    if let Err(error) = crate::expansion::failed_list(cx, suffix, env, len).await {
                        failure = db.merge(failure, error);
                    }
                    result = Err(failure);
                    continue;
                }
                let operands = match part {
                    Step::Bracket { arguments, .. } => arguments.as_slice(),
                    _ => &[],
                };
                for node in operands {
                    let arg = db.site(node, loc.scope);
                    if crate::scalar::list_length(db, arg) == Some(0) {
                        // A later receiving slot could supply the missing element type.
                        continue;
                    }
                    let sibling = match crate::expansion::expand(cx, arg, env).await {
                        Ok(None) => crate::binding::form(cx, arg, env, None, env).await,
                        Ok(Some((_, fact))) => Ok(fact),
                        Err(e) => Err(e),
                    };
                    if let Err(error) = sibling {
                        failure = db.merge(failure, error);
                    }
                }
                result = Err(failure);
                continue;
            }
        };
        let t = db.unalias(receiver.term);
        result = match part {
            Step::Bracket { at, .. }
                if key.mode == q::ReferenceMode::Pattern
                    && matches!(
                        db.node(t),
                        Term::Family { .. } | Term::FamilyVariable { .. } | Term::FamilyView { .. }
                    ) =>
            {
                crate::selection::pattern_application(cx, key, t, db.site(at, loc.scope)).await
            }
            Step::Member { name, .. }
                if key.mode == q::ReferenceMode::Pattern && db.store().contains_dependent(t) =>
            {
                crate::selection::pattern_member(db, key, t, name)
            }
            Step::Member { at, name } => {
                let at = db.site(at, loc.scope);
                let member = q::Member {
                    receiver: db.term(t),
                    name: db.name(name),
                    scope: db.scope_id(loc.scope),
                    requester: key.environment,
                    inherited_from: None,
                    probe: key.mode == q::ReferenceMode::Probe,
                    effects: key.effects,
                };
                let answer = cx.read(member, at).await;
                // A successful member can erase its applied receiver from the final term.
                if answer.is_ok() && matches!(db.node(t), Term::Application { .. })
                    && !matches!(key.mode, q::ReferenceMode::Pattern | q::ReferenceMode::Probe)
                    && let Some(Step::Bracket { at, .. }) = pos.checked_sub(1).and_then(|i| path.steps.get(i))
                {
                    db.retain_receiver(at, env, t);
                }
                db.access(receiver, db.through(receiver, answer), at)
            }
            Step::Bracket { at, .. } if matches!(db.node(t), Term::PackBuiltin(_)) => {
                crate::expansion::builtin(cx, receiver, db.site(at, loc.scope), env).await
            }
            Step::Bracket { at, .. }
                if matches!(
                    db.node(t),
                    Term::Constant { .. } | Term::Variable { .. } | Term::PendingValue { .. }
                ) =>
            {
                crate::expansion::index(cx, receiver, db.site(at, loc.scope), env, element).await
            }
            Step::Bracket { at, .. } => {
                if let Some(element) = element
                    && crate::expansion::runtime_receiver(cx, t).await?
                {
                    return Err(db.fail(FaultKind::PackElementRuntime, element, Dep::default()));
                }
                let at = db.site(at, loc.scope);
                let applied = cx
                    .read(
                        q::Apply {
                            receiver: db.term(t),
                            site: at,
                            environment: key.environment,
                            formed: None,
                            effects: key.effects,
                        },
                        at,
                    )
                    .await;
                let applied = crate::concepts::consume(db, t, key.mode, applied);
                db.through(receiver, applied).map(|f| db.applied(receiver, f))
            }
            Step::Runtime { at } if garns_decl::cst::has_token(at, "(") => Err(db.fail_with(
                FaultKind::SchedulerUnsupported,
                site,
                Dep::default(),
                crate::db::Detail::RuntimeCall,
            )),
            _ => Err(db.fail(FaultKind::SchedulerUnsupported, site, Dep::default())),
        };
        result = result.and_then(|f| world_access(db, site, f));
    }
    result
}
mod members;
mod probe;
pub(crate) mod union;
pub(crate) mod recursive;
pub(crate) use members::member;
impl Db<'_> {
    pub(crate) fn pending_application(&self, family: TermId, arguments: k::PackId) -> TermId {
        self.intern(Term::PendingApplication { family, segments: vec![k::Segment::Known(arguments)] })
    }

    // R19–20. The receiver use belongs to this written expression, outside
    // the shared application whose key contains only the receiver term.
    fn applied(&self, receiver: Fact, mut value: Fact) -> Fact {
        use Facet::{Kind, Member, Shape, Type, Validity, Value};
        if receiver.deps == Uses::default() {
            return value;
        }
        let add = |v: &mut Fact, fields: &[Facet], dep: Dep| {
            for &facet in fields {
                v.deps[facet] = self.union(v.deps[facet], dep);
            }
        };
        match self.node(value.term) {
            Term::Application { .. } | Term::PendingApplication { .. } => {
                add(&mut value, &[Member], receiver.deps[Member]);
                add(&mut value, &[Value, Validity, Shape], receiver.deps[Value]);
                add(&mut value, &[Kind, Type], receiver.deps[Kind]);
            }
            Term::Alias { .. } => {
                add(&mut value, &[Value, Kind, Type, Validity, Shape, Member], receiver.deps[Member]);
            }
            Term::Declared { .. } => {
                add(&mut value, &[Member], receiver.deps[Member]);
                add(&mut value, &[Kind, Type], receiver.deps[Kind]);
            }
            _ => {}
        }
        value
    }

    pub(crate) fn root(&self, id: SymbolId) -> Uses {
        let mut store = self.store();
        let path = store.db.path(k::InputPath::Root(self.sym(id).0));
        let mut uses = Uses::default();
        for facet in [Facet::Value, Facet::Kind, Facet::Type, Facet::Member, Facet::Shape, Facet::Validity] {
            uses[facet] = store.db.atom(path, facet);
        }
        uses
    }
    pub(crate) fn owner(&self, env: EnvironmentId) -> Vec<u32> {
        let store = self.store();
        let mut out = Vec::new();
        let mut current = Some(env);
        while let Some(e) = current {
            out.extend(store.bindings(e).iter().map(|(id, _)| self.sym(*id).0));
            current = store.parent_environment(e);
        }
        out
    }
    pub(crate) fn close(&self, error: Stop) -> Stop {
        match error {
            Stop::Failed(mut f) => {
                f.reported = self.seal(f.reported);
                f.reasons = self.store().db.close(&f.reasons);
                Stop::Failed(f)
            }
            e => e,
        }
    }
    fn access(&self, r: Fact, result: Eval<Fact>, at: q::Site) -> Eval<Fact> {
        let cause = r.deps[Facet::Member];
        if result.is_err() && union::is(self, r.term) {
            return union::anchor(self, result, at, cause);
        }
        match result {
            Err(Stop::Failed(f)) if self.issue(&f.reported).1.0 == 0 => {
                let (kind, _, detail) = self.diagnostic(&f.reported);
                Err(self.fail_with(kind, at, cause, detail))
            }
            Ok(mut f) => {
                for facet in
                    [Facet::Value, Facet::Kind, Facet::Type, Facet::Member, Facet::Shape, Facet::Validity]
                {
                    f.deps[facet] = self.union(f.deps[facet], cause);
                }
                Ok(f)
            }
            e => e,
        }
    }
}
pub(crate) async fn complete(
    cx: &Cx<'_, '_>,
    family: TermId,
    arguments: k::PackId,
    env: EnvironmentId,
    uses: Vec<(SymbolId, Fact)>,
    site: q::Site,
) -> Eval<Fact> {
    let db = cx.db();
    let Term::Family { symbol: id, .. } = db.node(family) else { return Err(db.pending()) };
    if id == db.core.type_union() {
        // Union syntax has no selectable body. Keep even a dependent
        // application structural so substitution can visit every operand.
        let [(_, alternatives)] = uses.as_slice() else {
            return Err(db.fail(FaultKind::Internal, site, Dep::default()));
        };
        if db.checks_library() && db.g().is(db.loc(site).at, "type_expr")
            && let Term::Pack(pack) = db.node(alternatives.term)
            && {
                let store = db.store();
                store.elements(pack).any(|item| {
                    store.category(item).is_some_and(|kind| {
                        !matches!(kind, Category::Type | Category::Record | Category::Intent)
                    })
                })
            }
        {
            return Err(db.fail(FaultKind::ArgumentKind, site, alternatives.deps[Facet::Kind]));
        }
        return Ok(union::formed(db, family, *alternatives));
    }
    let category = category(db.symbol(id).kind());
    let app = db.intern(Term::Application { family, arguments, category });
    let mut f = Fact::closed(app);
    f.children = db.children_id(crate::projection::Children::Bindings(uses.clone()));
    if db.store().contains_dependent(app) {
        // Known argument count does not imply a selectable application.
        // Preserve the original pack for rebinding without entering a body.
        let payload = uses.iter().fold(Dep::default(), |d, (_, v)| db.union(d, v.deps[Facet::Value]));
        f.term = db.pending_application(family, arguments);
        for facet in [Facet::Value, Facet::Validity, Facet::Shape, Facet::Member] {
            f.deps[facet] = payload;
        }
        return Ok(f);
    }
    if category == Category::Concept {
        return crate::concepts::complete(cx, app, &uses, site).await;
    }
    let module = matches!(
        db.symbol(id).kind(),
        Kind::Module | Kind::World | Kind::Build | Kind::Deployment | Kind::Recipe | Kind::Profile
    );
    let kind = db.symbol(id).kind();
    let defined = matches!(kind, Kind::NameAlias | Kind::Type | Kind::ValueType | Kind::Intent)
        && db.symbol(id).origin.node().is_some();
    // Whole-library validation needs the actual record or trait owner and its
    // bindings even when no expression explicitly reads a member.
    let select = module || defined || (matches!(kind, Kind::Record | Kind::Trait) && db.checks_library() && !cx.registering());
    if select {
        if cx.registering() {
            return Err(db.fail(FaultKind::SchedulerUnsupported, site, Dep::default()));
        }
        let result =
            cx.get(q::Selection { application: db.term(app) }, cx.label(site, q::Phase::Source)).await;
        match &result.choice {
            q::Outcome::Known { value: (selected, frame), deps } => {
                f.deps = *deps;
                if defined {
                    // R19–20. The body uses the selected bindings. Project
                    // those into the primary before visiting the caller's
                    // bindings. The alias adds choice evidence to its body.
                    let raw = definition(cx, db.sid(*selected), db.eid(frame.environment), site, f).await;
                    let projected = crate::selection::project(db, frame, raw).map(|v| db.applied(f, v));
                    return db.anchor(db.substitute(projected, &uses), site);
                }
            }
            q::Outcome::Failed(error) => {
                return db.anchor(db.substitute(Err(Stop::Failed(error.clone())), &uses), site);
            }
            q::Outcome::Pending(_) => {
                // Closed arguments may still leave an unresolved guard.
                // Preserve the original family for rebinding, without
                // publishing the possible winner's members.
                f.term = db.pending_application(family, arguments);
            }
        }
    }
    // R19 keeps the payload separate from the reason for member choice.
    if select {
        let payload = uses.iter().fold(Dep::default(), |d, (_, v)| db.union(d, v.deps[Facet::Value]));
        // Argument children already use caller coordinates.
        let mut result = db.immediate(Ok(f), &db.roots(&uses))?;
        for facet in [Facet::Value, Facet::Validity, Facet::Shape] {
            result.deps[facet] = payload;
        }
        return Ok(result);
    }
    let raw = definition(cx, id, env, site, f).await;
    db.anchor(db.substitute(raw, &uses), site)
}
