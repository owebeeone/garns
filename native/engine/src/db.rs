mod constant;
pub use constant::Constants;
mod lineage;
mod messages;
mod publication;
pub use messages::explanation;
pub(crate) mod capture;
mod diagnostics;
mod arguments;
pub use diagnostics::{Detail, Diagnostic};
mod view;
mod children;
// One linked program. The runtime is the sole owner of completed answers.
use crate::{catalogue as q, driver::Answer};
use garns_decl::cst::{Grammar, after_token, position};
use garns_kernel as k;
use garns_syntax::Value;
use k::declarations::{
    Core,
    kinds::Kind,
    model::{Id, ScopeId, Symbol, SymbolId},
    references::{Spine, Step, spine},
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
    // Only on captured argument views, never part of semantic term identity.
    pub(crate) capture: u32,
}
impl Fact {
    pub fn new(term: TermId, deps: Uses) -> Self {
        Self { term, deps, children: 0, capture: 0 }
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
    Wide(garns_values::Constant),
    Bool(bool),
    Text(String),
    List(Vec<TermId>),
}
// Non-primitive validity leaves preserve whether the operand denotes a
// declaration or a runtime value of the given type, even inside lists.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum ValidityEntity {
    Declaration(TermId),
    ValueOf(TermId),
}

type SiteKey<'a> = (ScopeId, &'a str, usize, usize);
#[derive(Default)]
struct Ids<'a> {
    evaluators: Option<Rc<crate::scalar::Evaluators<'a>>>,
    library: bool,
    member_aliases: Map<q::Member, SymbolId>,
    receivers: Map<(usize, EnvironmentId), TermId>,
    probes: Map<(usize, EnvironmentId), (SymbolId, EnvironmentId)>,
    concept_uses: Map<(usize, EnvironmentId), (TermId, TermId)>,
    scopes: Interner<(ScopeId, bool)>,
    sites: Map<SiteKey<'a>, q::Site>,
    locations: Vec<Located<'a>>,
    world_sites: Map<(q::Site, bool), q::Site>,
    world_access: Map<q::Site, bool>,
    terms: Interner<(TermId, u32)>,
    envs: Interner<EnvironmentId>,
    names: Interner<String>,
    numbers: Interner<Scalar>,
    formed: Option<Vec<TermId>>,
    validity_entities: Interner<ValidityEntity>,
    descriptions: Interner<(garns_values::validity::ValidType, bool)>,
    data: Interner<Rc<crate::selection::Data>>,
    trees: children::Trees,
    coordinates: Map<crate::projection::affine::Coordinates, (Dep, k::dependence::Site)>,
    packs: Interner<k::PackId>,
    singletons: Map<TermId, k::PackId>,
    signatures: Interner<k::SignatureId>,
    slots: Interner<k::Slot>,
    faults: Interner<(Diagnostic, bool)>,
    argument_groups: Interner<Vec<Diagnostic>>,
    lineages: lineage::Lineages,
    captures: capture::Captures,
}
// Declaration collection needs the primary's symbol before the scheduler
// can run. Keep the prefix of an indirect path for semantic validation in
// registration, even if static discovery cannot identify the declaration.
#[derive(Clone, Copy)]
pub(crate) struct Header<'a> {
    pub location: Located<'a>,
    pub prefix: Option<u32>,
    pub candidate: Option<(SymbolId, SymbolId)>,
}

impl<'a> Header<'a> {
    fn discover(&mut self, core: &Core<'a>) -> Option<SymbolId> {
        let Located { at, scope } = self.location;
        let mut path = spine(core.grammar(), at).ok().flatten()?;
        if !matches!(path.steps.pop(), Some(Step::Bracket { .. })) {
            return None;
        }
        let mut symbol = core.lookup(path.name?, scope);
        let plain = path.steps.is_empty() && symbol.is_some_and(|id| !redirect(core, id));
        if !plain {
            let members = path.steps.iter().take_while(|item| matches!(item, Step::Member { .. })).count();
            self.prefix = Some(members as u32);
            symbol = discover_path(core, path, symbol?);
        }
        symbol
    }
}

