use crate::projection::Children;
// One linked program. The runtime is the sole owner of completed answers.
use crate::{catalogue as q, driver::Answer};
use garns_decl::cst::{Grammar, first_text, position};
use garns_kernel as k;
use garns_syntax::Value;
use k::declarations::{
    Core,
    model::{Id, ScopeId, Symbol, SymbolId},
};
use k::{
    EnvironmentId, FaultKind, TermId,
    dependence::{Dep, Facets},
    execution::{Runtime, TaskContext},
    intern::{Interner, Map, map},
};
use std::{
    cell::{Cell, RefCell, RefMut},
    rc::Rc,
};
pub type Uses = Facets<Dep>;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) struct Fact {
    pub term: TermId,
    pub deps: Uses,
    pub(crate) children: u32,
}
impl Fact {
    pub fn new(term: TermId, deps: Uses) -> Self {
        Self { term, deps, children: 0 }
    }
    pub fn closed(term: TermId) -> Self {
        Self::new(term, Uses::default())
    }
}
#[derive(Clone)]
pub(crate) enum Stop {
    Failed(q::FailureReport),
    Pending(q::Obligations),
}
pub(crate) type Eval<T> = Result<T, Stop>;
#[derive(Clone, Copy)]
pub struct Located<'a> {
    pub at: &'a Value,
    pub scope: ScopeId,
}
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Scalar {
    Int(i64),
    Bool(bool),
    Text(String),
    List(Vec<TermId>),
}
type SiteKey<'a> = (ScopeId, &'a str, usize, usize);
#[derive(Default)]
struct Ids<'a> {
    sites: Map<SiteKey<'a>, q::Site>,
    locations: Vec<Located<'a>>,
    terms: Interner<(TermId, u32)>,
    envs: Interner<EnvironmentId>,
    names: Interner<String>,
    numbers: Interner<Scalar>,
    data: Interner<Rc<crate::selection::Data>>,
    trees: Interner<Rc<Children>>,
    packs: Interner<k::PackId>,
    signatures: Interner<k::SignatureId>,
    slots: Interner<k::Slot>,
    faults: Interner<(FaultKind, q::Site)>,
}
pub struct Db<'a> {
    pub core: Core<'a>,
    pub(crate) candidates: Map<SymbolId, Vec<SymbolId>>,
    inner: RefCell<k::Store>,
    ids: RefCell<Ids<'a>>,
    runtime: RefCell<Runtime<q::AnyKey, Answer>>,
}
impl<'a> Db<'a> {
    pub fn new(mut core: Core<'a>, max_depth: usize) -> Result<Self, String> {
        let mut candidates: Map<_, Vec<_>> = map();
        let mut declarations = std::collections::VecDeque::from(core.specialization_sources());
        while let Some((node, scope, file)) = declarations.pop_front() {
            let Some(name) = core.grammar().first(node, "type_ref").and_then(first_text) else {
                return Err("missing family".into());
            };
            let Some(mut primary) = core.lookup(name, scope) else {
                return Err(format!("unknown family {name}"));
            };
            if let Some(header) = core.grammar().first(node, "type_ref")
                && let Ok(Some(path)) = k::declarations::references::spine(core.grammar(), header)
            {
                for part in path.steps {
                    let k::declarations::references::Step::Member { name, .. } = part else { break };
                    primary = core
                        .symbol(primary)
                        .members()
                        .and_then(|scope| core.names(scope).get(name))
                        .ok_or("missing specialization receiver")?;
                }
            }
            let target = core.symbol(primary);
            if target.kind() == k::declarations::kinds::Kind::NameAlias
                && target.formals.is_empty()
                && let Some(rhs) = target
                    .origin
                    .node()
                    .and_then(|n| garns_decl::cst::after_token(n, "="))
                    .and_then(first_text)
                && let Some(id) = core.lookup(rhs, target.scope)
            {
                primary = id;
            }
            let (id, items) =
                core.collect_specialization(node, scope, file, primary).map_err(|e| e.what.to_string())?;
            candidates.entry(primary).or_default().push(id);
            declarations.extend(items);
        }
        Ok(Self {
            core,
            candidates,
            inner: RefCell::new(k::Store::new(max_depth).map_err(|e| e.message)?),
            ids: RefCell::default(),
            runtime: RefCell::default(),
        })
    }
    pub fn metrics(&self) -> (k::StoreMetrics, k::execution::Metrics, [u64; 7]) {
        let c = self.core.counters();
        (
            self.store().metrics(),
            self.runtime.borrow().metrics(),
            [
                c.lookups.get(),
                c.provenance.get(),
                c.files_linked.get(),
                c.ancestry.get(),
                c.bindings.get(),
                c.pack_lookups.get(),
                c.specialization_nodes.get(),
            ],
        )
    }
    pub fn store(&self) -> RefMut<'_, k::Store> {
        self.inner.borrow_mut()
    }
    pub fn g(&self) -> Grammar<'a> {
        self.core.grammar()
    }
    pub fn site(&self, at: &'a Value, scope: ScopeId) -> q::Site {
        let (start, end) = match at {
            Value::Tree(t) => t.container.or(t.span).map_or((0, 0), |s| (s.start.offset, s.end.offset)),
            Value::Token(t) => (t.span.start.offset, t.span.end.offset),
        };
        let key = (scope, self.g().rule(at), start, end);
        let mut ids = self.ids.borrow_mut();
        if let Some(&id) = ids.sites.get(&key) {
            return id;
        }
        ids.locations.push(Located { at, scope });
        let id = q::Site(ids.locations.len() as u32);
        ids.sites.insert(key, id);
        id
    }
    pub fn loc(&self, id: q::Site) -> Located<'a> {
        self.ids.borrow().locations[id.0 as usize - 1]
    }
    pub fn symbol(&self, id: SymbolId) -> &Symbol<'a> {
        self.core.symbol(id)
    }
    pub fn sid(&self, s: q::Symbol) -> SymbolId {
        SymbolId::from_index(s.0 as usize)
    }
    pub fn sym(&self, s: SymbolId) -> q::Symbol {
        q::Symbol(s.index() as u32)
    }
    pub fn tid(&self, t: q::Term) -> TermId {
        self.ids.borrow().terms.get(t.0).0
    }
    pub fn term(&self, t: TermId) -> q::Term {
        q::Term(self.ids.borrow_mut().terms.intern((t, 0)).0)
    }
    pub fn env(&self, e: EnvironmentId) -> q::Environment {
        q::Environment::Linked(self.ids.borrow_mut().envs.intern(e).0)
    }
    pub fn eid(&self, e: q::Environment) -> EnvironmentId {
        let (q::Environment::Linked(i) | q::Environment::Registering(i)) = e;
        *self.ids.borrow().envs.get(i)
    }
    pub fn empty(&self) -> EnvironmentId {
        self.store().empty_environment()
    }
    pub fn name(&self, n: &str) -> q::Name {
        q::Name(self.ids.borrow_mut().names.intern(n.to_owned()).0)
    }
    pub fn text(&self, n: q::Name) -> String {
        self.ids.borrow().names.get(n.0).clone()
    }
    pub fn node(&self, t: TermId) -> k::Term {
        self.store().term(t).clone()
    }
    pub fn intern(&self, t: k::Term) -> TermId {
        self.store().intern(t)
    }
    pub fn unalias(&self, t: TermId) -> TermId {
        self.store().unalias(t)
    }
    pub(crate) fn signature_id(&self, id: k::SignatureId) -> q::SignatureId {
        q::SignatureId(self.ids.borrow_mut().signatures.intern(id).0)
    }
    pub(crate) fn signature(&self, id: q::SignatureId) -> k::SignatureId {
        *self.ids.borrow().signatures.get(id.0)
    }
    pub(crate) fn slot_id(&self, slot: k::Slot) -> q::SlotId {
        q::SlotId(self.ids.borrow_mut().slots.intern(slot).0)
    }
    pub(crate) fn slot(&self, id: q::SlotId) -> k::Slot {
        self.ids.borrow().slots.get(id.0).clone()
    }
    pub(crate) fn pack_id(&self, id: k::PackId) -> q::Pack {
        q::Pack(self.ids.borrow_mut().packs.intern(id).0)
    }
    pub fn pid(&self, p: q::Pack) -> k::PackId {
        *self.ids.borrow().packs.get(p.0)
    }
    pub fn scalar(&self, t: TermId) -> Option<Scalar> {
        if let k::Term::Constant { value, .. } = self.node(self.unalias(t)) {
            Some(self.ids.borrow().numbers.get(value.0).clone())
        } else {
            None
        }
    }
    pub(crate) fn constant(&self, v: Scalar) -> Eval<TermId> {
        let name = match v {
            Scalar::Int(_) => "Integer",
            Scalar::Bool(_) => "Boolean",
            Scalar::Text(_) => "Text",
            Scalar::List(_) => "list",
        };
        let symbol = self
            .core
            .intrinsic(name)
            .ok_or_else(|| self.fail(FaultKind::Name, q::Site(0), Dep::default()))?;
        let ty = self.intern(k::Term::Nominal { symbol, category: k::Category::Type });
        let value = k::ConstantId(self.ids.borrow_mut().numbers.intern(v).0);
        Ok(self.intern(k::Term::Constant { value, ty }))
    }
    pub(crate) fn fail(&self, kind: FaultKind, at: q::Site, d: Dep) -> Stop {
        let id = q::FaultId(self.ids.borrow_mut().faults.intern((kind, at)).0);
        let reported = if kind == FaultKind::Limit {
            q::Issue::Limit(id)
        } else if kind.permits_rejection() {
            q::Issue::Rejectable(id)
        } else {
            q::Issue::Fixed(id)
        };
        Stop::Failed(q::FailureReport { reasons: q::Failure::one(reported.clone(), d), reported })
    }
    pub(crate) fn pending(&self) -> Stop {
        Stop::Pending(q::Obligations(0))
    }
    pub(crate) fn issue(&self, f: &q::Issue) -> (FaultKind, q::Site) {
        match f {
            q::Issue::Rejectable(i) | q::Issue::Fixed(i) | q::Issue::Limit(i) | q::Issue::Cycle(_, i) => {
                *self.ids.borrow().faults.get(i.0)
            }
            q::Issue::ReadOnlyCreationAtRequester => (FaultKind::ConsumerCreation, q::Site(0)),
        }
    }
    pub(crate) fn fault(&self, f: &q::Issue) -> FaultKind {
        self.issue(f).0
    }
    pub(crate) fn merge(&self, a: Stop, b: Stop) -> Stop {
        match (a, b) {
            (Stop::Failed(a), Stop::Failed(b)) => Stop::Failed(q::FailureReport {
                reasons: self.store().db.and(&a.reasons, &b.reasons),
                reported: if b.reasons.has_limit() { b.reported } else { a.reported },
            }),
            (a, Stop::Pending(_)) => a,
            (_, b) => b,
        }
    }
    pub(crate) fn join(&self, a: Uses, b: Uses) -> Uses {
        self.store().db.join(a, b)
    }
    pub(crate) fn union(&self, a: Dep, b: Dep) -> Dep {
        self.store().db.union(a, b)
    }
    pub(crate) fn encode(&self, r: Eval<Fact>) -> q::Outcome<q::Term> {
        match r {
            Ok(f) => q::Outcome::Known {
                value: q::Term(self.ids.borrow_mut().terms.intern((f.term, f.children)).0),
                deps: f.deps,
            },
            Err(Stop::Failed(f)) => q::Outcome::Failed(f),
            Err(Stop::Pending(p)) => q::Outcome::Pending(p),
        }
    }
    pub(crate) fn decode(&self, r: &q::Outcome<q::Term>) -> Eval<Fact> {
        match r {
            q::Outcome::Known { value, deps } => {
                let (term, children) = *self.ids.borrow().terms.get(value.0);
                Ok(Fact { term, children, deps: *deps })
            }
            q::Outcome::Failed(f) => Err(Stop::Failed(f.clone())),
            q::Outcome::Pending(p) => Err(Stop::Pending(*p)),
        }
    }
    pub fn selected(&self, t: TermId) -> Option<SymbolId> {
        let key = q::Selection { application: self.term(t) };
        let runtime = self.runtime.borrow();
        let record = runtime.published(&key.into())?.read(key)?;
        if let q::Outcome::Known { value, .. } = &record.choice { Some(self.sid(value.0)) } else { None }
    }
    pub fn resolve(&self, site: q::Site) -> Result<TermId, (FaultKind, q::Site)> {
        let reference = q::Reference {
            site,
            environment: self.env(self.empty()),
            mode: q::ReferenceMode::Entry,
            effects: true,
        };
        let depth = self.store().max_depth;
        let result = self
            .runtime
            .borrow_mut()
            .run(reference.into(), depth, self, |task, key| {
                let cx = Cx { db: self, task, calls: Cell::new(0) };
                Box::pin(crate::driver::run(cx, key))
            })
            .map_err(|_| (FaultKind::Internal, site))?;
        let answer = result.read(reference).ok_or((FaultKind::Internal, site))?;
        match self.decode(&answer) {
            Ok(f) => Ok(f.term),
            Err(Stop::Pending(_)) => Err((FaultKind::SchedulerUnsupported, site)),
            Err(Stop::Failed(f)) => {
                let (kind, at) = self.issue(&f.reported);
                Err((kind, if at.0 == 0 { site } else { at }))
            }
        }
    }
}
pub(crate) struct Cx<'r, 'a> {
    db: &'r Db<'a>,
    task: TaskContext<'r, q::AnyKey, Answer, q::EdgeLabel>,
    calls: Cell<u32>,
}
impl<'r, 'a> Cx<'r, 'a> {
    pub fn db(&self) -> &'r Db<'a> {
        self.db
    }
    pub fn effects(&self) -> bool {
        self.task.owner_key().effects()
    }
    pub fn label(&self, site: q::Site, phase: q::Phase) -> q::EdgeLabel {
        let loc = self.db.loc(site);
        let (line, col) = position(loc.at);
        let call_index = self.calls.get();
        self.calls.set(call_index + 1);
        let rank = if self.db.g().is(loc.at, "postfix_part") {
            q::SourceRank::Application
        } else {
            q::SourceRank::Reference
        };
        q::EdgeLabel {
            phase,
            rank,
            file: match self.db.core.scope(loc.scope).role {
                k::declarations::model::ScopeRole::File(id) => id.index() as u32,
                k::declarations::model::ScopeRole::Owned(id) => match self.db.symbol(id).origin {
                    k::declarations::model::Origin::Node { file, .. } => file.index() as u32,
                    _ => u32::MAX,
                },
                _ => u32::MAX,
            },
            line: line as u32,
            column: col as u32,
            call_index,
            anchor: site,
        }
    }
    pub async fn get<Q: q::Query>(&self, key: Q, label: q::EdgeLabel) -> Rc<Q::Outcome> {
        let answer = self.task.get(key.into().under(self.effects()), label).await;
        answer.read(key).expect("family and result paired by dispatch")
    }
    pub async fn all<Q: q::Query>(&self, qs: Vec<(Q, q::EdgeLabel)>) -> Vec<Rc<Q::Outcome>> {
        let replies = self.task.all(qs.iter().map(|&(q, l)| (q.into().under(self.effects()), l))).await;
        qs.into_iter().zip(replies).map(|((q, _), a)| a.read(q).expect("typed batch")).collect()
    }
    pub async fn read<Q: q::Query<Outcome = q::Outcome<q::Term>>>(&self, key: Q, at: q::Site) -> Eval<Fact> {
        let response = self.get(key, self.label(at, q::Phase::Source)).await;
        self.db.decode(&response)
    }
    pub async fn expr(&self, site: q::Site, env: EnvironmentId) -> Eval<Fact> {
        self.read(
            q::Reference {
                site,
                environment: self.db.env(env),
                mode: q::ReferenceMode::Ordinary,
                effects: self.effects(),
            },
            site,
        )
        .await
    }
    pub async fn probe(&self, site: q::Site, env: EnvironmentId) -> Eval<Fact> {
        self.read(
            q::Reference {
                site,
                environment: self.db.env(env),
                mode: q::ReferenceMode::Probe,
                effects: false,
            },
            site,
        )
        .await
    }
}

impl Db<'_> {
    pub(crate) fn children_id(&self, c: Children) -> u32 {
        self.ids.borrow_mut().trees.intern(Rc::new(c)).0 + 1
    }
    pub(crate) fn children(&self, id: u32) -> Option<Rc<Children>> {
        id.checked_sub(1).map(|i| self.ids.borrow().trees.get(i).clone())
    }
}

impl Db<'_> {
    pub(crate) fn obligations(&self, data: crate::selection::Data) -> q::Obligations {
        let mut ids = self.ids.borrow_mut();
        q::Obligations(ids.data.intern(Rc::new(data)).0 + 1)
    }
    pub(crate) fn data(&self, id: q::Obligations) -> Rc<crate::selection::Data> {
        self.ids.borrow().data.get(id.0 - 1).clone()
    }
}
impl Db<'_> {
    pub(crate) fn type_id(&self, v: TermId) -> q::TypeId {
        q::TypeId(self.term(v).0)
    }
}
