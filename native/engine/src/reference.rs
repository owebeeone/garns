//! Linked lexical and member references. Environment and scope are part of identity.
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Stop, Uses},
};
use garns_decl::cst::{after_token, descendant_tokens};
use garns_kernel as k;
use k::declarations::{
    kinds::{Kind, ParameterKind as P},
    model::{Entity, FormalRole, Id, ScopeRole, SymbolId},
    references::{Step, spine},
};
use k::{Category, Domain, EnvironmentId, Facet, FaultKind, Term, TermId, dependence::Dep};
fn category(kind: Kind) -> Category {
    match kind {
        Kind::Module | Kind::NameAlias | Kind::World | Kind::Package => Category::Module,
        Kind::Concept => Category::Concept,
        Kind::Intent => Category::Intent,
        Kind::Value | Kind::Member | Kind::Function => Category::Value,
        Kind::Target => Category::Target,
        Kind::Policy => Category::Policy,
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
            P::Type => Category::Type,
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
pub(crate) fn signature(db: &Db<'_>, id: SymbolId, env: EnvironmentId) -> Eval<k::SignatureId> {
    let mut formals = Vec::new();
    for &symbol in &db.symbol(id).formals {
        let Entity::Formal(f) = &db.symbol(symbol).entity else {
            return Err(db.fail(FaultKind::Internal, q::Site(0), Dep::default()));
        };
        let site = |node| {
            db.intern(Term::PendingValue { syntax: db.site(node, f.constraint_scope).0, environment: env })
        };
        let slot = match f.role {
            FormalRole::Pack => k::Slot::Pack,
            _ => k::Slot::Fixed {
                domain: domain(db, symbol),
                constraint: f.constraint.map(site),
                default: f.default.map(site),
                family: if matches!(f.role, FormalRole::Family { .. }) {
                    Some(signature(db, symbol, env)?)
                } else {
                    None
                },
            },
        };
        let constraint_spelling = f.constraint.map(|at| {
            db.store().constraint_spelling(descendant_tokens(at).map(|t| (t.kind, t.text.clone())).collect())
        });
        formals.push(k::Formal { symbol, slot, constraint_spelling });
    }
    Ok(db.store().signature(k::Signature { formals }))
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
    if let Entity::Formal(f) = &s.entity {
        let supplied = db.store().binding(env, id);
        let mut term = match supplied {
            Some(t) => t,
            None if matches!(f.role, FormalRole::Pack) => db.intern(Term::DependentPack(id)),
            None => db.intern(Term::Variable { symbol: id, domain: domain(db, id) }),
        };
        if matches!(f.role, FormalRole::Family { .. }) && supplied.is_some() {
            term = db.intern(Term::FamilyView {
                family: term,
                formal: id,
                signature: signature(db, id, env)?,
                environment: env,
            });
        }
        let mut uses = db.root(id);
        if !matches!(f.role, FormalRole::Pack) {
            uses[Facet::Kind] = Dep::default();
        }
        if !matches!(f.role, FormalRole::Tagged(P::Value)) || f.constraint.is_some() {
            uses[Facet::Type] = Dep::default();
        } else {
            uses[Facet::Type] = uses[Facet::Value];
        }
        return Ok(Fact::new(term, uses));
    }
    let env = lexical(db, id, env);
    if !s.formals.is_empty() {
        return Ok(Fact::closed(db.intern(Term::Family {
            symbol: id,
            environment: env,
            signature: signature(db, id, env)?,
        })));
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
async fn definition(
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
    let Some(body) = s.origin.node().and_then(|node| after_token(node, "=")) else { return Ok(reference) };
    let at = db.site(body, s.members().unwrap_or(s.scope));
    let instance = q::AliasInstance {
        declaration: q::Family { symbol: db.sym(id), environment: db.env(env) },
        body: at,
    };
    let result = cx.read(q::AliasBody { instance, effects: false }, site).await;
    if s.kind() == Kind::NameAlias {
        let mut f = result?;
        f.term = db.intern(Term::Alias { reference: reference.term, target: db.unalias(f.term) });
        Ok(f)
    } else {
        let f = result.map_err(|e| db.close(e))?;
        Ok(Fact::closed(db.intern(Term::Declared {
            reference: reference.term,
            target: f.term,
            transparent: true,
        })))
    }
}
pub(crate) async fn reference(cx: &Cx<'_, '_>, key: q::Reference) -> Eval<Fact> {
    let db = cx.db();
    let env = db.eid(key.environment);
    let site = key.site;
    if let q::ReferenceMode::Symbol(id) = key.mode {
        return symbol(cx, db.sid(id), env, site).await;
    }
    let loc = db.loc(site);
    let Some(path) = spine(db.g(), loc.at).map_err(|_| db.fail(FaultKind::Name, site, Dep::default()))?
    else {
        return crate::scalar::expression(cx, site, env).await;
    };
    let mut result = if let Some(name) = path.name {
        match db.core.lookup(name, loc.scope) {
            Some(id) => symbol(cx, id, env, site).await,
            None => Err(db.fail(FaultKind::Name, site, Dep::default())),
        }
    } else {
        cx.expr(db.site(path.root, loc.scope), env).await
    };
    for part in path.steps {
        // The receiver and the written operands are independently mandatory.
        // A failed receiver cannot tell us whether a bracket is an index.
        let receiver = match result {
            Ok(v) => v,
            Err(mut failure) => {
                let operands = match part {
                    Step::Bracket { arguments, .. } => arguments,
                    Step::PackIndex { index, .. } => vec![index],
                    _ => vec![],
                };
                for node in operands {
                    let arg = db.site(node, loc.scope);
                    let sibling = match crate::expansion::expand(cx, arg, env).await {
                        Ok(None) => cx.expr(arg, env).await.map(|_| ()),
                        Ok(Some(_)) => Ok(()),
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
            Step::Member { at, name } => {
                let at = db.site(at, loc.scope);
                let member = q::Member {
                    receiver: db.term(t),
                    name: db.name(name),
                    scope: q::Scope(loc.scope.index() as u32),
                    probe: key.mode == q::ReferenceMode::Probe,
                    effects: key.effects,
                };
                let answer = cx.read(member, at).await;
                db.access(receiver, db.through(receiver, answer), at)
            }
            Step::PackIndex { at, .. } => {
                crate::expansion::index(cx, receiver, db.site(at, loc.scope), env, true).await
            }
            Step::Bracket { at, .. }
                if matches!(
                    db.node(t),
                    Term::Constant { .. } | Term::Variable { .. } | Term::PendingValue { .. }
                ) =>
            {
                crate::expansion::index(cx, receiver, db.site(at, loc.scope), env, false).await
            }
            Step::Bracket { at, .. } => {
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
                db.through(receiver, applied)
            }
            _ => Err(db.fail(FaultKind::SchedulerUnsupported, site, Dep::default())),
        };
    }
    result
}
pub(crate) async fn member(cx: &Cx<'_, '_>, key: q::Member) -> Eval<Fact> {
    let db = cx.db();
    let t = db.tid(key.receiver);
    let name = db.text(key.name);
    let at = q::Site(0);
    if name == "Surface" {
        return Ok(Fact::closed(db.intern(Term::Surface(t))));
    }
    let mut selected = None;
    let (owner, env) = match db.node(t) {
        Term::Application { family, .. } => {
            let Term::Family { symbol, .. } = db.node(family) else { return Err(db.pending()) };
            let s = db.symbol(symbol);
            let site = db.site(
                s.origin.node().ok_or_else(|| db.fail(FaultKind::Member, at, Dep::default()))?,
                s.scope,
            );
            let record = cx
                .get(
                    q::Selection { application: db.term(t) },
                    cx.label(site, q::Phase::Member { probe: key.probe, name: key.name }),
                )
                .await;
            match &record.choice {
                q::Outcome::Known { value: (id, frame), .. } => {
                    selected = Some(frame.clone());
                    (db.sid(*id), db.eid(frame.environment))
                }
                q::Outcome::Failed(f) => return Err(Stop::Failed(f.clone())),
                q::Outcome::Pending(p) => return Err(Stop::Pending(*p)),
            }
        }
        Term::Bound { symbol, environment, .. } => (symbol, environment),
        Term::Nominal { symbol, .. } => (symbol, db.empty()),
        Term::Family { symbol, environment, .. } => {
            (symbol, db.store().owned_environment(environment, symbol, vec![]))
        }
        Term::Variable { .. } | Term::Member { .. } => return Err(db.pending()),
        _ => return Err(db.fail(FaultKind::Member, at, Dep::default())),
    };
    let Some(child) = db.symbol(owner).members().and_then(|scope| db.core.names(scope).get(&name)) else {
        return Err(db.fail(FaultKind::Member, at, Dep::default()));
    };
    let s = db.symbol(child);
    let site = s
        .origin
        .node()
        .map(|v| db.site(v, s.scope))
        .ok_or_else(|| db.fail(FaultKind::Member, at, Dep::default()))?;
    let result = cx
        .read(
            q::Reference {
                site,
                environment: db.env(env),
                mode: q::ReferenceMode::Symbol(db.sym(child)),
                effects: key.effects,
            },
            site,
        )
        .await;
    if let Some(frame) = selected { crate::selection::project(db, &frame, result) } else { result }
}
impl Db<'_> {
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
    fn close(&self, error: Stop) -> Stop {
        match error {
            Stop::Failed(mut f) => {
                f.reasons = self.store().db.close(&f.reasons);
                Stop::Failed(f)
            }
            e => e,
        }
    }
    fn access(&self, r: Fact, result: Eval<Fact>, at: q::Site) -> Eval<Fact> {
        let cause = r.deps[Facet::Member];
        match result {
            Err(Stop::Failed(f)) if self.issue(&f.reported).1.0 == 0 => {
                Err(self.fail(self.fault(&f.reported), at, cause))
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
    let category = category(db.symbol(id).kind());
    let app = db.intern(Term::Application { family, arguments, category });
    let mut f = Fact::closed(app);
    f.children = db.children_id(crate::projection::Children::Bindings(uses.clone()));
    if db.symbol(id).kind() == Kind::Module && !db.store().contains_dependent(app) {
        let result =
            cx.get(q::Selection { application: db.term(app) }, cx.label(site, q::Phase::Source)).await;
        match &result.choice {
            q::Outcome::Known { deps, .. } => {
                f.deps = *deps;
            }
            q::Outcome::Failed(error) => {
                return db.anchor(db.substitute(Err(Stop::Failed(error.clone())), &uses), site);
            }
            q::Outcome::Pending(o) => return Err(Stop::Pending(*o)),
        }
    }
    // R19 keeps the payload separate from the reason for member choice.
    if db.symbol(id).kind() == Kind::Module {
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
