//! A definition frame validates its actual condition without applying its family.
//! It uses the same expression producers and Boolean schedule as selected calls.
use super::*;

#[derive(Clone, Debug)]
pub(crate) struct ConditionExpression {
    pub id: u32,
    pub source: usize,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
    pub children: Vec<u32>,
    pub reference: Option<TermId>,
    pub constant: Option<TermId>,
    pub pending: bool,
    pub result_type: Option<TermId>,
    pub result_is_reference: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConditionSourceKind {
    Reference,
    Type,
    Value,
    Probe,
    Declaration,
    Application,
    DeclaredType,
}

#[derive(Clone, Debug)]
pub(crate) struct ConditionSource {
    pub kind: ConditionSourceKind,
    pub source: usize,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
    pub reference: TermId,
    pub result_type: Option<TermId>,
    pub result_is_reference: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConceptCheckFrame {
    Definition,
    Requirement,
    RequirementAll,
}

#[derive(Clone, Debug)]
pub(crate) struct ConceptConditionCheck {
    pub frame: ConceptCheckFrame,
    pub condition_root: usize,
    pub root: u32,
    pub constant_value: Option<TermId>,
    pub pending: bool,
    /// Only actual completed producers occur here. Short-circuited operands do not.
    pub expressions: Vec<ConditionExpression>,
    pub sources: Vec<ConditionSource>,
}

impl<'a> Session<'a> {
    pub(super) fn condition_result_is_reference(
        &mut self,
        term: TermId,
        result_type: Option<TermId>,
    ) -> bool {
        let unaliased = self.store.unalias(term);
        let value_symbol = match self.store.term(unaliased) {
            Term::Variable { domain, .. } => *domain == Domain::only(Category::Value),
            Term::Bound { symbol, .. } | Term::Nominal { symbol, .. } => matches!(
                self.core.symbol(*symbol).kind(),
                Kind::Field | Kind::Member | Kind::Derived | Kind::Host
            ),
            _ => false,
        };
        result_type.is_none()
            && !value_symbol
            && self.store.category(unaliased) != Some(Category::Value)
    }

    pub(super) fn observe_condition_source(
        &mut self,
        kind: ConditionSourceKind,
        site: u32,
        environment: EnvironmentId,
        term: TermId,
        result_type: Option<TermId>,
    ) {
        let Some(sources) = self.condition_sources.clone() else {
            return;
        };
        let (source, scope) = self.syntax_nodes[site as usize];
        let unaliased = self.store.unalias(term);
        let result_type = result_type.or_else(|| match self.store.term(unaliased) {
            Term::Constant { ty, .. } => Some(*ty),
            _ => None,
        });
        let result_is_reference = self.condition_result_is_reference(term, result_type);
        sources.borrow_mut().push(ConditionSource {
            kind,
            source: source as *const Value as usize,
            scope,
            environment,
            reference: term,
            result_type,
            result_is_reference,
        });
    }

    pub(crate) fn check_concept_condition_scheduled(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
    ) -> Answer<ConceptConditionCheck> {
        let view = self.core.symbol(symbol);
        let at = view.origin.node().expect("authored concept definition");
        let scope = view.members().unwrap_or(view.scope);
        if view.kind() != Kind::Concept {
            return self.fail(
                "E_CONSTANT_INVALID_VALUE",
                "condition check requires a concept",
                at,
                scope,
            );
        }
        let body = self.retained_concept_body(symbol)?;
        self.check_definition_condition(symbol, environment, body, ConceptCheckFrame::Definition)
    }

    pub(crate) fn check_requirement_condition_scheduled(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        all: bool,
    ) -> Answer<Option<ConceptConditionCheck>> {
        let Some(body) = self.guard_expression(symbol, all)? else {
            return Ok(None);
        };
        let frame = if all {
            ConceptCheckFrame::RequirementAll
        } else {
            ConceptCheckFrame::Requirement
        };
        self.check_definition_condition(symbol, environment, body, frame)
            .map(Some)
    }

