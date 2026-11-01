//! Authored inputs to the shared binder. Written fixed arguments wait for their
//! formal's expected type; pack captures and expansions keep already-formed terms.
use super::binder::{BindProgress, BindingHost, bind_begin, bind_next_default, bind_step};
use super::reference_uses::{UseContext, UseFailure};
use super::resolve::Answer;
use super::uses::{EvidenceId, UseId, UsePackId};
use super::*;
use crate::cst::nodes;
use crate::declarations::model::{Diagnostic, Entity, ScopeId, SymbolId};
use crate::intern::Map;
use garns_syntax::Value;

struct SourceUses {
    caller: UseContext,
    bound: UseContext,
    current: Option<UseId>,
    failure: EvidenceId,
    arguments: Vec<(SymbolId, UseId)>,
    length_evidence: EvidenceId,
}

#[derive(Clone, Copy)]
struct CapturedUses {
    pack: UsePackId,
    shape: EvidenceId,
}

#[derive(Clone, Copy)]
enum Input<'a> {
    Written(&'a Value),
    Captured(PackId, Option<CapturedUses>),
}
enum Element<'a> {
    Written(&'a Value),
    Captured(TermId, Option<UseId>),
}

struct SourceBinding<'r, 'a> {
    session: &'r mut Session<'a>,
    inputs: Vec<Input<'a>>,
    length: usize,
    segment: usize,
    offset: usize,
    scope: ScopeId,
    at: &'a Value,
    caller: EnvironmentId,
    bound: EnvironmentId,
    depth: usize,
    causal: Option<SourceUses>,
    actual_origins: bool,
    formed_at: Option<(&'a Value, ScopeId)>,
    /// M4: written value arguments already formed by graph requests.
    preformed: Map<usize, (TermId, UseId)>,
    /// M4: required defaults already evaluated by graph requests.
    defaults: Map<SymbolId, (TermId, UseId)>,
    prepared_slots: Map<SymbolId, Slot>,
}

/// M4: the source host's per-binding state, kept across graph requests
/// between binder steps so no completed step is replayed.
pub(super) struct SourceBindingState<'a> {
    inputs: Vec<Input<'a>>,
    length: usize,
    segment: usize,
    offset: usize,
    scope: ScopeId,
    at: &'a Value,
    caller: EnvironmentId,
    bound: EnvironmentId,
    depth: usize,
    causal: Option<SourceUses>,
    actual_origins: bool,
    formed_at: Option<(&'a Value, ScopeId)>,
    preformed: Map<usize, (TermId, UseId)>,
    defaults: Map<SymbolId, (TermId, UseId)>,
    prepared_slots: Map<SymbolId, Slot>,
    signature: Signature,
    progress: Option<BindProgress>,
    failed: Option<Diagnostic>,
    outer_context: UseContext,
    /// M4b: the next input a pack slot's graph requests inspect. It only moves
    /// forward, so requesting every written element is linear.
    pack_cursor: usize,
    /// M4b: a written input whose graph formation failed. A rejection's
    /// independent-argument check reads this failure instead of forming the
    /// input again.
    graph_failures: Map<usize, UseFailure>,
}

impl SourceBindingState<'_> {
    /// The resolution depth this binding forms its inputs at.
    pub(super) fn depth(&self) -> usize {
        self.depth
    }
}

/// M4: the next binder input a graph driver forms.
pub(super) enum BindingRequest<'a> {
    Written {
        node: &'a Value,
        scope: ScopeId,
        slot: Slot,
    },
    Default(DefaultRequest<'a>),
}

/// A required default the graph evaluates before the binder's next step:
/// its syntax, read in the binding so far (earlier parameters only).
pub(super) struct DefaultRequest<'a> {
    pub formal: SymbolId,
    pub node: &'a Value,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
    pub context: UseContext,
    pub slot: Slot,
}

impl<'r, 'a> SourceBinding<'r, 'a> {
    fn resume(session: &'r mut Session<'a>, state: &mut SourceBindingState<'a>) -> Self {
        SourceBinding {
            session,
            inputs: std::mem::take(&mut state.inputs),
            length: state.length,
            segment: state.segment,
            offset: state.offset,
            scope: state.scope,
            at: state.at,
            caller: state.caller,
            bound: state.bound,
            depth: state.depth,
            causal: state.causal.take(),
            actual_origins: state.actual_origins,
            formed_at: state.formed_at,
            preformed: std::mem::take(&mut state.preformed),
            defaults: std::mem::take(&mut state.defaults),
            prepared_slots: std::mem::take(&mut state.prepared_slots),
        }
    }
    fn suspend(self, state: &mut SourceBindingState<'a>) {
        state.inputs = self.inputs;
        state.length = self.length;
        state.segment = self.segment;
        state.offset = self.offset;
        state.bound = self.bound;
        state.causal = self.causal;
        state.formed_at = self.formed_at;
        state.preformed = self.preformed;
        state.defaults = self.defaults;
        state.prepared_slots = self.prepared_slots;
    }
}

