//! Compact source observations, separate from canonical applications and proofs.
//! Recording never replays selection or copies retained matching evidence.
use super::uses::{UseEnvironmentId, UseId, UsePackId};
use super::{EnvironmentId, Session, Term, TermId};
use crate::declarations::model::{ScopeId, SymbolId};
use crate::intern::Map;
use garns_syntax::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Caller {
    site: u32,
    environment: EnvironmentId,
    effects: bool,
    receiver: TermId,
    caller_use_environment: UseEnvironmentId,
    receiver_use: Option<UseId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Completion {
    Started,
    Resolved(TermId),
    /// The producer retired successfully without a closed value.
    Pending,
    Failed(&'static str),
}

/// Session-local handle into the append-only source occurrence collector.
pub(crate) type SourceApplicationId = usize;

/// Actual native producer context, distinct from a source occurrence's caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum SourceFrameOwner {
    Application(TermId),
    Definition {
        symbol: SymbolId,
        environment: EnvironmentId,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct SourceApplication {
    pub site: u32,
    pub environment: EnvironmentId,
    pub effects: bool,
    pub receiver: TermId,
    pub caller_use_environment: UseEnvironmentId,
    pub receiver_use: Option<UseId>,
    pub parent: Option<SourceFrameOwner>,
    /// Present only when the actual scheduled binder formed this application.
    pub application: Option<TermId>,
    pub completion: Completion,
    pub bindings: Vec<(SymbolId, UseId)>,
    /// Ordered, default-completed uses emitted by the actual binder.
    pub ordered_arguments: Option<UsePackId>,
    /// Persistent binding provenance including the caller captures.
    pub binding_environment: Option<UseEnvironmentId>,
    /// Actual selected-body binding provenance, after native context projection.
    pub selected_binding_environment: Option<UseEnvironmentId>,
    pub result_use: Option<UseId>,
}

#[derive(Default)]
pub(super) struct ReportEvents {
    callers: Map<Caller, usize>,
    events: Vec<SourceApplication>,
    result_frames: Map<UseId, Option<SourceApplicationId>>,
    rebased_uses: Map<(UseId, SourceApplicationId), Option<UseId>>,
    context_owners: Map<UseEnvironmentId, Option<SourceFrameOwner>>,
}

impl ReportEvents {
    pub(super) fn begin(
        &mut self,
        site: u32,
        environment: EnvironmentId,
        effects: bool,
        receiver: TermId,
        caller_use_environment: UseEnvironmentId,
        receiver_use: impl Into<Option<UseId>>,
        parent: Option<SourceFrameOwner>,
    ) -> usize {
        let receiver_use = receiver_use.into();
        let caller = Caller {
            site,
            environment,
            effects,
            receiver,
            caller_use_environment,
            receiver_use,
        };
        if let Some(&event) = self.callers.get(&caller) {
            return event;
        }
        let event = self.events.len();
        self.callers.insert(caller, event);
        self.events.push(SourceApplication {
            site,
            environment,
            effects,
            receiver,
            caller_use_environment,
            receiver_use,
            parent,
            application: None,
            completion: Completion::Started,
            bindings: Vec::new(),
            ordered_arguments: None,
            binding_environment: None,
            selected_binding_environment: None,
            result_use: None,
        });
        event
    }

    pub(super) fn formed(&mut self, event: usize, application: TermId) {
        self.events[event].application = Some(application);
    }

    pub(super) fn bound(&mut self, event: usize, bindings: Vec<(SymbolId, UseId)>) {
        self.events[event].bindings = bindings;
    }

    pub(super) fn completed_arguments(
        &mut self,
        event: SourceApplicationId,
        arguments: UsePackId,
        environment: UseEnvironmentId,
    ) {
        self.events[event].ordered_arguments = Some(arguments);
        self.events[event].binding_environment = Some(environment);
    }

    pub(super) fn selected_bindings(
        &mut self,
        event: SourceApplicationId,
        environment: UseEnvironmentId,
    ) {
        self.events[event].selected_binding_environment = Some(environment);
    }

    pub(super) fn finish_use(
        &mut self,
        event: SourceApplicationId,
        result: Result<UseId, &'static str>,
    ) {
        if let Ok(argument) = result {
            self.events[event].result_use = Some(argument);
            self.result_frames
                .entry(argument)
                .and_modify(|prior| {
                    if *prior != Some(event) {
                        // A shared result without a unique occurrence is not
                        // evidence that either caller supplied its provenance.
                        *prior = None;
                    }
                })
                .or_insert(Some(event));
        }
    }

    pub(super) fn finish_pending(&mut self, event: SourceApplicationId) {
        self.events[event].completion = Completion::Pending;
    }

    pub(super) fn finish(&mut self, event: usize, result: Result<TermId, &'static str>) {
        self.events[event].completion = match result {
            Ok(term) => Completion::Resolved(term),
            Err(code) => Completion::Failed(code),
        };
    }
}

impl Session<'_> {
    pub(crate) fn source_application_events(&self) -> impl Iterator<Item = &SourceApplication> {
        self.report_events.events.iter()
    }

    pub(crate) fn source_application_frame(
        &self,
        frame: SourceApplicationId,
    ) -> Option<&SourceApplication> {
        self.report_events.events.get(frame)
    }

    /// Follow only native source-preserving links. Equal terms or environments
    /// do not establish which occurrence produced a nested actual.
    pub(crate) fn occurrence_frame(
        &self,
        mut argument: UseId,
    ) -> Option<(SourceApplicationId, &SourceApplication)> {
        for _ in 0..self.store.max_depth {
            if let Some(frame) = self.report_events.result_frames.get(&argument) {
                let frame = (*frame)?;
                return Some((frame, &self.report_events.events[frame]));
            }
            argument = self.uses.source_base(argument)?;
        }
        None
    }

    /// Project an already completed binder slot through its native use view.
    pub(crate) fn source_application_argument(
        &mut self,
        frame: SourceApplicationId,
        index: usize,
    ) -> super::Result<Option<UseId>> {
        let Some(pack) = self
            .source_application_frame(frame)
            .and_then(|frame| frame.ordered_arguments)
        else {
            return Ok(None);
        };
        Ok(self.use_element(pack, index))
    }

    pub(crate) fn source_application_binding(
        &mut self,
        frame: SourceApplicationId,
        formal: SymbolId,
    ) -> super::Result<Option<UseId>> {
        let Some(environment) = self
            .source_application_frame(frame)
            .and_then(|frame| frame.selected_binding_environment)
        else {
            // Intrinsic constructors have a real primary binder but no selected
            // authored body. Only its recorded own-formal association applies.
            let recorded = self.source_application_frame(frame).and_then(|frame| {
                let receiver = self.store.unalias(frame.receiver);
                let Term::Family { symbol, .. } = *self.store.term(receiver) else {
                    return None;
                };
                if self.core.symbol(symbol).origin.node().is_some() {
                    return None;
                }
                frame
                    .bindings
                    .iter()
                    .find(|(slot, _)| *slot == formal)
                    .map(|(_, argument)| *argument)
            });
            return Ok(recorded);
        };
        self.use_binding(environment, formal)
    }

    pub(crate) fn occurrence_binding(
        &mut self,
        argument: UseId,
        formal: SymbolId,
    ) -> super::Result<Option<UseId>> {
        self.use_binding(self.uses.get(argument).environment, formal)
    }

    pub(crate) fn record_source_frame_owner(
        &mut self,
        environment: UseEnvironmentId,
        owner: SourceFrameOwner,
    ) {
        self.report_events
            .context_owners
            .entry(environment)
            .and_modify(|prior| {
                if *prior != Some(owner) {
                    *prior = None;
                }
            })
            .or_insert(Some(owner));
    }

    pub(crate) fn source_frame_owner(
        &self,
        mut environment: UseEnvironmentId,
    ) -> Option<SourceFrameOwner> {
        for _ in 0..self.store.max_depth {
            if let Some(owner) = self.report_events.context_owners.get(&environment) {
                return *owner;
            }
            environment = self.uses.parent_environment(environment)?;
        }
        None
    }

    pub(crate) fn observe_source_application_parent(
        &mut self,
        frame: SourceApplicationId,
        environment: UseEnvironmentId,
    ) {
        let owner = self.source_frame_owner(environment);
        let record = &mut self.report_events.events[frame];
        if record.parent.is_none() || record.parent == owner {
            record.parent = owner;
        } else {
            record.parent = None;
        }
    }

    /// Select an actual body producer by its recorded native owner, preserving
    /// the checked occurrence's exact site and semantic application identity.
    pub(crate) fn source_application_child_frame(
        &self,
        template: SourceApplicationId,
        owner: SourceFrameOwner,
    ) -> Option<SourceApplicationId> {
        let template = self.source_application_frame(template)?;
        let mut frames = self
            .source_application_events()
            .enumerate()
            .filter_map(|(id, frame)| {
                (frame.parent == Some(owner)
                    && frame.site == template.site
                    && frame.environment == template.environment
                    && frame.application == template.application
                    && matches!(
                        frame.completion,
                        Completion::Resolved(_) | Completion::Pending
                    ))
                .then_some(id)
            });
        let frame = frames.next()?;
        frames.next().is_none().then_some(frame)
    }

    pub(crate) fn report_source_site(&self, site: u32) -> Option<(&Value, ScopeId)> {
        self.syntax_nodes.get(site as usize).copied()
    }
}

impl Session<'_> {
    /// Small matching metadata only; the retained MatchRecord and proof recipes
    /// remain borrowed in their authoritative owner.
    pub(crate) fn source_candidate_match_reason(
        &self,
        application: TermId,
        candidate: SymbolId,
    ) -> Option<&'static str> {
        use super::matching::MatchReason;
        let decision = self.selection_decisions.get(&application)?;
        let reason = decision
            .candidates
            .iter()
            .find(|entry| entry.candidate == candidate)?
            .matching
            .reason?;
        Some(match reason {
            MatchReason::Kind => "kind",
            MatchReason::Shape => "shape",
            MatchReason::Value => "value",
            MatchReason::FamilySignature => "family-signature",
            MatchReason::RepeatedCapture => "repeated-capture",
        })
    }
}