fn redirect(core: &Core<'_>, id: SymbolId) -> bool {
    let symbol = core.symbol(id);
    symbol.kind() == Kind::NameAlias && symbol.formals.is_empty()
}

// A lexical alias has one fixed starting scope. Within this walk, None
// marks an active alias and Some reuses its terminal symbol on a second
// edge. No answer or access decision survives this header discovery.
// Leave cycles, non-static expressions and access checks to Reference.
fn discover_path<'a>(core: &Core<'a>, path: Spine<'a>, mut symbol: SymbolId) -> Option<SymbolId> {
    let mut steps = path.steps.into_iter();
    let mut returns = Vec::new();
    let mut visited: Map<SymbolId, Option<SymbolId>> = map();
    loop {
        if redirect(core, symbol) {
            if let Some(&resolved) = visited.get(&symbol) {
                symbol = resolved?;
                continue;
            }
            visited.insert(symbol, None);
            let alias = core.symbol(symbol);
            let body = after_token(alias.origin.node()?, "=")?;
            let path = spine(core.grammar(), body).ok().flatten()?;
            returns.push((symbol, steps));
            let scope = alias.members().unwrap_or(alias.scope);
            symbol = core.lookup(path.name?, scope)?;
            steps = path.steps.into_iter();
            continue;
        }
        while steps.len() == 0 {
            let Some((id, rest)) = returns.pop() else { return Some(symbol) };
            visited.insert(id, Some(symbol));
            steps = rest;
        }
        let Step::Member { name, .. } = steps.next()? else { return None };
        symbol = core.names(core.symbol(symbol).members()?).get(name)?;
    }
}

/// Owned input tables between product requests. A graph consumer may extend
/// the store before the next query. All runtime identities stay in this frame.
pub struct Frame<'a> {
    pub(crate) recursive: crate::reference::recursive::Types,
    pub core: Core<'a>,
    pub store: k::Store,
    state: State<'a>,
}

struct State<'a> {
    headers: Vec<Header<'a>>,
    candidates: Map<SymbolId, Vec<SymbolId>>,
    ids: RefCell<Ids<'a>>,
    runtime: RefCell<Runtime<q::AnyKey, Answer>>,
}

impl<'a> Frame<'a> {
    pub fn resume(self) -> Db<'a> {
        let State { headers, candidates, ids, runtime } = self.state;
        Db { recursive: self.recursive, core: self.core, inner: RefCell::new(self.store), headers, candidates, ids, runtime }
    }
    pub fn published_receiver(&self, at: &Value, env: EnvironmentId) -> Option<TermId> {
        self.state.ids.borrow().receivers.get(&(std::ptr::from_ref(at) as usize, env)).copied()
    }
    pub fn published_probe(&self, at: &Value, env: EnvironmentId) -> Option<(SymbolId, EnvironmentId)> {
        self.state
            .ids
            .borrow()
            .probes
            .get(&(std::ptr::from_ref(at) as usize, env))
            .copied()
    }
    pub fn rejected_candidates(&self, term: TermId) -> usize {
        self.state.rejected_candidates(term)
    }
    pub fn published_concept(&self, at: &Value, env: EnvironmentId) -> Option<(TermId, TermId)> {
        self.state
            .ids
            .borrow()
            .concept_uses
            .get(&(std::ptr::from_ref(at) as usize, env))
            .copied()
    }

    pub fn published_application(&self, term: TermId) -> Option<(SymbolId, EnvironmentId)> {
        self.state.published_application(term)
    }
    pub fn published_application_environment(&self, term: TermId) -> Option<EnvironmentId> {
        self.state.published_application_environment(&self.store, term)
    }
    pub fn published_component(&self, instance: k::InstanceId) -> Option<TermId> {
        self.state.published_component(&self.store, instance)
    }
    pub fn declaration_environment(&self, symbol: SymbolId, environment: EnvironmentId) -> EnvironmentId {
        self.state.declaration_environment(&self.core, &self.store, symbol, environment)
    }
}