impl<'a> SourceBinding<'_, 'a> {
    fn causal_rest(&mut self) -> Answer<TermId> {
        let mut terms = self.session.store.pack([]);
        let mut uses = self.session.uses.pack([]);
        let mut shape = self.session.uses.closed();
        while self.segment < self.inputs.len() {
            match self.inputs[self.segment] {
                Input::Captured(pack, Some(captured)) => {
                    let length = self.session.store.len(pack);
                    let part = self.session.store.slice(pack, self.offset, length);
                    terms = self.session.store.concat(terms, part);
                    let part = self.session.uses.slice(captured.pack, self.offset, length);
                    uses = self.session.uses.concat(uses, part);
                    shape = self.session.uses.join(shape, captured.shape);
                    self.segment += 1;
                    self.offset = 0;
                }
                Input::Captured(_, None) => unreachable!("causal captured inputs require uses"),
                Input::Written(_) => {
                    let mut values = Vec::new();
                    let mut arguments = Vec::new();
                    while let Some(Input::Written(node)) = self.inputs.get(self.segment).copied() {
                        let (value, argument) = if let Some(&(term, id)) =
                            self.preformed.get(&(node as *const Value as usize))
                        {
                            self.formed_at = Some((node, self.scope));
                            (term, id)
                        } else {
                            let value = self
                                .form(node, None, self.scope, self.caller, false)
                                .map_err(untyped_pack_error)?;
                            (value, self.causal.as_ref().unwrap().current.unwrap())
                        };
                        values.push(value);
                        arguments.push(argument);
                        self.segment += 1;
                    }
                    let part = self.session.store.pack(values);
                    terms = self.session.store.concat(terms, part);
                    let part = self.session.uses.pack(arguments);
                    uses = self.session.uses.concat(uses, part);
                }
            }
        }
        let term = self.session.store.intern(Term::Pack(terms));
        self.captured_rest(term, uses, shape)
    }

    fn captured_rest(
        &mut self,
        term: TermId,
        pack: UsePackId,
        shape: EvidenceId,
    ) -> Answer<TermId> {
        let evidence = self
            .session
            .use_pack_evidence(pack)
            .map_err(|failure| self.session.diagnostic(failure, self.at, self.scope))?;
        let evidence = self.session.uses.join(evidence, shape);
        let site = self.session.use_site(self.at, self.scope);
        let argument = self.session.uses.argument(term, site, evidence);
        let argument = self.session.uses.get(argument);
        let validity = self
            .session
            .use_pack_validity(pack)
            .map_err(|failure| self.session.diagnostic(failure, self.at, self.scope))?;
        let validity = self.session.uses.join(validity, shape);
        let result = self.session.uses.derived(super::uses::ArgumentUse {
            pack: Some(pack),
            kind_evidence: self.session.uses.closed(),
            validity_evidence: validity,
            shape_evidence: shape,
            ..argument
        });
        if evidence == self.session.uses.closed()
            && shape == self.session.uses.closed()
            && self.session.uses.closed_pack_projector(pack)
        {
            self.session.uses.certify_closed_projector(result);
        }
        self.causal.as_mut().unwrap().current = Some(result);
        Ok(term)
    }
    fn next(&mut self) -> Option<Element<'a>> {
        while let Some(input) = self.inputs.get(self.segment) {
            match input {
                Input::Written(node) => {
                    self.segment += 1;
                    return Some(Element::Written(node));
                }
                Input::Captured(pack, uses) => {
                    if let Some(term) = self.session.store.element(*pack, self.offset) {
                        let argument =
                            uses.and_then(|uses| self.session.use_element(uses.pack, self.offset));
                        self.offset += 1;
                        return Some(Element::Captured(term, argument));
                    }
                    self.segment += 1;
                    self.offset = 0;
                }
            }
        }
        None
    }

    fn slot(&mut self, formal: &Formal) -> Answer<Slot> {
        if let Some(slot) = self.prepared_slots.get(&formal.symbol) {
            return Ok(slot.clone());
        }
        self.session.slot_for(
            formal.symbol,
            self.bound,
            self.at,
            self.scope,
            self.depth + 1,
        )
    }

    fn form(
        &mut self,
        node: &'a Value,
        slot: Option<&Slot>,
        scope: ScopeId,
        environment: EnvironmentId,
        defaults: bool,
    ) -> Answer<TermId> {
        self.formed_at = Some((node, scope));
        let Some(causal) = &self.causal else {
            if self.session.source_active {
                return self.session.fail(
                    "E_SCHEDULER_UNSUPPORTED",
                    "plain binder operand was not scheduled",
                    node,
                    scope,
                );
            }
            return self
                .session
                .form_actual(node, slot, scope, environment, self.depth + 1);
        };
        let context = if defaults {
            causal.bound
        } else {
            causal.caller
        };
        match self
            .session
            .form_actual_use(node, slot, scope, environment, context, self.depth + 1)
        {
            Ok(argument) => {
                self.causal.as_mut().unwrap().current = Some(argument);
                Ok(self.session.uses.get(argument).term)
            }
            Err(error) => {
                self.causal.as_mut().unwrap().failure = error.evidence;
                Err(error.diagnostic)
            }
        }
    }
}