impl Session<'_> {
    /// Rebase a retained formal-path observation onto a real outer binder frame.
    /// This transports existing uses; it never forms a value or selects a body.
    pub(crate) fn rebase_occurrence_use(
        &mut self,
        argument: UseId,
        outer: SourceApplicationId,
    ) -> super::Result<Option<UseId>> {
        if let Some(result) = self.report_events.rebased_uses.get(&(argument, outer)) {
            return Ok(*result);
        }
        let Some(environment) = self
            .source_application_frame(outer)
            .and_then(|frame| frame.selected_binding_environment)
        else {
            return Ok(None);
        };
        let mut base = argument;
        let mut path = None;
        for _ in 0..self.store.max_depth {
            for seed in &self.guard_proofs.seeds {
                if let Some(&found) = seed.origins.get(&base) {
                    if path.is_some_and(|prior| prior != found) {
                        return Ok(None);
                    }
                    path = Some(found);
                }
            }
            if path.is_some() {
                break;
            }
            let Some(parent) = self.uses.source_base(base) else {
                break;
            };
            base = parent;
        }
        let result = if let Some(path) = path {
            self.strict_occurrence_path(path, environment, 0)?
                .filter(|actual| self.uses.get(*actual).term == self.uses.get(argument).term)
        } else {
            // An authored literal or retained structure is already an actual
            // use. Its nested slots are projected individually by this API.
            Some(argument)
        };
        self.report_events
            .rebased_uses
            .insert((argument, outer), result);
        Ok(result)
    }

    pub(crate) fn source_application_argument_in_context(
        &mut self,
        frame: SourceApplicationId,
        index: usize,
        outer: SourceApplicationId,
    ) -> super::Result<Option<UseId>> {
        let Some(original) = self.source_application_argument(frame, index)? else {
            return Ok(None);
        };
        let Some(actual) = self.rebase_occurrence_use(original, outer)? else {
            return Ok(None);
        };
        // The slot's authored/default expression supplies its own origin. Its
        // captured structural bindings come from the actual outer input use.
        let source = self.uses.get(original);
        let value = self.uses.get(actual);
        if source.site == value.site {
            return Ok(Some(actual));
        }
        let result = self.uses.derived(super::uses::ArgumentUse {
            site: source.site,
            ..value
        });
        self.uses.record_base(result, actual);
        Ok(Some(result))
    }

    pub(crate) fn source_application_binding_in_context(
        &mut self,
        frame: SourceApplicationId,
        formal: SymbolId,
        outer: SourceApplicationId,
    ) -> super::Result<Option<UseId>> {
        let Some(original) = self.source_application_binding(frame, formal)? else {
            return Ok(None);
        };
        let own = self.source_application_frame(frame).is_some_and(|frame| {
            frame.bindings.iter().any(|(slot, _)| *slot == formal)
                || frame
                    .application
                    .and_then(|application| self.published_application(application))
                    .is_some_and(|(selected, _)| {
                        self.core.symbol(selected).formals.contains(&formal)
                    })
        });
        let actual = self.rebase_occurrence_use(original, outer)?;
        if own {
            if let Some(actual) = actual {
                let source = self.uses.get(original);
                let value = self.uses.get(actual);
                let result = self.uses.derived(super::uses::ArgumentUse {
                    site: source.site,
                    ..value
                });
                self.uses.record_base(result, actual);
                return Ok(Some(result));
            }
        }
        Ok(actual)
    }

    fn strict_occurrence_binding(
        &self,
        mut environment: UseEnvironmentId,
        formal: SymbolId,
    ) -> Option<UseId> {
        for _ in 0..self.store.max_depth {
            if let Some((_, argument)) = self
                .uses
                .local_bindings(environment)
                .iter()
                .find(|(slot, _)| *slot == formal)
            {
                return Some(*argument);
            }
            environment = self.uses.parent_environment(environment)?;
        }
        None
    }

    fn strict_occurrence_path(
        &mut self,
        path: u32,
        environment: UseEnvironmentId,
        depth: usize,
    ) -> super::Result<Option<UseId>> {
        use super::guard_projection::InputPath;
        self.store.frame(depth)?;
        let step = *self.guard_proofs.paths.get(path);
        let parent = match step {
            InputPath::Root(formal) => {
                return Ok(self.strict_occurrence_binding(environment, formal));
            }
            InputPath::Binding(parent, _)
            | InputPath::Element(parent, _)
            | InputPath::Slice(parent, _, _)
            | InputPath::Argument(parent, _)
            | InputPath::Family(parent)
            | InputPath::Target(parent)
            | InputPath::Reference(parent)
            | InputPath::Surface(parent) => parent,
        };
        let Some(parent) = self.strict_occurrence_path(parent, environment, depth + 1)? else {
            return Ok(None);
        };
        let value = self.uses.get(parent);
        Ok(match step {
            InputPath::Binding(_, formal) => {
                self.strict_occurrence_binding(value.environment, formal)
            }
            InputPath::Element(_, index) => {
                value.pack.and_then(|pack| self.use_element(pack, index))
            }
            InputPath::Argument(_, index) => {
                let frame = self.occurrence_frame(parent).map(|(frame, _)| frame);
                match frame {
                    Some(frame) => self.source_application_argument(frame, index)?,
                    None => None,
                }
            }
            InputPath::Family(_) => value.family.map(|link| self.uses.follow(link)),
            InputPath::Target(_) => value.target.map(|link| self.uses.follow(link)),
            InputPath::Slice(_, start, end) => {
                let Some(pack) = value.pack else {
                    return Ok(None);
                };
                if start > end || end > self.uses.len(pack) {
                    return Ok(None);
                }
                let Term::Pack(terms) = *self.store.term(value.term) else {
                    return Ok(None);
                };
                let terms = self.store.slice(terms, start, end);
                let term = self.store.intern(Term::Pack(terms));
                let pack = self.uses.slice(pack, start, end);
                Some(self.uses.derived(super::uses::ArgumentUse {
                    term,
                    pack: Some(pack),
                    ..value
                }))
            }
            InputPath::Reference(_) | InputPath::Surface(_) => {
                let term = match (step, self.store.term(value.term)) {
                    (InputPath::Reference(_), Term::Declared { reference, .. }) => *reference,
                    (InputPath::Surface(_), Term::Surface(inner)) => *inner,
                    _ => return Ok(None),
                };
                Some(
                    self.uses
                        .derived(super::uses::ArgumentUse { term, ..value }),
                )
            }
            InputPath::Root(_) => unreachable!(),
        })
    }
}