impl<'a> Db<'a> {
    pub fn suspend(self) -> Frame<'a> {
        let Self { recursive, core, inner, headers, candidates, ids, runtime } = self;
        let state = State { headers, candidates, ids, runtime };
        Frame { recursive, core, store: inner.into_inner(), state }
    }
    // The facade exposes borrowed typed constants, including values in nested
    // arguments. Record newly formed terms only while that view is requested.
    pub fn track_constants(&self) {
        self.ids.borrow_mut().formed = Some(Vec::new());
    }
    fn take_constants(&self) -> Vec<TermId> {
        self.ids.borrow_mut().formed.take().unwrap_or_default()
    }
}

pub struct Db<'a> {
    pub(crate) recursive: crate::reference::recursive::Types,
    pub core: Core<'a>,
    pub(crate) headers: Vec<Header<'a>>,
    pub(crate) candidates: Map<SymbolId, Vec<SymbolId>>,
    inner: RefCell<k::Store>,
    ids: RefCell<Ids<'a>>,
    runtime: RefCell<Runtime<q::AnyKey, Answer>>,
}
impl<'a> Db<'a> {
    pub fn library(core: Core<'a>, max_depth: usize) -> Result<Self, String> {
        let mut db = Self::new(core, max_depth)?;
        db.ids.get_mut().library = true;
        db.recursive = crate::reference::recursive::Types::collect(&db);
        Ok(db)
    }

    pub(crate) fn checks_library(&self) -> bool {
        self.ids.borrow().library
    }