impl<'a> BindingHost for SourceBinding<'_, 'a> {
    type Error = Diagnostic;
    fn store(&mut self) -> &mut Store {
        &mut self.session.store
    }
    fn failure(&self, failure: Failure) -> Diagnostic {
        self.session.diagnostic(failure, self.at, self.scope)
    }
    fn len(&self) -> usize {
        self.length
    }
    fn supplied(&mut self, formal: &Formal, _: usize) -> Answer<TermId> {
        let element = self.next().expect("concrete input length checked");
        match element {
            Element::Captured(term, argument) => {
                if let Some(causal) = &mut self.causal {
                    causal.current = argument;
                }
                Ok(term)
            }
            Element::Written(node) => {
                if let Some(&(term, argument)) =
                    self.preformed.get(&(node as *const Value as usize))
                {
                    // Formed by a graph request in the caller's frame.
                    self.formed_at = Some((node, self.scope));
                    if let Some(causal) = &mut self.causal {
                        causal.current = Some(argument);
                    }
                    return Ok(term);
                }
                let slot = self.slot(formal)?;
                self.form(node, Some(&slot), self.scope, self.caller, false)
            }
        }
    }
    fn default(&mut self, formal: &Formal, _: TermId, _: &Map<SymbolId, TermId>) -> Answer<TermId> {
        let Entity::Formal(view) = &self.session.core.symbol(formal.symbol).entity else {
            unreachable!()
        };
        let (node, prefix) = (view.default.expect("default syntax"), view.constraint_scope);
        if let Some(&(term, argument)) = self.defaults.get(&formal.symbol) {
            // Evaluated by a graph request in the binding so far.
            self.formed_at = Some((node, prefix));
            if let Some(causal) = &mut self.causal {
                causal.current = Some(argument);
            }
            return Ok(term);
        }
        let slot = self.slot(formal)?;
        self.form(node, Some(&slot), prefix, self.bound, true)
    }
    fn rest(&mut self, _: usize) -> Answer<TermId> {
        if self.causal.is_some() {
            return self.causal_rest();
        }
        if self.segment + 1 == self.inputs.len()
            && let Input::Captured(pack, _) = self.inputs[self.segment]
        {
            let pack = self
                .session
                .store
                .slice(pack, self.offset, self.session.store.len(pack));
            return Ok(self.session.store.intern(Term::Pack(pack)));
        }
        let mut result = Vec::new();
        while let Some(element) = self.next() {
            result.push(match element {
                Element::Captured(term, _) => term,
                Element::Written(node)
                    if let Some(&(term, _)) =
                        self.preformed.get(&(node as *const Value as usize)) =>
                {
                    term
                }
                Element::Written(node) => self
                    .session
                    .form_actual(node, None, self.scope, self.caller, self.depth + 1)
                    .map_err(untyped_pack_error)?,
            });
        }
        let pack = self.session.store.pack(result);
        Ok(self.session.store.intern(Term::Pack(pack)))
    }
    fn admit(&mut self, formal: &Formal, actual: TermId) -> Answer<()> {
        let slot = self.slot(formal)?;
        let (at, scope) = if self.actual_origins {
            self.formed_at.unwrap_or((self.at, self.scope))
        } else {
            (self.at, self.scope)
        };
        let result = self.session.admit_source(&slot, actual, at, scope);
        let context = self.session.admission_context(&slot);
        if let Err(error) = &result
            && let Some(causal) = &mut self.causal
            && let Some(argument) = causal.current
        {
            let argument = self.session.uses.get(argument);
            causal.failure = rules::admission_failure_facet(error.code, context).project(&argument);
        }
        result
    }
    fn assigned(&mut self, formal: &Formal, actual: TermId) {
        self.bound = self
            .session
            .store
            .extend_environment(self.bound, vec![(formal.symbol, actual)]);
        if let Some(causal) = &mut self.causal {
            let argument = causal.current.take().expect("formed argument use");
            causal.bound.environment = self
                .session
                .uses
                .extend_environment(causal.bound.environment, vec![(formal.symbol, argument)]);
            causal.arguments.push((formal.symbol, argument));
        }
    }
}

fn untyped_pack_error(mut error: Diagnostic) -> Diagnostic {
    error.code = rules::pack_element_error_code(error.code, &error.message);
    error
}