#[cfg(test)]
mod occurrence_tests {
    use super::*;
    use crate::declarations::Core;
    use crate::templates::guard_projection::InputPath;

    #[test]
    fn retained_nested_frames_preserve_equal_values_and_distinct_actual_origins() {
        crate::stack::run(4096, || {
            let parser = garns_syntax::Parser::embedded().unwrap();
            let (root, _) = parser.parse("module Box[value N:Integer]{} module M {concept C[module B]=evaluate(true) alias first=C[Box[1]]; alias second=C[Box[1]];}").unwrap_or_else(|_| panic!("synthetic nested source must parse"));
            let docs = vec![("/synthetic/nested.garns".into(), root)];
            let mut core = Core::new(&parser, &docs).unwrap();
            core.link_all();
            let file = core.file_scopes().next().unwrap().1;
            let owner = core.lookup("M", file).unwrap();
            let scope = core.symbol(owner).members().unwrap();
            let concept = core.lookup("C", scope).unwrap();
            let formal = core.symbol(concept).formals[0];
            let at = core.symbol(concept).origin.node().unwrap();
            let mut session = Session::new(core, 256).unwrap();
            let empty = session.store.empty_environment();
            let checked = crate::application_report::check_for_publication(&mut session, owner, empty);
            assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
            let frames: Vec<_> = session.source_application_events().enumerate().filter_map(|(id, frame)| {
                matches!(session.store.term(frame.receiver), Term::Family { symbol, .. } if *symbol == concept).then_some(id)
            }).collect();
            assert_eq!(frames.len(), 2);
            let mut constants = Vec::new();
            for &frame in &frames {
                let argument = session.source_application_argument(frame, 0).unwrap().unwrap();
                let nested = session.occurrence_frame(argument).unwrap().0;
                let value = session.source_application_argument(nested, 0).unwrap().unwrap();
                let source = session.uses.source_origin(session.uses.get(value).site).unwrap().span.unwrap();
                assert_eq!(source.end_offset - source.start_offset, 1);
                constants.push((session.uses.get(value).term, source));
            }
            assert_eq!(constants[0].0, constants[1].0);
            assert_ne!(constants[0].1, constants[1].1);
            let application = session.source_application_frame(frames[0]).unwrap().application.unwrap();
            let (_, environment) = session.published_application(application).unwrap();
            let canonical = session.retained_evaluation_frame(environment, at, scope, None);
            let path = session.guard_proofs.intern_path(InputPath::Root(formal)).0;
            let path = session.guard_proofs.intern_path(InputPath::Argument(path, 0)).0;
            let projected = session.projected_argument(constants[0].0, path, canonical.seed);
            for (index, &frame) in frames.iter().enumerate() {
                let actual = session.rebase_occurrence_use(projected, frame).unwrap().unwrap();
                assert_eq!(session.uses.source_origin(session.uses.get(actual).site).unwrap().span.unwrap(), constants[index].1);
            }
        }).unwrap();
    }