    fn check_definition_condition(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        body: &'a Value,
        frame_kind: ConceptCheckFrame,
    ) -> Answer<ConceptConditionCheck> {
        let view = self.core.symbol(symbol);
        let at = view.origin.node().expect("authored condition definition");
        let scope = view.members().unwrap_or(view.scope);
        let site = self.source_site(at, view.scope);
        self.run_source(source_task::Source::Registration(site), environment)?;
        let signature = self.run_source_output(
            source_task::Source::Signature(symbol, site),
            environment,
            false,
        );
        let Output::Signature(signature) = signature.as_ref() else {
            unreachable!()
        };
        let signature = signature.clone()?;
        let family = self.store.intern(Term::Family {
            symbol,
            signature,
            environment,
        });
        let observations = Rc::new(RefCell::new(Vec::new()));
        let plan = Rc::new(Plan {
            cycle_projection: RefCell::new(None),
            selection_reusable: Cell::new(true),
            selection_complete: Cell::new(true),
            depth: 0,
            primary: symbol,
            requirement_scope: scope,
            entry: None,
            fallback: None,
            declaration_only: true,
            environment,
            at: body,
            scope,
            roots: self.core.symbol(symbol).formals.clone(),
            actual: family,
            candidates: Vec::new(),
        });
        let job = Rc::new(Job {
            plan,
            definition_observations: Some(observations.clone()),
            frames: Rc::new(Vec::new()),
            evaluations: Rc::new(RefCell::new(crate::intern::map())),
            external_selection: false,
            call_targets: RefCell::new(crate::intern::map()),
        });
        let mut jobs = crate::intern::map();
        jobs.insert(family, job.clone());
        let sources = Rc::new(RefCell::new(Vec::new()));
        let previous_sources = self.condition_sources.replace(sources.clone());
        let previous = std::mem::replace(&mut self.source_active, true);
        let output = self.run_graph(
            Key {
                effects: false,
                application: family,
                environment,
                operation: Operation::DefinitionCondition,
            },
            Rc::new(RefCell::new(jobs)),
        );
        self.source_active = previous;
        self.condition_sources = previous_sources;
        let Output::Value(value) = output.as_ref() else {
            unreachable!()
        };
        if let Some(error) = &value.failure {
            return Err(error.clone());
        }
        let constant_value = value
            .value
            .clone()
            .map(|constant| self.intern_constant(constant, body, scope, 0))
            .transpose()?;
        let root = job.evaluations.borrow()[&EvaluationOwner::Concept]
            .root_expr
            .expect("condition root")
            .0;
        let expressions = std::mem::take(&mut *observations.borrow_mut());
        Ok(ConceptConditionCheck {
            frame: frame_kind,
            condition_root: body as *const Value as usize,
            root,
            constant_value,
            pending: value.value.is_none(),
            expressions,
            sources: std::mem::take(&mut *sources.borrow_mut()),
        })
    }
}

pub(super) async fn run<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    job: Rc<Job<'a>>,
) -> Output {
    let frame = host.borrow_mut().retained_evaluation_frame(
        key.environment,
        job.plan.at,
        job.plan.scope,
        Some(garns_values::ConstantType::BOOLEAN),
    );
    Output::Value(
        tasks::evaluate(&context, key, &host, &job, EvaluationOwner::Concept, frame).await,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::Core;
    use garns_syntax::Parser;

    fn check(source: &str, work: impl FnOnce(&mut Session<'_>, SymbolId, EnvironmentId) + Send) {
        crate::stack::run(8192, || {
            let parser = Parser::embedded().unwrap();
            let (root, _) = parser
                .parse(source)
                .unwrap_or_else(|_| panic!("invalid synthetic concept source"));
            let documents = vec![("/synthetic/concept.garns".to_owned(), root)];
            let mut core = Core::new(&parser, &documents).unwrap();
            core.link_all();
            let file = core.file_scopes().next().unwrap().1;
            let module = core.lookup("M", file).unwrap();
            let symbol = core
                .names(core.symbol(module).members().unwrap())
                .get("C")
                .unwrap();
            let mut session = Session::new(core, 4096).unwrap();
            let env = session.store.owned_environment(
                session.store.empty_environment(),
                module,
                Vec::new(),
            );
            work(&mut session, symbol, env);
        })
        .unwrap();
    }

    #[test]
    fn definition_condition_preserves_short_circuit_and_emits_no_application() {
        check(
            "module M[type T] {concept C=evaluate(false) and evaluate(Missing)}",
            |s, symbol, env| {
                for _ in 0..2 {
                    let before = s.source_application_events().count();
                    let result = s.check_concept_condition_scheduled(symbol, env).unwrap();
                    assert!(!result.pending);
                    assert_eq!(
                        s.constant_value(result.constant_value.unwrap()),
                        Some(&garns_values::Constant::Boolean(false))
                    );
                    assert!(!result.expressions.is_empty());
                    assert_eq!(s.source_application_events().count(), before);
                    assert_eq!(s.store.counters.instances, 0);
                }
            },
        );
    }

    #[test]
    fn definition_condition_validates_dependent_required_sibling() {
        check(
            "module M[value N:Integer] {concept C=evaluate(N>0) and evaluate(Missing)}",
            |s, symbol, env| {
                for _ in 0..2 {
                    assert_eq!(
                        s.check_concept_condition_scheduled(symbol, env)
                            .unwrap_err()
                            .code,
                        "E_NAME"
                    );
                    assert_eq!(s.store.counters.instances, 0);
                }
            },
        );
    }

    #[test]
    fn requirement_definition_frames_reuse_native_boolean_schedule() {
        check(
            "module M[value N:Integer] requires all (evaluate(false) and evaluate(Missing)) requires evaluate(N>0) {concept C=evaluate(true)}",
            |s, symbol, env| {
                let module = s.core.lookup("M", s.core.symbol(symbol).scope).unwrap();
                for _ in 0..2 {
                    let count = s.source_application_events().count();
                    let all = s
                        .check_requirement_condition_scheduled(module, env, true)
                        .unwrap()
                        .unwrap();
                    assert_eq!(all.frame, ConceptCheckFrame::RequirementAll);
                    assert_eq!(
                        s.constant_value(all.constant_value.unwrap()),
                        Some(&garns_values::Constant::Boolean(false))
                    );
                    let local = s
                        .check_requirement_condition_scheduled(module, env, false)
                        .unwrap()
                        .unwrap();
                    assert_eq!(local.frame, ConceptCheckFrame::Requirement);
                    assert!(local.pending);
                    assert_eq!(s.source_application_events().count(), count);
                }
            },
        );
    }

    #[test]
    fn required_runtime_values_are_typed_but_never_formed_as_constants() {
        check(
            "module M {requires value supplied:Integer concept C=evaluate(supplied>0)}",
            |s, symbol, env| {
                for _ in 0..2 {
                    assert_eq!(
                        s.check_concept_condition_scheduled(symbol, env)
                            .unwrap_err()
                            .code,
                        "E_CONSTANT_RUNTIME"
                    );
                }
            },
        );
        check(
            "module M {requires value supplied:Integer concept C=supports(supplied+1)}",
            |s, symbol, env| {
                let result = s.check_concept_condition_scheduled(symbol, env).unwrap();
                assert_eq!(
                    s.constant_value(result.constant_value.unwrap()),
                    Some(&garns_values::Constant::Boolean(true))
                );
            },
        );
    }

    #[test]
    fn definition_condition_retains_real_pending_result() {
        check(
            "module M[value N:Integer] {concept C=evaluate(N>0)}",
            |s, symbol, env| {
                for _ in 0..2 {
                    let result = s.check_concept_condition_scheduled(symbol, env).unwrap();
                    assert!(result.pending);
                    assert!(result.constant_value.is_none());
                    assert!(result.sources.iter().any(|source| matches!(s.store.term(source.reference), Term::Variable { domain, .. } if *domain == Domain::only(Category::Value)) && !source.result_is_reference));
                }
            },
        );
    }
}