impl<'a> Session<'a> {
    pub(super) fn bind_source_use(
        &mut self,
        signature: SignatureId,
        arguments: &[&'a Value],
        caller: EnvironmentId,
        outer: EnvironmentId,
        context: UseContext,
        outer_context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<(Binding, UseContext, super::uses::UsePackId), UseFailure> {
        self.bind_source_use_with_origins(
            signature,
            arguments,
            caller,
            outer,
            context,
            outer_context,
            at,
            scope,
            depth,
            false,
        )
    }

    pub(super) fn bind_source_use_with_origins(
        &mut self,
        signature: SignatureId,
        arguments: &[&'a Value],
        caller: EnvironmentId,
        outer: EnvironmentId,
        context: UseContext,
        outer_context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
        actual_origins: bool,
    ) -> std::result::Result<(Binding, UseContext, super::uses::UsePackId), UseFailure> {
        let mut state = self.source_binding_start(
            signature,
            arguments,
            caller,
            outer,
            context,
            outer_context,
            at,
            scope,
            depth,
            actual_origins,
            Map::default(),
        )?;
        while !self.source_binding_step(&mut state) {}
        self.source_binding_finish(state)
    }

    /// Source nodes supply expansion results; this adapter only schedules the
    /// existing positional binder. It cannot evaluate an expansion itself.
    pub(super) fn source_binding_graph(
        &mut self,
        signature: SignatureId,
        arguments: &[&'a Value],
        expanded: &Map<usize, super::expansion_uses::ExpansionUse>,
        caller: EnvironmentId,
        outer: EnvironmentId,
        context: UseContext,
        outer_context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> SourceBindingState<'a> {
        let mut inputs = Vec::new();
        let mut length = 0;
        let mut evidence = self.uses.closed();
        for &node in arguments {
            if let Some(e) = expanded.get(&(node as *const Value as usize)) {
                inputs.push(Input::Captured(
                    e.terms,
                    Some(CapturedUses {
                        pack: e.uses,
                        shape: e.shape,
                    }),
                ));
                length += self.store.len(e.terms);
                evidence = self.uses.join(evidence, e.shape);
            } else {
                inputs.push(Input::Written(node));
                length += 1;
            }
        }
        self.source_binding_state(
            signature,
            inputs,
            length,
            evidence,
            caller,
            outer,
            context,
            outer_context,
            at,
            scope,
            depth,
            false,
            Map::default(),
        )
    }

    pub(super) fn source_binding_causal_formed(
        &mut self,
        signature: SignatureId,
        actuals: super::expansion_uses::ExpansionUse,
        outer: EnvironmentId,
        context: UseContext,
        outer_context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> SourceBindingState<'a> {
        self.source_binding_state(
            signature,
            vec![Input::Captured(
                actuals.terms,
                Some(CapturedUses {
                    pack: actuals.uses,
                    shape: actuals.shape,
                }),
            )],
            self.store.len(actuals.terms),
            actuals.shape,
            outer,
            outer,
            context,
            outer_context,
            at,
            scope,
            depth,
            false,
            Map::default(),
        )
    }

    /// The source graph can validate a definitely positioned prefix without
    /// evaluating defaults or consuming a symbolic expansion after it.
    pub(super) fn source_binding_prefix_ready(
        &self,
        state: &SourceBindingState<'a>,
        length: usize,
    ) -> bool {
        state.failed.is_some() || state.progress.as_ref().is_some_and(|p| p.index() >= length)
    }

    pub(super) fn source_binding_preformed(
        &self,
        state: &SourceBindingState<'a>,
    ) -> Map<usize, (TermId, UseId)> {
        state.preformed.clone()
    }

    pub(super) fn source_binding_slot(
        &self,
        state: &SourceBindingState<'a>,
    ) -> Option<(SymbolId, EnvironmentId)> {
        if state.failed.is_some() {
            return None;
        }
        let formal = state
            .signature
            .formals
            .get(state.progress.as_ref()?.index())?;
        (!state.prepared_slots.contains_key(&formal.symbol)).then_some((formal.symbol, state.bound))
    }

    pub(super) fn source_binding_supply_slot(
        &mut self,
        state: &mut SourceBindingState<'a>,
        formal: SymbolId,
        slot: Slot,
    ) {
        state.prepared_slots.insert(formal, slot);
    }

    /// M4: begin a source binding whose required defaults (and, optionally,
    /// written value arguments) a graph driver supplies between steps.
    pub(super) fn source_binding_start(
        &mut self,
        signature: SignatureId,
        arguments: &[&'a Value],
        caller: EnvironmentId,
        outer: EnvironmentId,
        context: UseContext,
        outer_context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
        actual_origins: bool,
        preformed: Map<usize, (TermId, UseId)>,
    ) -> std::result::Result<SourceBindingState<'a>, UseFailure> {
        let closed = self.uses.closed();
        let mut inputs = Vec::new();
        let mut length = 0;
        let mut length_evidence = closed;
        for &argument in arguments {
            if self.core.grammar().is(argument, "pack_expansion") {
                let pattern = nodes(argument).next().expect("expansion pattern");
                let expanded = self
                    .expand_syntax_use(pattern, caller, context, argument, scope, depth + 1)
                    .map_err(|error| {
                        self.expansion_planning_error(
                            error,
                            arguments,
                            caller,
                            context,
                            scope,
                            depth + 1,
                        )
                    })?;
                length += self.store.len(expanded.terms);
                length_evidence = self.uses.join(length_evidence, expanded.shape);
                inputs.push(Input::Captured(
                    expanded.terms,
                    Some(CapturedUses {
                        pack: expanded.uses,
                        shape: expanded.shape,
                    }),
                ));
            } else {
                inputs.push(Input::Written(argument));
                length += 1;
            }
        }
        Ok(self.source_binding_state(
            signature,
            inputs,
            length,
            length_evidence,
            caller,
            outer,
            context,
            outer_context,
            at,
            scope,
            depth,
            actual_origins,
            preformed,
        ))
    }

    pub(super) fn bind_formed_source_use(
        &mut self,
        signature: SignatureId,
        actuals: super::expansion_uses::ExpansionUse,
        outer: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<(Binding, UseContext, UsePackId), UseFailure> {
        let length = self.store.len(actuals.terms);
        self.bind_inputs_use(
            signature,
            vec![Input::Captured(
                actuals.terms,
                Some(CapturedUses {
                    pack: actuals.uses,
                    shape: actuals.shape,
                }),
            )],
            length,
            actuals.shape,
            outer,
            outer,
            context,
            context,
            at,
            scope,
            depth,
            false,
        )
    }

    fn bind_inputs_use(
        &mut self,
        signature: SignatureId,
        inputs: Vec<Input<'a>>,
        length: usize,
        length_evidence: EvidenceId,
        caller: EnvironmentId,
        outer: EnvironmentId,
        context: UseContext,
        outer_context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
        actual_origins: bool,
    ) -> std::result::Result<(Binding, UseContext, UsePackId), UseFailure> {
        let mut state = self.source_binding_state(
            signature,
            inputs,
            length,
            length_evidence,
            caller,
            outer,
            context,
            outer_context,
            at,
            scope,
            depth,
            actual_origins,
            Map::default(),
        );
        while !self.source_binding_step(&mut state) {}
        self.source_binding_finish(state)
    }

    fn source_binding_state(
        &mut self,
        signature: SignatureId,
        inputs: Vec<Input<'a>>,
        length: usize,
        length_evidence: EvidenceId,
        caller: EnvironmentId,
        outer: EnvironmentId,
        context: UseContext,
        outer_context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
        actual_origins: bool,
        preformed: Map<usize, (TermId, UseId)>,
    ) -> SourceBindingState<'a> {
        let closed = self.uses.closed();
        let signature = self.store.signature_of(signature).clone();
        let mut state = SourceBindingState {
            inputs,
            length,
            segment: 0,
            offset: 0,
            scope,
            at,
            caller,
            bound: outer,
            depth,
            causal: Some(SourceUses {
                caller: context,
                bound: outer_context,
                current: None,
                failure: closed,
                arguments: Vec::new(),
                length_evidence,
            }),
            actual_origins,
            formed_at: None,
            preformed,
            defaults: Map::default(),
            prepared_slots: Map::default(),
            signature,
            progress: None,
            failed: None,
            outer_context,
            pack_cursor: 0,
            graph_failures: Map::default(),
        };
        let signature = state.signature.clone();
        let mut host = SourceBinding::resume(self, &mut state);
        let begun = bind_begin(&signature, &mut host);
        host.suspend(&mut state);
        match begun {
            Ok(progress) => state.progress = Some(progress),
            Err(error) => state.failed = Some(error),
        }
        state
    }

    /// M4: the required default the next binder step consumes, if the graph
    /// has not supplied it yet.
    pub(super) fn source_binding_default(
        &self,
        state: &SourceBindingState<'a>,
    ) -> Option<DefaultRequest<'a>> {
        let progress = state.progress.as_ref()?;
        let formal = bind_next_default(&state.signature, progress, state.length)?;
        if state.defaults.contains_key(&formal.symbol) {
            return None;
        }
        let Entity::Formal(view) = &self.core.symbol(formal.symbol).entity else {
            return None;
        };
        Some(DefaultRequest {
            formal: formal.symbol,
            node: view.default?,
            scope: view.constraint_scope,
            environment: state.bound,
            context: state
                .causal
                .as_ref()
                .map_or(state.outer_context, |causal| causal.bound),
            slot: state
                .prepared_slots
                .get(&formal.symbol)
                .unwrap_or(&formal.slot)
                .clone(),
        })
    }

    /// M4: what the next binder step consumes, when it is something a graph
    /// driver forms: a written argument, or a required default (the latter
    /// with the binding so far: earlier parameters only).
    pub(super) fn source_binding_request(
        &self,
        state: &mut SourceBindingState<'a>,
    ) -> Option<BindingRequest<'a>> {
        if state.failed.is_some() {
            return None;
        }
        let progress = state.progress.as_ref()?;
        let formal = state.signature.formals.get(progress.index())?;
        if matches!(formal.slot, Slot::Pack) {
            // M4b: each written element of the remaining inputs, in order, before
            // the step that captures them. The driver decides which it forms.
            // The cursor passes captured and already formed inputs; a declined
            // element is passed by `source_binding_decline`.
            state.pack_cursor = state.pack_cursor.max(state.segment);
            while let Some(&input) = state.inputs.get(state.pack_cursor) {
                if let Input::Written(node) = input
                    && !state
                        .preformed
                        .contains_key(&(node as *const Value as usize))
                {
                    return Some(BindingRequest::Written {
                        node,
                        scope: state.scope,
                        slot: Slot::Pack,
                    });
                }
                state.pack_cursor += 1;
            }
            return None;
        }
        if progress.index() < state.length {
            let Input::Written(node) = *state.inputs.get(state.segment)? else {
                return None;
            };
            if state.offset != 0
                || state
                    .preformed
                    .contains_key(&(node as *const Value as usize))
            {
                return None;
            }
            return Some(BindingRequest::Written {
                node,
                scope: state.scope,
                slot: state
                    .prepared_slots
                    .get(&formal.symbol)
                    .unwrap_or(&formal.slot)
                    .clone(),
            });
        }
        self.source_binding_default(state)
            .map(BindingRequest::Default)
    }

    pub(super) fn source_binding_supply_written(
        &mut self,
        state: &mut SourceBindingState<'a>,
        node: &'a Value,
        formed: (TermId, UseId),
    ) {
        state
            .preformed
            .insert(node as *const Value as usize, formed);
    }

    /// M4b: the driver leaves the requested pack element to the binder's own
    /// formation (a type or another non-value element). The binder forms it and
    /// every later element in source order when the pack is captured, so no
    /// later element is requested: a graph failure can never precede an earlier
    /// element's own failure.
    pub(super) fn source_binding_decline(&self, state: &mut SourceBindingState<'a>) {
        state.pack_cursor = state.inputs.len();
    }

    /// M4: a graph-formed argument or default failed. The binder fails at this
    /// step exactly as it does when its own formation fails.
    pub(super) fn source_binding_fail(
        &mut self,
        state: &mut SourceBindingState<'a>,
        node: &'a Value,
        scope: ScopeId,
        failure: UseFailure,
    ) {
        state.formed_at = Some((node, scope));
        if let Some(causal) = &mut state.causal {
            causal.failure = failure.evidence;
        }
        state
            .graph_failures
            .insert(node as *const Value as usize, failure.clone());
        state.failed = Some(failure.diagnostic);
    }

    pub(super) fn source_binding_supply_default(
        &mut self,
        state: &mut SourceBindingState<'a>,
        formal: SymbolId,
        formed: (TermId, UseId),
    ) {
        state.defaults.insert(formal, formed);
    }

    /// M4: one binder step; true when binding is complete or has failed.
    pub(super) fn source_binding_step(&mut self, state: &mut SourceBindingState<'a>) -> bool {
        if state.failed.is_some() {
            return true;
        }
        let Some(mut progress) = state.progress.take() else {
            return true;
        };
        let signature = state.signature.clone();
        let mut host = SourceBinding::resume(self, state);
        let result = bind_step(&signature, &mut progress, &mut host);
        host.suspend(state);
        state.progress = Some(progress);
        match result {
            Ok(done) => done,
            Err(error) => {
                state.failed = Some(error);
                true
            }
        }
    }

    /// After a soft formation/admission failure, the graph supplies remaining
    /// independent written operands before the shared failure reducer runs.
    pub(super) fn source_binding_recovery_requests(
        &mut self,
        state: &SourceBindingState<'a>,
    ) -> std::result::Result<Vec<(&'a Value, ScopeId, Option<Slot>)>, UseFailure> {
        let Some(diagnostic) = state.failed.as_ref() else {
            return Ok(Vec::new());
        };
        let causal = state.causal.as_ref().unwrap();
        let evidence = if rules::reads_shape(diagnostic.code) {
            causal.length_evidence
        } else {
            causal.failure
        };
        if !rules::permits_rejection(diagnostic.code) {
            return Ok(Vec::new());
        }
        let soft = self
            .uses
            .contains(evidence, causal.caller.token, &mut self.store)
            .map_err(|e| UseFailure {
                diagnostic: self.diagnostic(e, state.at, state.scope),
                evidence: self.uses.closed(),
            })?;
        if !soft {
            return Ok(Vec::new());
        }
        let mut result = Vec::new();
        let mut index = 0;
        for input in &state.inputs {
            match *input {
                Input::Captured(pack, _) => {
                    index += self.store.len(pack);
                }
                Input::Written(node) => {
                    let pointer = node as *const Value as usize;
                    if !state.preformed.contains_key(&pointer)
                        && !state.graph_failures.contains_key(&pointer)
                    {
                        result.push((
                            node,
                            state.scope,
                            state.signature.formals.get(index).map(|f| f.slot.clone()),
                        ));
                    }
                    index += 1;
                }
            }
        }
        Ok(result)
    }
    pub(super) fn source_binding_recovery_failure(
        &mut self,
        state: &mut SourceBindingState<'a>,
        node: &'a Value,
        error: UseFailure,
    ) {
        state
            .graph_failures
            .insert(node as *const Value as usize, error);
    }

    pub(super) fn source_binding_finish(
        &mut self,
        mut state: SourceBindingState<'a>,
    ) -> std::result::Result<(Binding, UseContext, UsePackId), UseFailure> {
        let closed = self.uses.closed();
        let (at, scope, caller, depth) = (state.at, state.scope, state.caller, state.depth);
        let outer_context = state.outer_context;
        let context = state.causal.as_ref().unwrap().caller;
        let signature = state.signature.clone();
        let result = match (state.failed.take(), state.progress.take()) {
            (Some(error), _) => Err(error),
            (None, Some(progress)) => {
                let mut host = SourceBinding::resume(self, &mut state);
                let binding = super::binder::bind_finish(progress, &mut host);
                host.suspend(&mut state);
                Ok(binding)
            }
            (None, None) => unreachable!("a started binding has progress or a failure"),
        };
        let mut causal = state.causal.take().unwrap();
        let inputs = std::mem::take(&mut state.inputs);
        if result
            .as_ref()
            .err()
            .is_some_and(|diagnostic| rules::reads_shape(diagnostic.code))
        {
            causal.failure = causal.length_evidence;
        }
        if let Err(diagnostic) = &result {
            let failure = Failure::new(diagnostic.code, diagnostic.message.clone());
            let soft = self
                .substitution
                .can_reject(&failure, causal.failure, &mut self.uses, &mut self.store)
                .map_err(|error| UseFailure {
                    diagnostic: self.diagnostic(error, at, scope),
                    evidence: closed,
                })?;
            if soft {
                self.check_independent_arguments(
                    &signature,
                    &inputs,
                    &state.preformed,
                    &state.graph_failures,
                    caller,
                    context,
                    at,
                    scope,
                    depth + 1,
                )?;
            }
        }
        result
            .map(|binding| {
                let pack = self
                    .uses
                    .pack(causal.arguments.iter().map(|&(_, argument)| argument));
                let environment = self
                    .uses
                    .extend_environment(outer_context.environment, causal.arguments);
                (
                    binding,
                    UseContext {
                        environment,
                        ..context
                    },
                    pack,
                )
            })
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: causal.failure,
            })
    }