    #[test]
    fn formal_paths_keep_equal_duplicate_slots_associated_with_actual_formals() {
        crate::stack::run(4096, || {
            let parser = garns_syntax::Parser::embedded().unwrap();
            let (root, _) = parser.parse("module M {concept Pair[value A:Integer,value B:Integer]=evaluate(true) alias result=Pair[1,1];}").unwrap_or_else(|_| panic!("synthetic slot source must parse"));
            let docs = vec![("/synthetic/slots.garns".into(), root)];
            let mut core = Core::new(&parser, &docs).unwrap();
            core.link_all();
            let file = core.file_scopes().next().unwrap().1;
            let owner = core.lookup("M", file).unwrap();
            let scope = core.symbol(owner).members().unwrap();
            let concept = core.lookup("Pair", scope).unwrap();
            let formals = core.symbol(concept).formals.clone();
            let at = core.symbol(concept).origin.node().unwrap();
            let mut session = Session::new(core, 256).unwrap();
            let empty = session.store.empty_environment();
            let checked = crate::application_report::check_for_publication(&mut session, owner, empty);
            assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
            let frame = session.source_application_events().enumerate().find_map(|(id, frame)| {
                matches!(session.store.term(frame.receiver), Term::Family { symbol, .. } if *symbol == concept).then_some(id)
            }).unwrap();
            let application = session.source_application_frame(frame).unwrap().application.unwrap();
            let (_, environment) = session.published_application(application).unwrap();
            let canonical = session.retained_evaluation_frame(environment, at, scope, None);
            let mut sites = Vec::new();
            for (index, formal) in formals.iter().enumerate() {
                let projected = session.use_binding(canonical.context.environment, *formal).unwrap().unwrap();
                let actual = session.rebase_occurrence_use(projected, frame).unwrap().unwrap();
                let slot = session.source_application_argument(frame, index).unwrap().unwrap();
                assert_eq!(actual, slot);
                sites.push(session.uses.get(actual).site);
            }
            assert_ne!(sites[0], sites[1]);
            assert!(session.strict_occurrence_binding(session.uses.empty_environment(), formals[0]).is_none());
        }).unwrap();
    }
    #[test]
    fn default_and_captured_slots_retain_actual_native_binding_origins() {
        crate::stack::run(4096, || {
            let parser = garns_syntax::Parser::embedded().unwrap();
            let (root, _) = parser.parse("module Outer[value Captured:Integer] {public concept C[value Own:Integer=Captured]=evaluate(true)} module M {concept First=evaluate(Outer[1].C[1]) concept Second=evaluate(Outer[1].C)}")
                .unwrap_or_else(|_| panic!("synthetic captured source must parse"));
            let docs = vec![("/synthetic/captured.garns".into(), root)];
            let mut core = Core::new(&parser, &docs).unwrap();
            core.link_all();
            let file = core.file_scopes().next().unwrap().1;
            let outer = core.lookup("Outer", file).unwrap();
            let captured = core.symbol(outer).formals[0];
            let concept = core.lookup("C", core.symbol(outer).members().unwrap()).unwrap();
            let own = core.symbol(concept).formals[0];
            let owner = core.lookup("M", file).unwrap();
            let mut session = Session::new(core, 256).unwrap();
            let empty = session.store.empty_environment();
            let checked = crate::application_report::check_for_publication(&mut session, owner, empty);
            assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
            let frames: Vec<_> = session.source_application_events().enumerate().filter_map(|(id, frame)| {
                matches!(session.store.term(frame.receiver), Term::Family { symbol, .. } if *symbol == concept).then_some(id)
            }).collect();
            assert_eq!(frames.len(), 2);
            let mut values = Vec::new();
            for frame in frames {
                let actual = session.source_application_argument(frame, 0).unwrap().unwrap();
                let own_binding = session.source_application_binding(frame, own).unwrap().unwrap();
                let capture_binding = session.source_application_binding(frame, captured).unwrap().unwrap();
                assert_eq!(session.uses.get(actual).site, session.uses.get(own_binding).site);
                assert_eq!(session.uses.get(actual).term, session.uses.get(capture_binding).term);
                assert_ne!(session.uses.get(actual).site, session.uses.get(capture_binding).site);
                values.push(session.uses.source_origin(session.uses.get(actual).site).unwrap().span.unwrap());
            }
            assert_ne!(values[0], values[1]);
        }).unwrap();
    }
    #[test]
    fn cached_concept_body_uses_exact_native_parent_before_occurrence_rebase() {
        crate::stack::run(4096, || {
            let parser = garns_syntax::Parser::embedded().unwrap();
            let (root, _) = parser.parse("module M {concept C[value N:Integer]=evaluate(N>0) concept Wrap[value N:Integer]=evaluate(C[N]) alias first=Wrap[1]; alias second=Wrap[1];}")
                .unwrap_or_else(|_| panic!("synthetic forwarded source must parse"));
            let docs = vec![("/synthetic/forwarded.garns".into(), root)];
            let mut core = Core::new(&parser, &docs).unwrap();
            core.link_all();
            let file = core.file_scopes().next().unwrap().1;
            let owner = core.lookup("M", file).unwrap();
            let wrap = core.lookup("Wrap", core.symbol(owner).members().unwrap()).unwrap();
            let mut session = Session::new(core, 256).unwrap();
            let empty = session.store.empty_environment();
            let checked = crate::application_report::check_for_publication(&mut session, owner, empty);
            assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
            let frames: Vec<_> = session.source_application_events().enumerate().filter_map(|(id, frame)| {
                matches!(session.store.term(frame.receiver), Term::Family { symbol, .. } if *symbol == wrap).then_some(id)
            }).collect();
            assert_eq!(frames.len(), 2);
            let application = session.source_application_frame(frames[0]).unwrap().application.unwrap();
            let (_, environment) = session.published_application(application).unwrap();
            let checked = crate::application_report::check_for_publication(&mut session, wrap, environment);
            assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
            let template = checked.expressions.iter().find_map(|fact| fact.application_frame).unwrap_or_else(|| {
                panic!("no definition application frame: expected {wrap:?}/{environment:?}; events {:?}; facts {:?}",
                    session.source_application_events().enumerate().map(|(id, frame)| (id, frame.site, frame.environment, frame.parent, frame.application)).collect::<Vec<_>>(),
                    checked.expressions.iter().filter(|fact| fact.application.is_some()).map(|fact| (session.core.grammar().rule(fact.syntax), fact.environment, fact.application, fact.application_frame)).collect::<Vec<_>>())
            });
            assert_eq!(session.source_application_frame(template).unwrap().parent,
                Some(SourceFrameOwner::Definition { symbol: wrap, environment }));
            let child = session.source_application_child_frame(template, SourceFrameOwner::Application(application)).unwrap();
            let mut outer_sites = Vec::new();
            let mut forwarded_sites = Vec::new();
            for frame in frames {
                let outer = session.source_application_argument(frame, 0).unwrap().unwrap();
                let forwarded = session.source_application_argument_in_context(child, 0, frame).unwrap().unwrap();
                assert_eq!(session.uses.get(outer).term, session.uses.get(forwarded).term);
                outer_sites.push(session.uses.get(outer).site);
                forwarded_sites.push(session.uses.get(forwarded).site);
            }
            assert_ne!(outer_sites[0], outer_sites[1]);
            // The forwarded argument's actual authored expression is N, not
            // either outer caller's 1 token (confirmed by the reference graph).
            assert_eq!(forwarded_sites[0], forwarded_sites[1]);
            assert_ne!(forwarded_sites[0], outer_sites[0]);
        }).unwrap();
    }
}
