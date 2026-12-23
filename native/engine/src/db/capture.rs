//! Position a failed admission in the caller's coordinates. A cached member
//! knows which pack element it consumed, never who will supply that element.
use super::{Db, Detail, Eval, Fact, Interner, Map, Stop, SymbolId, q};
use crate::projection::Children;
use garns_decl::{
    cst::position,
    declarations::model::{Note, ScopeRole},
};
use garns_kernel::{Facet, FaultKind, Path, Term, TermId};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct Segment {
    pub start: usize,
    pub site: q::Site,
    // A bare spread forwards a range without copying the elements.
    pub source: Option<(SymbolId, usize)>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Trace {
    kind: FaultKind,
    actual: Option<SymbolId>,
    family_hint: Option<bool>,
    parameter: SymbolId,
    // Until the written input is reached, the position is relative to
    // the outermost pack in the chain.
    pending: Option<(SymbolId, usize)>,
    // A reference such as Y.R can consume a pack inside the actual
    // supplied for module Y. Retain its relative binding path.
    path: Option<Path>,
    via: Option<u32>,
}

// A returned alias may be selected later, after its caller frame has
// gone away. Retain references to pack views, without expanding them.
#[derive(Clone, Eq, PartialEq, Hash)]
enum Capture {
    Inputs(Vec<Segment>),
    Project { inner: u32, bindings: Vec<(u32, Fact)> },
}

#[derive(Default)]
pub(super) struct Captures {
    segments: Interner<Capture>,
    traces: Interner<Trace>,
    hops: Interner<(SymbolId, q::Site, Option<u32>)>,
}

impl Db<'_> {
    pub(crate) fn segments(&self, segments: Vec<Segment>) -> u32 {
        if segments.is_empty() {
            return 0;
        }
        self.ids
            .borrow_mut()
            .captures
            .segments
            .intern(Capture::Inputs(segments))
            .0
            + 1
    }

    pub(crate) fn bind_capture(&self, inner: u32, indexed: &Map<u32, Fact>) -> u32 {
        let mut bindings: Vec<_> = indexed
            .iter()
            .filter_map(|(&formal, &fact)| {
                // A module actual can carry a capture inside a child, or
                // be relative to an outer formal whose caller is still unknown.
                (fact.capture != 0 || fact.children != 0 || self.capture_path(fact).is_some())
                    .then_some((formal, fact))
            })
            .collect();
        if bindings.is_empty() {
            return inner;
        }
        bindings.sort_unstable_by_key(|&(symbol, _)| symbol);
        self.ids
            .borrow_mut()
            .captures
            .segments
            .intern(Capture::Project { inner, bindings })
            .0
            + 1
    }

    pub(crate) fn segment(&self, id: u32, index: usize) -> Option<Segment> {
        self.find_segment(id, index, &mut Vec::new())
    }

    fn find_segment(&self, mut id: u32, index: usize, frames: &mut Vec<u32>) -> Option<Segment> {
        let ids = self.ids.borrow();
        let segments = loop {
            match ids.captures.segments.get(id.checked_sub(1)?) {
                Capture::Inputs(segments) => break segments,
                Capture::Project { inner, .. } => {
                    frames.push(id);
                    id = *inner;
                }
            }
        };
        let i = segments.partition_point(|s| s.start <= index);
        let mut segment = *segments.get(i.checked_sub(1)?)?;
        if let Some((_, offset)) = &mut segment.source {
            *offset += index - segment.start;
        }
        Some(segment)
    }

    // The receiving symbol is the callable itself for excess arguments.
    // Keep written coordinates on the use, never on a shared term or proof.
    pub(crate) fn admission_detail(
        &self,
        kind: FaultKind,
        parameter: SymbolId,
        actual: Option<TermId>,
        family_hint: Option<bool>,
        source: Option<(SymbolId, usize)>,
        site: q::Site,
    ) -> Detail {
        let via =
            source.map(|(formal, _)| self.ids.borrow_mut().captures.hops.intern((formal, site, None)).0);
        let trace = Trace {
            kind,
            actual: actual.and_then(|term| self.actual_symbol(term)),
            family_hint,
            parameter,
            pending: source,
            path: None,
            via,
        };
        Detail::Captured(self.ids.borrow_mut().captures.traces.intern(trace).0)
    }

    pub(super) fn actual_symbol(&self, mut term: TermId) -> Option<SymbolId> {
        loop {
            match self.node(term) {
                Term::Component { instance, .. } => {
                    return Some(self.store().instance_key(instance).declaration);
                }
                Term::Declared { reference, .. } | Term::Alias { reference, .. } => term = reference,
                Term::Application { family, .. } | Term::PendingApplication { family, .. } => term = family,
                Term::Nominal { symbol, .. }
                | Term::Bound { symbol, .. }
                | Term::Variable { symbol, .. }
                | Term::Family { symbol, .. }
                | Term::FamilyVariable { symbol, .. } => return Some(symbol),
                Term::FamilyView { formal, .. } => return Some(formal),
                _ => return None,
            }
        }
    }

    // Member reads use the semantic base term as a key. Reattach only
    // diagnostic coordinates here, keeping lookup and rejection proofs intact.
    pub(crate) fn inherit_capture(&self, base: Fact, mut answer: Eval<Fact>) -> Eval<Fact> {
        let view = self.children(base.children);
        // A nested module can inherit a formal whose actual is supplied
        // by its enclosing instance. As in through(), defer that lookup.
        let relative;
        let inputs = if let Some(Children::Bindings(inputs)) = view.as_deref() {
            inputs
        } else {
            let Some(inputs) = self.relative_bindings(base) else { return answer };
            relative = inputs;
            &relative
        };
        let bindings = self.roots(inputs);
        let Ok(result) = answer else {
            self.project_capture(&mut answer, &bindings);
            return answer;
        };
        if !inputs
            .iter()
            .any(|(_, fact)| fact.capture != 0 || fact.children != 0 || self.capture_path(*fact).is_some())
        {
            return Ok(result);
        }
        // A returned formal may be the root itself or a leaf in a
        // constructor. Attach the corresponding child view exactly once.
        let forward = |value: Eval<Fact>| {
            let mut item = value?;
            if item.children == 0
                && let Some(path) = self.capture_path(item)
                && let Some(actual) = self.capture_input(path, &bindings)
                && self.unalias(actual.term) == self.unalias(item.term)
            {
                item.children = actual.children;
                if item.children == 0
                    && self.capture_path(actual).is_some()
                    && let Some(inputs) = self.relative_bindings(actual)
                    && !inputs.is_empty()
                {
                    item.children = self.children_id(Children::Bindings(inputs));
                }
            }
            Ok(item)
        };
        let result = if result.children == 0 {
            forward(Ok(result))?
        } else {
            self.project_children(result, &bindings, forward)?
        };
        Ok(self.with_enclosing_bindings(result, inputs))
    }

    pub(crate) fn capture_path(&self, fact: Fact) -> Option<Path> {
        let store = self.store();
        let dep = fact.deps[Facet::Value];
        if store.db.set_len(dep) != 1 {
            return None;
        }
        let (path, Facet::Value) = store.db.next(&mut store.db.cursor(dep))? else {
            return None;
        };
        Some(path)
    }

    pub(crate) fn project_capture(&self, value: &mut Eval<Fact>, bindings: &Map<u32, Fact>) {
        let Err(Stop::Failed(report)) = value else { return };
        // Shape-only projections can carry opaque faults. They have no
        // diagnostic record in this session's capture table.
        if self.ids.borrow().captures.traces.is_empty() {
            return;
        }
        let (_, at, Detail::Captured(id)) = self.diagnostic(&report.reported) else {
            return;
        };
        let mut trace = *self.ids.borrow().captures.traces.get(id);
        let Some((formal, offset)) = trace.pending else {
            return;
        };
        let Some(pack) = (match trace.path {
            Some(path) => self.capture_input(path, bindings),
            None => bindings.get(&self.sym(formal).0).copied(),
        }) else {
            return;
        };
        let mut frames = Vec::new();
        let mut pack = pack;
        let mut index = offset;
        let primary = loop {
            trace.path = None;
            // Each hop may enter a module formal. Resolve its path in
            // the next outer frame, or defer it to the next projection.
            if pack.capture == 0 {
                let Some(path) = self.capture_path(pack) else {
                    break at;
                };
                trace.path = Some(path);
                let mut actual = None;
                while let Some(frame) = frames.pop() {
                    let roots: Map<_, _> = {
                        let ids = self.ids.borrow();
                        let Capture::Project { bindings, .. } = ids.captures.segments.get(frame - 1) else {
                            continue;
                        };
                        bindings.iter().copied().collect()
                    };
                    actual = self.capture_input(path, &roots);
                    if actual.is_some() {
                        break;
                    }
                }
                let Some(next) = actual else { break at };
                pack = next;
                continue;
            }
            let capture = pack.capture;
            let Some(segment) = self.find_segment(capture, index, &mut frames) else {
                return;
            };
            trace.pending = segment.source;
            let Some((outer, next)) = segment.source else {
                break segment.site;
            };
            trace.via = Some(self
                .ids
                .borrow_mut()
                .captures
                .hops
                .intern((outer, segment.site, trace.via))
                .0);
            let symbol = self.sym(outer).0;
            let Some(parent) = std::iter::from_fn(|| frames.pop()).find_map(|frame| {
                let ids = self.ids.borrow();
                let Capture::Project { bindings, .. } = ids.captures.segments.get(frame - 1) else {
                    return None;
                };
                let i = bindings.binary_search_by_key(&symbol, |&(s, _)| s).ok()?;
                Some(bindings[i].1)
            }) else {
                break at;
            };
            pack = parent;
            index = next;
        };
        // Keep the causal failure and classification intact. Only the
        // presentation of this use changes, including on a warm cache hit.
        let detail = Detail::Captured(self.ids.borrow_mut().captures.traces.intern(trace).0);
        self.reposition(report, primary, detail);
    }

    pub(crate) fn reposition(&self, report: &mut q::FailureReport, at: q::Site, detail: Detail) {
        let original = report.reported.clone();
        let kind = self.fault(&report.reported);
        let sealed = self.is_sealed(&report.reported);
        if let q::Issue::Fixed(id) | q::Issue::Rejectable(id) = &mut report.reported {
            *id = q::FaultId(self.ids.borrow_mut().faults.intern(((kind, at, detail), sealed)).0);
        }
        // Classification can choose the fault again from its causal row.
        // Preserve its kind and exact dependency, changing presentation only.
        if let Some(condition) = report.reasons.single_condition()
            && condition.fault == original
            && let garns_kernel::dependence::ConditionKind::AnyOf(dep) = condition.kind
        {
            report.reasons = q::Failure::one(report.reported.clone(), dep);
        }
    }

    pub fn capture_diagnostic(&self, at: q::Site, detail: Detail) -> Option<(String, Vec<Note>)> {
        let Detail::Captured(id) = detail else { return None };
        let trace = *self.ids.borrow().captures.traces.get(id);
        let message = if let (Some(empty), Some(family)) = (trace.family_hint, trace.actual) {
            let name = &self.symbol(family).name;
            if empty {
                format!(
                    "argument has incompatible kind: captured family {name} stays unapplied; use an explicit empty application {name}[] (F[]) before capturing the family"
                )
            } else {
                format!(
                    "argument has incompatible kind: captured family {name} stays unapplied; supply its required arguments before capture"
                )
            }
        } else {
            super::explanation(trace.kind).to_owned()
        };
        let mut notes = Vec::new();
        let mut scope = self.loc(at).scope;
        while let ScopeRole::Owned(owner) = self.core.scope(scope).role {
            notes.push(self.core.note(owner));
            scope = self.symbol(owner).scope;
        }
        notes.reverse();
        if self.symbol(trace.parameter).origin.node().is_some() {
            notes.push(self.core.note(trace.parameter));
        }
        // A substituted scalar may have lost its lexical declaration (for
        // example a value formal bound to a constant). Prefer the written
        // name for a plain reference, and the resolved target for a path.
        let loc = self.loc(at);
        let written = garns_decl::declarations::references::spine(self.core.grammar(), loc.at)
            .ok()
            .flatten()
            .filter(|path| path.steps.is_empty())
            .and_then(|path| self.core.lookup(path.name?, loc.scope));
        if let Some(symbol) = written.or(trace.actual)
            && self.symbol(symbol).origin.node().is_some()
        {
            notes.push(self.core.note(symbol));
        }
        let mut hop = trace.via;
        while let Some(i) = hop {
            let (formal, site, next) = *self.ids.borrow().captures.hops.get(i);
            hop = next;
            notes.push(self.core.note(formal));
            let loc = self.loc(site);
            let (line, column) = position(loc.at);
            notes.push(Note {
                file: self.core.scope_file(loc.scope).to_owned(),
                line,
                column,
                declaration: "forwarded argument".into(),
            });
        }
        Some((message, notes))
    }
}