    pub fn new(mut core: Core<'a>, max_depth: usize) -> Result<Self, String> {
        let mut headers = Vec::new();
        let mut candidates: Map<_, Vec<_>> = map();
        let mut declarations = std::collections::VecDeque::from(core.specialization_sources());
        while let Some((node, scope, file)) = declarations.pop_front() {
            let at = core.grammar().first(node, "type_ref").unwrap_or(node);
            let mut header = Header { location: Located { at, scope }, prefix: None, candidate: None };
            if let Some(primary) = header.discover(&core) {
                let (id, items) = core
                    .collect_specialization(node, scope, file, primary)
                    .map_err(|e| e.what.to_string())?;
                header.candidate = Some((id, primary));
                candidates.entry(primary).or_default().push(id);
                declarations.extend(items);
            }
            headers.push(header);
        }
        Ok(Self {
            recursive: Default::default(),
            core,
            candidates,
            headers,
            inner: RefCell::new(k::Store::new(max_depth).map_err(|e| e.message)?),
            ids: RefCell::default(),
            runtime: RefCell::default(),
        })
    }
    pub(crate) fn evaluators(&self) -> Rc<crate::scalar::Evaluators<'a>> {
        let parser = self.g().parser();
        let mut ids = self.ids.borrow_mut();
        if let Some(current) = &ids.evaluators
            && std::ptr::eq(current.parser, parser)
        {
            return Rc::clone(current);
        }
        let current = Rc::new(crate::scalar::Evaluators::new(parser));
        ids.evaluators = Some(Rc::clone(&current));
        current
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
    pub(crate) fn retain_receiver(&self, at: &Value, env: EnvironmentId, term: TermId) {
        if self.checks_library() {
            self.ids.borrow_mut().receivers.insert((std::ptr::from_ref(at) as usize, env), term);
        }
    }
    pub(crate) fn retain_probe(&self, at: &Value, caller: EnvironmentId, id: SymbolId, bound: EnvironmentId) {
        if self.checks_library() {
            self.ids
                .borrow_mut()
                .probes
                .insert((std::ptr::from_ref(at) as usize, caller), (id, bound));
        }
    }
    pub(crate) fn forward_concept(
        &self,
        site: q::Site,
        caller: EnvironmentId,
        alias: SymbolId,
        env: EnvironmentId,
    ) {
        if !self.ids.borrow().library {
            return;
        }
        let Some(body) = self
            .symbol(alias)
            .origin
            .node()
            .and_then(|at| garns_decl::cst::after_token(at, "="))
        else {
            return;
        };
        let Ok(Some(path)) = garns_kernel::declarations::references::spine(self.g(), body) else {
            return;
        };
        let at = match path.steps.last() {
            Some(garns_kernel::declarations::references::Step::Bracket { at, .. }) => *at,
            None => path.root,
            _ => return,
        };
        let uses = self.ids.borrow();
        let found = [at, path.root, body].iter().find_map(|v| {
            uses.concept_uses
                .get(&(std::ptr::from_ref(*v) as usize, env))
                .copied()
        });
        drop(uses);
        if let Some((app, result)) = found {
            self.retain_concept(site, caller, app, result);
        }
    }
    pub(crate) fn retain_concept(
        &self,
        site: q::Site,
        caller: EnvironmentId,
        application: TermId,
        result: TermId,
    ) {
        if site.0 != 0 && self.ids.borrow().library {
            let key = (std::ptr::from_ref(self.loc(site).at) as usize, caller);
            self.ids
                .borrow_mut()
                .concept_uses
                .insert(key, (application, result));
        }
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
    // Reflection and forwarded aliases keep their original lexical lookup
    // scope, but the consumer's world permission is part of query identity.
    fn world_site(&self, site: q::Site, allowed: bool) -> q::Site {
        let mut ids = self.ids.borrow_mut();
        if let Some(&id) = ids.world_sites.get(&(site, allowed)) {
            return id;
        }
        let location = ids.locations[site.0 as usize - 1];
        ids.locations.push(location);
        let id = q::Site(ids.locations.len() as u32);
        ids.world_sites.insert((site, allowed), id);
        ids.world_access.insert(id, allowed);
        id
    }

    pub(crate) fn allows_world(&self, site: q::Site) -> bool {
        use k::declarations::model::ScopeRole;
        if let Some(&allowed) = self.ids.borrow().world_access.get(&site) {
            return allowed;
        }
        let mut scope = self.loc(site).scope;
        while let ScopeRole::Owned(owner) = self.core.scope(scope).role {
            let parent = self.symbol(owner);
            match parent.kind() {
                Kind::Module | Kind::World => return false,
                Kind::Build | Kind::Deployment => return true,
                _ => scope = parent.scope,
            }
        }
        true
    }

    pub(crate) fn forwarded_site(&self, source: q::Site, consumer: q::Site) -> q::Site {
        if self.allows_world(source) && !self.allows_world(consumer) {
            self.world_site(source, false)
        } else {
            source
        }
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
        let constant = matches!(t, k::Term::Constant { .. });
        let term = self.store().intern(t);
        if constant && let Some(formed) = &mut self.ids.borrow_mut().formed {
            formed.push(term);
        }
        term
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
    // Registration and linked queries form each pattern independently.
    // Only the one-element array identity is shared, after formation.
    pub(crate) fn pattern_pack(&self, values: &[TermId]) -> k::PackId {
        let [term] = values else {
            return self.store().pack(values.iter().copied());
        };
        *self.ids.borrow_mut().singletons.entry(*term).or_insert_with(|| self.store().pack([*term]))
    }
    pub(crate) fn pack_id(&self, id: k::PackId) -> q::Pack {
        q::Pack(self.ids.borrow_mut().packs.intern(id).0)
    }
    pub fn pid(&self, p: q::Pack) -> k::PackId {
        *self.ids.borrow().packs.get(p.0)
    }
    pub(crate) fn validity_id(&self, entity: ValidityEntity) -> u32 {
        self.ids.borrow_mut().validity_entities.intern(entity).0
    }
    pub(crate) fn validity_entity(&self, id: u32) -> ValidityEntity {
        *self.ids.borrow().validity_entities.get(id)
    }
    pub(crate) fn description_id(
        &self,
        ty: garns_values::validity::ValidType,
        pending: bool,
    ) -> q::DescriptionId {
        q::DescriptionId(self.ids.borrow_mut().descriptions.intern((ty, pending)).0)
    }
    pub(crate) fn description_data(&self, id: q::DescriptionId) -> (garns_values::validity::ValidType, bool) {
        *self.ids.borrow().descriptions.get(id.0)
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
            Scalar::Int(_) | Scalar::Wide(_) => "Integer",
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
    pub(crate) fn cycle_report(&self, component: u32, kind: FaultKind, at: q::Site) -> q::FailureReport {
        let id = q::FaultId(self.ids.borrow_mut().faults.intern(((kind, at, Detail::Plain), false)).0);
        let reported = q::Issue::Cycle(q::SccId(component), id);
        q::FailureReport { reasons: q::Failure::one(reported.clone(), Dep::default()), reported }
    }
    pub(crate) fn pending(&self) -> Stop {
        Stop::Pending(q::Obligations(0))
    }
    // A closed probe is one mandatory operand. Its inner conditions are
    // still needed for limit and internal-error checks. Let the enclosing
    // conjunction see the probe's chosen diagnostic before those conditions.
    pub(crate) fn mandatory(&self, report: &q::FailureReport) -> q::Failure {
        let mut store = self.store();
        if self.is_sealed(&report.reported) && store.db.causes(&report.reasons) == Dep::default() {
            let primary = q::Failure::one(report.reported.clone(), Dep::default());
            return store.db.and(&primary, &report.reasons);
        }
        report.reasons.clone()
    }
    pub(crate) fn merge(&self, a: Stop, b: Stop) -> Stop {
        match (a, b) {
            (Stop::Failed(a), Stop::Failed(b)) => {
                let first = self.mandatory(&a);
                let second = self.mandatory(&b);
                Stop::Failed(q::FailureReport {
                    reasons: self.store().db.and(&first, &second),
                    reported: if b.reasons.has_limit() { b.reported } else { a.reported },
                })
            }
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
                Ok(Fact { term, children, deps: *deps, capture: 0 })
            }
            q::Outcome::Failed(f) => Err(Stop::Failed(f.clone())),
            q::Outcome::Pending(p) => Err(Stop::Pending(*p)),
        }
    }
    pub fn selected(&self, t: TermId) -> Option<SymbolId> {
        publication::selection(&mut self.ids.borrow_mut(), &self.runtime.borrow(), t).map(|choice| choice.0)
    }
    pub fn resolve(&self, site: q::Site) -> Result<TermId, (FaultKind, q::Site)> {
        // Direct library inspection uses the supplied scope for lookup and
        // visibility only. Authored declaration checks use resolve_in.
        let site = if self.checks_library() { self.world_site(site, true) } else { site };
        self.resolve_in(site, self.empty()).map_err(|(kind, at, _)| (kind, at))
    }
    /// Check registrations even when the library has no executable references.
    pub fn validate_headers(&self) -> Vec<Diagnostic> {
        let Some(header) = self.headers.first() else {
            return Vec::new();
        };
        let site = self.site(header.location.at, header.location.scope);
        let key = q::Registration { family: None };
        let depth = self.store().max_depth;
        let result = self
            .runtime
            .borrow_mut()
            .run(key.into(), depth, self, |task, key| {
                let cx = Cx {
                    db: self,
                    task,
                    calls: Cell::new(0),
                };
                Box::pin(crate::driver::run(cx, key))
            });
        let Some(answer) = result.ok().and_then(|r| r.read(key)) else {
            return vec![(FaultKind::Internal, site, Detail::Plain)];
        };
        answer
            .diagnostics
            .iter()
            .map(|reasons| {
                let (kind, at, detail) = self.diagnostic(&reasons.conditions()[0].fault);
                (kind, if at.0 == 0 { site } else { at }, detail)
            })
            .collect()
    }

    pub fn field_default(&self, site: q::Site, env: EnvironmentId, ty: TermId) -> Result<TermId, Diagnostic> {
        self.execute(site, q::Reference {
            site,
            environment: self.env(env),
            mode: q::ReferenceMode::FieldDefault(self.term(ty)),
            effects: false,
        })
    }

    pub fn default_argument(&self, site: q::Site, env: EnvironmentId, formal: SymbolId) -> Result<TermId, Diagnostic> {
        self.execute(site, q::Reference {
            site,
            environment: self.env(env),
            mode: q::ReferenceMode::DefaultArgument(self.sym(formal)),
            effects: false,
        })
    }

    pub fn condition_in(&self, site: q::Site, env: EnvironmentId) -> Result<TermId, Diagnostic> {
        self.execute(
            site,
            q::Reference {
                site,
                environment: self.env(env),
                mode: q::ReferenceMode::Condition,
                effects: false,
            },
        )
    }
    pub fn resolve_in(&self, site: q::Site, environment: EnvironmentId) -> Result<TermId, Diagnostic> {
        let key = q::Reference {
            site,
            environment: self.env(environment),
            mode: q::ReferenceMode::Entry,
            effects: true,
        };
        self.execute(site, key)
    }
    /// Direct executable members obey the same visibility and cache identity
    /// as a member in a type or value reference.
    pub fn member_in(
        &self,
        receiver: TermId,
        site: q::Site,
        env: EnvironmentId,
        name: &str,
    ) -> Result<TermId, Diagnostic> {
        self.member_with_alias(receiver, site, env, name)
            .map(|(term, _)| term)
    }

    // Path aliases forward a value without wrapping the returned term.
    // Keep their declaration alongside the same fully qualified member key.
    pub(crate) fn retain_member_alias(&self, key: q::Member, alias: SymbolId) {
        if self.checks_library() {
            self.ids.borrow_mut().member_aliases.insert(key, alias);
        }
    }
    pub(crate) fn member_alias(&self, key: q::Member) -> Option<SymbolId> {
        self.ids.borrow().member_aliases.get(&key).copied()
    }
    pub fn member_with_alias(
        &self,
        receiver: TermId,
        site: q::Site,
        env: EnvironmentId,
        name: &str,
    ) -> Result<(TermId, Option<SymbolId>), Diagnostic> {
        let key = q::Member {
            receiver: self.term(self.unalias(receiver)),
            name: self.name(name),
            scope: self.scope_id(self.loc(site).scope),
            requester: self.env(env),
            inherited_from: None,
            probe: false,
            effects: true,
        };
        let term = self.execute(site, key)?;
        Ok((term, self.member_alias(key)))
    }
    pub fn apply_in(
        &self,
        receiver: TermId,
        site: q::Site,
        environment: EnvironmentId,
    ) -> Result<TermId, Diagnostic> {
        let key = q::Apply {
            receiver: self.term(self.unalias(receiver)),
            site,
            environment: self.env(environment),
            formed: None,
            effects: true,
        };
        self.execute(site, key)
    }
    fn execute<Q: q::Query<Outcome = q::Outcome<q::Term>>>(
        &self,
        site: q::Site,
        key: Q,
    ) -> Result<TermId, Diagnostic> {
        let depth = self.store().max_depth;
        let result = self
            .runtime
            .borrow_mut()
            .run(key.into(), depth, self, |task, key| {
                let cx = Cx { db: self, task, calls: Cell::new(0) };
                Box::pin(crate::driver::run(cx, key))
            })
            .map_err(|_| (FaultKind::Internal, site, Detail::Plain))?;
        let answer = result.read(key).ok_or((FaultKind::Internal, site, Detail::Plain))?;
        match self.decode(&answer) {
            Ok(f) => Ok(f.term),
            Err(Stop::Pending(_)) => Err((FaultKind::SchedulerUnsupported, site, Detail::Plain)),
            Err(Stop::Failed(f)) => {
                let (kind, at, detail) = self.diagnostic(&f.reported);
                Err((kind, if at.0 == 0 { site } else { at }, detail))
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
        let answer = self.task.get(self.child(key.into()), label).await;
        answer.read(key).expect("family and result paired by dispatch")
    }
    pub async fn all<Q: q::Query>(&self, qs: Vec<(Q, q::EdgeLabel)>) -> Vec<Rc<Q::Outcome>> {
        let replies = self.task.all(qs.iter().map(|&(q, l)| (self.child(q.into()), l))).await;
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

impl Db<'_> {
    pub(crate) fn intern_coords(
        &self,
        db: &mut k::dependence::Db,
        key: crate::projection::affine::Coordinates,
    ) -> Option<(Dep, k::dependence::Site)> {
        if let Some(&site) = self.ids.borrow().coordinates.get(&key) {
            return Some(site);
        }
        let site = key.intern(self, db)?;
        self.ids.borrow_mut().coordinates.insert(key, site);
        Some(site)
    }
}