    /// A failed supplied argument cannot hide an independently malformed sibling.
    /// This pass runs only on rejection and uses the same scalar former. It does
    /// not replay defaults whose prefix binding could not be completed.
    fn check_independent_arguments(
        &mut self,
        signature: &Signature,
        inputs: &[Input<'a>],
        preformed: &Map<usize, (TermId, UseId)>,
        graph_failures: &Map<usize, UseFailure>,
        caller: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<(), UseFailure> {
        let closed = self.uses.closed();
        let mut elements = Vec::new();
        for input in inputs {
            match input {
                Input::Written(node) => elements.push(Element::Written(node)),
                Input::Captured(terms, captured) => {
                    for index in 0..self.store.len(*terms) {
                        elements.push(Element::Captured(
                            self.store.element(*terms, index).unwrap(),
                            captured.and_then(|captured| self.use_element(captured.pack, index)),
                        ));
                    }
                }
            }
        }
        for (index, element) in elements.into_iter().enumerate() {
            let slot = signature.formals.get(index).map(|formal| &formal.slot);
            let node = if let Element::Written(node) = element {
                node
            } else {
                at
            };
            let formed = match element {
                // M4b: an input formed by a graph request is checked as formed;
                // only the binder's own inputs are formed here.
                Element::Written(node)
                    if let Some(&(_, argument)) =
                        preformed.get(&(node as *const Value as usize)) =>
                {
                    Ok(argument)
                }
                Element::Written(node)
                    if let Some(failure) = graph_failures.get(&(node as *const Value as usize)) =>
                {
                    Err(failure.clone())
                }
                Element::Written(node) => {
                    self.form_actual_use(node, slot, scope, caller, context, depth + 1)
                }
                Element::Captured(_, Some(argument)) => Ok(argument),
                Element::Captured(_, None) => unreachable!("causal recovery has captured uses"),
            };
            let result = formed.and_then(|argument| {
                let argument = self.uses.get(argument);
                let Some(Slot::Fixed {
                    domain,
                    constraint,
                    family,
                    ..
                }) = slot
                else {
                    return Ok(());
                };
                // Prefix-dependent structural constraints need completed earlier
                // bindings. Kind/signature and closed value types are available.
                let slot = Slot::Fixed {
                    domain: *domain,
                    constraint: constraint.filter(|&term| self.constant_type(term).is_some()),
                    family: *family,
                    default: None,
                };
                self.admit_source(&slot, argument.term, at, scope)
                    .map_err(|diagnostic| UseFailure {
                        evidence: rules::admission_failure_facet(
                            diagnostic.code,
                            self.admission_context(&slot),
                        )
                        .project(&argument),
                        diagnostic,
                    })
            });
            if let Err(error) = result {
                let failure = Failure::new(error.diagnostic.code, error.diagnostic.message.clone());
                let soft = self
                    .substitution
                    .can_reject(&failure, error.evidence, &mut self.uses, &mut self.store)
                    .map_err(|error| UseFailure {
                        diagnostic: self.diagnostic(error, node, scope),
                        evidence: closed,
                    })?;
                if !soft {
                    return Err(error);
                }
            }
        }
        Ok(())
    }
    pub(super) fn slot_for(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<Slot> {
        let Entity::Formal(view) = &self.core.symbol(symbol).entity else {
            return self.fail("E_INTERNAL", "binding a non-formal symbol", at, scope);
        };
        let (role, constraint, prefix) = (view.role, view.constraint, view.constraint_scope);
        if role == crate::declarations::model::FormalRole::Pack {
            return Ok(Slot::Pack);
        }
        let constraint = constraint
            .map(|node| self.resolve_constraint(node, prefix, environment, depth + 1))
            .transpose()?;
        let family = if matches!(role, crate::declarations::model::FormalRole::Family { .. }) {
            Some(self.signature_for(symbol, environment, at, scope, depth + 1)?)
        } else {
            None
        };
        Ok(Slot::Fixed {
            domain: super::resolve::domain(role),
            default: None,
            constraint,
            family,
        })
    }

    fn admission_context(&self, slot: &Slot) -> rules::AdmissionContext {
        let Slot::Fixed {
            domain,
            constraint: Some(expected),
            ..
        } = slot
        else {
            return rules::AdmissionContext::General;
        };
        if *domain == Domain::only(Category::Value) {
            return rules::AdmissionContext::Value;
        }
        if matches!(
            self.store.term(self.store.unalias(*expected)),
            Term::Surface(_)
        ) || matches!(
            self.constraint_kind(*expected),
            Some(
                crate::declarations::kinds::Kind::Signature
                    | crate::declarations::kinds::Kind::Record
                    | crate::declarations::kinds::Kind::ValueType
                    | crate::declarations::kinds::Kind::Context
            )
        ) {
            return rules::AdmissionContext::Structural;
        }
        rules::AdmissionContext::General
    }

    pub(super) fn admit_source(
        &mut self,
        slot: &Slot,
        actual: TermId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<()> {
        self.bounded_helper("admission");
        if let Slot::Fixed {
            domain,
            constraint: Some(expected),
            default,
            family,
        } = slot
            && *domain != Domain::only(Category::Value)
        {
            let kind_only = Slot::Fixed {
                domain: *domain,
                constraint: None,
                default: *default,
                family: *family,
            };
            self.store
                .admit(&kind_only, actual)
                .map_err(|error| self.diagnostic(error, at, scope))?;
            if family.is_some() {
                return Ok(());
            }
            if self.compatible(actual, *expected, at, scope)? {
                return Ok(());
            }
            return self.fail(
                "E_CONSTRAINT",
                "argument does not satisfy its constraint",
                at,
                scope,
            );
        }
        // D-22: nominal intent membership of a formed constant is decidable from
        // its type. It does not evaluate the intent's predicate or re-form a capture.
        if let Slot::Fixed {
            domain,
            constraint: Some(expected),
            default,
            family,
        } = slot
            && *domain == Domain::only(Category::Value)
            && self.constraint_kind(*expected) == Some(crate::declarations::kinds::Kind::Intent)
            && let Term::Constant { ty, .. } = *self.store.term(self.store.unalias(actual))
        {
            let kind_only = Slot::Fixed {
                domain: *domain,
                constraint: None,
                default: *default,
                family: *family,
            };
            self.store
                .admit(&kind_only, actual)
                .map_err(|error| self.diagnostic(error, at, scope))?;
            if self.compatible(ty, *expected, at, scope)? {
                return Ok(());
            }
            return self.fail(
                "E_CONSTRAINT",
                "argument does not satisfy its constraint",
                at,
                scope,
            );
        }
        if let Slot::Fixed {
            domain,
            constraint: Some(ty),
            ..
        } = slot
            && *domain == Domain::only(Category::Value)
            && let Some(expected) = self.constant_type(*ty)
            && let Some(value) = self.constant_value(actual)
            && value.type_identity() != expected
        {
            return self.fail(
                "E_CONSTANT_OPERAND_TYPE",
                "constant has wrong result type",
                at,
                scope,
            );
        }
        self.store
            .admit(slot, actual)
            .map_err(|error| self.diagnostic(error, at, scope))
    }

    pub(super) fn form_actual(
        &mut self,
        node: &'a Value,
        slot: Option<&Slot>,
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<TermId> {
        let expected = match slot {
            Some(Slot::Fixed {
                domain,
                constraint: Some(ty),
                ..
            }) if *domain == Domain::only(Category::Value) => self.constant_type(*ty),
            _ => None,
        };
        let mut term = if let Some(expected) = expected {
            self.constant(node, scope, environment, Some(expected), depth)?
        } else {
            self.resolve_at(node, scope, environment, depth)?
        };
        term = self.store.unalias(term);
        if matches!(
            self.store.term(term),
            Term::Pack(_) | Term::DependentPack(_)
        ) {
            return self.fail(
                "E_PACK_UNEXPANDED",
                "a pack name must be expanded",
                node,
                scope,
            );
        }
        if matches!(slot, Some(Slot::Fixed { domain, .. }) if domain.accepts(Category::Module))
            && let Term::Family { signature, .. } = self.store.term(term)
            && self.store.signature_of(*signature).formals.iter().all(|f| {
                matches!(
                    f.slot,
                    Slot::Pack
                        | Slot::Fixed {
                            default: Some(_),
                            ..
                        }
                )
            })
        {
            term = self.bracket(term, &[], environment, node, scope, depth + 1)?;
        }
        Ok(term)
    }

    pub(super) fn bind_source(
        &mut self,
        signature: SignatureId,
        arguments: &[&'a Value],
        caller: EnvironmentId,
        outer: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<Binding> {
        let mut inputs = Vec::new();
        let mut length = 0;
        for &argument in arguments {
            if self.core.grammar().is(argument, "pack_expansion") {
                let pattern = nodes(argument).next().ok_or_else(|| {
                    self.diagnostic(
                        Failure::new("E_INTERNAL", "empty expansion"),
                        argument,
                        scope,
                    )
                })?;
                match self.expand_syntax(pattern, caller, argument, scope, depth)? {
                    Expansion::Concrete(pack) => {
                        length += self.store.len(pack);
                        inputs.push(Input::Captured(pack, None));
                    }
                    Expansion::Pending => {
                        let pending =
                            self.arguments(arguments, Some(signature), caller, at, scope, depth)?;
                        return self
                            .store
                            .bind(signature, pending)
                            .map_err(|e| self.diagnostic(e, at, scope));
                    }
                }
            } else {
                inputs.push(Input::Written(argument));
                length += 1;
            }
        }
        self.bind_inputs(signature, inputs, length, caller, outer, at, scope, depth)
    }

    pub(super) fn bind_formed_source(
        &mut self,
        signature: SignatureId,
        actuals: PackId,
        outer: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<Binding> {
        let length = self.store.len(actuals);
        self.bind_inputs(
            signature,
            vec![Input::Captured(actuals, None)],
            length,
            outer,
            outer,
            at,
            scope,
            depth,
        )
    }

    fn bind_inputs(
        &mut self,
        signature: SignatureId,
        inputs: Vec<Input<'a>>,
        length: usize,
        caller: EnvironmentId,
        outer: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<Binding> {
        let signature = self.store.signature_of(signature).clone();
        let mut host = SourceBinding {
            session: self,
            inputs,
            length,
            segment: 0,
            offset: 0,
            scope,
            at,
            caller,
            bound: outer,
            depth,
            causal: None,
            actual_origins: false,
            formed_at: None,
            preformed: Map::default(),
            defaults: Map::default(),
            prepared_slots: Map::default(),
        };
        super::binder::bind_concrete(&signature, &mut host)
    }
}
