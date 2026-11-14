//! Native frontend reports over parsed documents and the retained scheduler.
//!
//! Unsupported contracts are diagnostics, never evidence of successful checking.
//! Report identities are session-local; no portable identity parity is claimed.
mod attachments;
mod callable_checks;
mod checking;
mod concept_checks;
mod condition_observations;
mod definitions;
mod events;
mod expressions;
mod field_checks;
mod generic;
mod naming;
mod observations;
mod record_checks;
mod representation_checks;
mod resource_checks;
mod selected;
mod usage;

use crate::declarations::Core;
use crate::declarations::model::{Diagnostic, Diagnostics, SymbolId};
use crate::templates::{EnvironmentId, Session, TermId};
use garns_syntax::{Parser, Value};
use serde_json::{Value as Json, json};
use std::collections::HashSet;

/// Check supplied declarations without invoking a Python evaluator.
pub fn check_documents(parser: &Parser, documents: &[(String, Value)], max_depth: usize) -> Json {
    run(parser, documents, None, max_depth)
}

/// Check conventional targets in one supplied entry document. Sibling targets
/// retain independent selections and diagnostics when another target fails.
pub fn analyze_documents(
    parser: &Parser,
    documents: &[(String, Value)],
    entry: &str,
    max_depth: usize,
) -> Json {
    run(parser, documents, Some(entry), max_depth)
}

fn run(
    parser: &Parser,
    documents: &[(String, Value)],
    entry: Option<&str>,
    max_depth: usize,
) -> Json {
    crate::stack::run(
        max_depth
            .max(documents.len())
            .max(garns_syntax::MAX_CST_DEPTH),
        || report(parser, documents, entry, max_depth),
    )
    .unwrap_or_else(|message| failure_report(documents.len(), entry, "E_INTERNAL", &message))
}

fn report(
    parser: &Parser,
    documents: &[(String, Value)],
    entry: Option<&str>,
    max_depth: usize,
) -> Json {
    let mut core = match Core::new(parser, documents) {
        Ok(core) => core,
        Err(message) => {
            return failure_report(documents.len(), entry, "E_INTERNAL", &message);
        }
    };
    core.link_all();
    let declarations = core.declared().len();
    let mut diagnostics = Diagnostics::default();
    for diagnostic in core.diagnostics() {
        diagnostics.record(diagnostic.clone());
    }
    for message in core.unsupported() {
        diagnostics.record(error(
            "E_NATIVE_REPORT_UNSUPPORTED",
            message,
            entry.unwrap_or("<input>"),
        ));
    }
    let mut session = match Session::new(core, max_depth) {
        Ok(session) => session,
        Err(failure) => {
            let mut report = failure_report(documents.len(), entry, failure.code, &failure.message);
            diagnostics.record(error(
                failure.code,
                &failure.message,
                entry.unwrap_or("<input>"),
            ));
            report["diagnostics"] = json!(
                diagnostics
                    .as_slice()
                    .iter()
                    .map(diagnostic_json)
                    .collect::<Vec<_>>()
            );
            report["declarations"] = json!(declarations);
            return report;
        }
    };
    let mut state = State::new(&mut session);
    state.diagnostics = diagnostics;
    state.analysis_mode = entry.is_some();
    let mut targets = Vec::new();
    if let Some(entry) = entry {
        match crate::application::targets_for_analysis(state.session, entry) {
            Ok(selected) => {
                for target in selected {
                    let mut item =
                        json!({"name":target.name,"kind":target.expected.as_str(),"worlds":[]});
                    match target.outcome {
                        Ok(selection) => {
                            item["selection"] = state.describe(selection.term);
                            for &(term, consumer, environment) in &selection.consumers {
                                if state.session.application_requirements_complete(term)
                                    || state.session.component_requirements_complete(term)
                                {
                                    state.requirements_validated.insert((consumer, environment));
                                }
                                state.composition_validated.insert((consumer, environment));
                                state.check_selected_consumer(consumer, environment);
                            }
                            for &world in &selection.worlds {
                                let description = state.describe(world);
                                item["worlds"].as_array_mut().unwrap().push(description);
                                state.check_selected_component(world);
                                state.usage_component(target.name, world);
                            }
                            state.naming_selection(target.name, &selection);
                        }
                        Err(diagnostic) => state.diagnostics.record(diagnostic),
                    }
                    targets.push(item);
                }
            }
            Err(diagnostic) => state.diagnostics.record(diagnostic),
        }
        // Naming reconciliation inspects authored configuration records after
        // selected semantic analysis; unselected catalogues remain unchecked.
        let authored = state.session.core.declared().to_vec();
        for symbol in authored {
            if matches!(
                state.session.core.symbol(symbol).kind(),
                crate::declarations::kinds::Kind::Renamer
            ) {
                state.check(symbol, state.session.store.empty_environment());
            }
        }
    } else {
        let declared = state.session.core.declared().to_vec();
        for symbol in declared {
            if matches!(
                state
                    .session
                    .core
                    .scope(state.session.core.symbol(symbol).scope)
                    .role,
                crate::declarations::model::ScopeRole::File(_)
            ) {
                state.check(symbol, state.session.store.empty_environment());
            }
        }
        state.check_specialization_definitions();
    }
    state.naming_orphans();
    let mut output = base(documents.len(), entry);
    if entry.is_some() {
        let valid = state
            .diagnostics
            .as_slice()
            .iter()
            .all(|diagnostic| diagnostic.code == "E_NATIVE_NAMING_PENDING")
            && state.obligations.is_empty();
        let mut coverage = state.usage_report(valid);
        if state
            .diagnostics
            .as_slice()
            .iter()
            .any(|diagnostic| diagnostic.code != "E_NATIVE_NAMING_PENDING")
            || !state.obligations.is_empty()
        {
            coverage = state.usage_report(false);
        }
        for (key, value) in coverage.as_object().unwrap() {
            output[key] = value.clone();
        }
        output["report_capabilities"]["reference_coverage"] = json!("native_source_observations");
    }
    output["declarations"] = json!(state.session.core.declared().len());
    output["resolutions"] = json!(state.resolved.len());
    output["dependent_obligations"] = json!(state.obligations);
    output["native_resolution_events"] = json!(state.observations);
    output["relation_checks"] = json!(state.relation_checks);
    output["representation_checks"] = json!(state.representation_checks);
    output["report_capabilities"]["representation_checks"] =
        json!("native_declared_numeric_domains_codec_laws_unproved");
    output["external_bindings"] = json!(state.external_bindings);
    output["read_dependencies"] = json!(state.read_dependencies);
    output["native_naming_inputs"] = json!(state.naming_inputs);
    output["report_capabilities"]["renamer_proposals"] = if state.naming_inputs.is_empty() {
        json!("no_selected_renamers")
    } else {
        json!("application_consumer_pending")
    };
    let (applications, decisions) = state.completed_applications();
    output["native_application_records"] = json!(applications);
    output["native_selection_decisions"] = json!(decisions);
    let events = state.source_event_report();
    for (key, value) in events.as_object().unwrap() {
        output[key] = value.clone();
    }
    output["report_capabilities"]["template_applications"] =
        json!("native_source_binding_occurrences");
    output["report_capabilities"]["selection_trace"] = json!("native_source_selection_occurrences");
    output["report_capabilities"]["candidate_rejections"] =
        json!("retained_candidate_states_at_source_occurrences");
    output["relation_references"] = Json::Object(state.references);
    output["analysis_targets"] = json!(targets);
    let mut diagnostics = state.diagnostics.as_slice().to_vec();
    diagnostics.sort_by(|a, b| {
        (&a.file, a.line, a.column, a.code, &a.message)
            .cmp(&(&b.file, b.line, b.column, b.code, &b.message))
    });
    output["diagnostics"] = json!(diagnostics.iter().map(diagnostic_json).collect::<Vec<_>>());
    let passed = diagnostics.is_empty();
    output["passed"] = json!(passed);
    output["complete"] = json!(
        passed
            && output["dependent_obligations"]
                .as_array()
                .unwrap()
                .is_empty()
    );
    output["native_route_audit"] =
        json!({"root":state.session.route_audit.root,"in_task":state.session.route_audit.in_task});
    output
}

struct State<'s, 'a> {
    session: &'s mut Session<'a>,
    diagnostics: Diagnostics,
    checked: HashSet<(SymbolId, EnvironmentId)>,
    check_failures: HashSet<(SymbolId, EnvironmentId)>,
    check_failure_diagnostics: std::collections::HashMap<(SymbolId, EnvironmentId), Vec<usize>>,
    check_deferred: HashSet<(SymbolId, EnvironmentId)>,
    definition_views:
        std::collections::HashMap<(SymbolId, EnvironmentId), Option<(TermId, EnvironmentId)>>,
    defer_epoch: u64,
    callable_failures:
        std::collections::HashMap<(SymbolId, EnvironmentId), std::rc::Rc<Diagnostic>>,
    field_facts: std::collections::HashMap<(SymbolId, EnvironmentId), field_checks::FieldFact>,
    concept_facts:
        std::collections::HashMap<(SymbolId, EnvironmentId), concept_checks::ConceptFact>,
    query_facts: std::collections::HashMap<usize, resource_checks::QueryFact>,
    query_rows: std::collections::HashMap<TermId, resource_checks::QueryRowFact>,
    query_row_cache: std::collections::HashMap<(SymbolId, EnvironmentId, usize), TermId>,
    query_locals:
        std::collections::HashMap<resource_checks::LocalKey, resource_checks::QueryLocalFact>,
    join_facts: std::collections::HashMap<usize, resource_checks::JoinFact>,
    report_locals: std::collections::HashMap<resource_checks::LocalKey, String>,
    report_roles: std::collections::HashMap<(TermId, TermId), String>,
    collection_result_types: std::collections::HashMap<usize, TermId>,
    resolved: HashSet<TermId>,
    observations: Vec<Json>,
    relation_checks: Vec<Json>,
    representation_checks: Vec<Json>,
    primitive_facts:
        std::collections::HashMap<(SymbolId, EnvironmentId), representation_checks::PrimitiveFact>,
    numeric_domains:
        std::collections::HashMap<(SymbolId, EnvironmentId), representation_checks::NumericDomain>,
    external_bindings: Vec<Json>,
    read_dependencies: Vec<Json>,
    relation_active: HashSet<(SymbolId, EnvironmentId)>,
    relation_deferred: HashSet<(SymbolId, EnvironmentId)>,
    naming_inputs: Vec<Json>,
    naming_consumed: HashSet<SymbolId>,
    component_checks: HashSet<TermId>,
    composition_validated: HashSet<(SymbolId, EnvironmentId)>,
    composition_deferred: HashSet<(SymbolId, EnvironmentId)>,
    definition_attempted: HashSet<(SymbolId, EnvironmentId)>,
    definition_checks: HashSet<TermId>,
    consumer_bodies: HashSet<(SymbolId, EnvironmentId)>,
    naming_requests: HashSet<(String, String)>,
    requirements_validated: HashSet<(SymbolId, EnvironmentId)>,
    requirements_observed: HashSet<(SymbolId, EnvironmentId)>,
    target_scope_facts: std::collections::HashMap<
        crate::templates::InstanceId,
        crate::templates::CreationAttachment<'a>,
    >,
    requirement_facts:
        std::collections::HashMap<(SymbolId, EnvironmentId), Vec<generic::RequirementFact<'a>>>,
    type_facts: std::collections::HashMap<(SymbolId, EnvironmentId), resource_checks::TypeFact>,
    type_active: HashSet<(SymbolId, EnvironmentId)>,
    opaque_types: HashSet<(SymbolId, EnvironmentId)>,
    enum_types: HashSet<(SymbolId, EnvironmentId)>,
    interface_types: HashSet<(SymbolId, EnvironmentId)>,
    context_aliases: std::collections::HashMap<(SymbolId, EnvironmentId), TermId>,
    context_slots: std::collections::HashMap<(SymbolId, EnvironmentId), TermId>,
    relation_facts:
        std::collections::HashMap<(SymbolId, EnvironmentId), resource_checks::RelationFact>,
    resource_facts:
        std::collections::HashMap<(SymbolId, EnvironmentId), resource_checks::ResourceFact<'a>>,
    obligations: Vec<Json>,
    obligation_keys: HashSet<(String, usize, String, String)>,
    references: serde_json::Map<String, Json>,
    reference_ids: std::collections::HashMap<TermId, String>,
    authored_type_reference_ids: std::collections::HashMap<TermId, String>,
    occurrence_reference_ids: std::collections::HashMap<(SymbolId, EnvironmentId), String>,
    context_reference_ids: std::collections::HashMap<(TermId, TermId), String>,
    callable_returns: std::collections::HashMap<(SymbolId, EnvironmentId), TermId>,
    callable_active: HashSet<(SymbolId, EnvironmentId)>,
    callable_deferred: HashSet<(SymbolId, EnvironmentId)>,
    callable_void: HashSet<(SymbolId, EnvironmentId)>,
    runtime_facts: Vec<expressions::ExpressionFact<'a>>,
    callable_facts:
        std::collections::HashMap<(SymbolId, EnvironmentId), callable_checks::CallableFact<'a>>,
    analysis_mode: bool,
    usage: usage::Usage,
}

impl<'s, 'a> State<'s, 'a> {
    fn new(session: &'s mut Session<'a>) -> Self {
        Self {
            session,
            diagnostics: Diagnostics::default(),
            checked: HashSet::new(),
            check_failures: HashSet::new(),
            check_failure_diagnostics: std::collections::HashMap::new(),
            check_deferred: HashSet::new(),
            definition_views: std::collections::HashMap::new(),
            defer_epoch: 0,
            callable_failures: std::collections::HashMap::new(),
            concept_facts: std::collections::HashMap::new(),
            field_facts: std::collections::HashMap::new(),
            query_facts: std::collections::HashMap::new(),
            query_rows: std::collections::HashMap::new(),
            query_row_cache: std::collections::HashMap::new(),
            query_locals: std::collections::HashMap::new(),
            join_facts: std::collections::HashMap::new(),
            report_locals: std::collections::HashMap::new(),
            report_roles: std::collections::HashMap::new(),
            collection_result_types: std::collections::HashMap::new(),
            resolved: HashSet::new(),
            observations: Vec::new(),
            relation_checks: Vec::new(),
            representation_checks: Vec::new(),
            primitive_facts: std::collections::HashMap::new(),
            numeric_domains: std::collections::HashMap::new(),
            external_bindings: Vec::new(),
            read_dependencies: Vec::new(),
            relation_active: HashSet::new(),
            relation_deferred: HashSet::new(),
            naming_inputs: Vec::new(),
            naming_consumed: HashSet::new(),
            component_checks: HashSet::new(),
            composition_validated: HashSet::new(),
            composition_deferred: HashSet::new(),
            definition_attempted: HashSet::new(),
            definition_checks: HashSet::new(),
            consumer_bodies: HashSet::new(),
            naming_requests: HashSet::new(),
            requirements_validated: HashSet::new(),
            requirements_observed: HashSet::new(),
            target_scope_facts: std::collections::HashMap::new(),
            requirement_facts: std::collections::HashMap::new(),
            type_facts: std::collections::HashMap::new(),
            type_active: HashSet::new(),
            opaque_types: HashSet::new(),
            enum_types: HashSet::new(),
            interface_types: HashSet::new(),
            context_aliases: std::collections::HashMap::new(),
            context_slots: std::collections::HashMap::new(),
            relation_facts: std::collections::HashMap::new(),
            resource_facts: std::collections::HashMap::new(),
            obligations: Vec::new(),
            obligation_keys: HashSet::new(),
            references: serde_json::Map::new(),
            reference_ids: std::collections::HashMap::new(),
            authored_type_reference_ids: std::collections::HashMap::new(),
            occurrence_reference_ids: std::collections::HashMap::new(),
            context_reference_ids: std::collections::HashMap::new(),
            callable_returns: std::collections::HashMap::new(),
            callable_active: HashSet::new(),
            callable_deferred: HashSet::new(),
            callable_void: HashSet::new(),
            runtime_facts: Vec::new(),
            callable_facts: std::collections::HashMap::new(),
            analysis_mode: false,
            usage: usage::Usage::default(),
        }
    }
}

pub(crate) use callable_checks::{CallableFact, ParameterFact};
pub(crate) use concept_checks::ConceptFact;
pub(crate) use expressions::{ExpressionFact, ExpressionResultRole, ExpressionViewRole};
pub(crate) use field_checks::FieldFact;
pub(crate) use generic::RequirementFact;
pub(crate) use representation_checks::PrimitiveFact;
pub(crate) use resource_checks::{
    JoinFact, LocalKey, QueryFact, QueryFieldFact, QueryLocalFact, QueryRowFact, RelationFact,
    ResourceFact, ResourceFieldFact, TypeFact,
};

/// Facts produced by checking selected declarations in the caller's scheduler
/// session. Publication consumes these facts without running another evaluator.
pub(crate) struct CheckedFacts<'a> {
    pub target_scopes: std::collections::HashMap<
        crate::templates::InstanceId,
        crate::templates::CreationAttachment<'a>,
    >,
    pub requirements:
        std::collections::HashMap<(SymbolId, EnvironmentId), Vec<RequirementFact<'a>>>,
    pub primitives:
        std::collections::HashMap<(SymbolId, EnvironmentId), representation_checks::PrimitiveFact>,
    pub opaque_types: HashSet<(SymbolId, EnvironmentId)>,
    pub enum_types: HashSet<(SymbolId, EnvironmentId)>,
    pub interface_types: HashSet<(SymbolId, EnvironmentId)>,
    pub context_aliases: std::collections::HashMap<(SymbolId, EnvironmentId), TermId>,
    pub context_slots: std::collections::HashMap<(SymbolId, EnvironmentId), TermId>,
    pub diagnostics: Vec<Diagnostic>,
    pub dependent_obligations: Vec<Json>,
    pub expressions: Vec<ExpressionFact<'a>>,
    pub callables: std::collections::HashMap<(SymbolId, EnvironmentId), CallableFact<'a>>,
    pub concepts: std::collections::HashMap<(SymbolId, EnvironmentId), ConceptFact>,
    pub fields: std::collections::HashMap<(SymbolId, EnvironmentId), FieldFact>,
    pub relations: std::collections::HashMap<(SymbolId, EnvironmentId), RelationFact>,
    pub types: std::collections::HashMap<(SymbolId, EnvironmentId), TypeFact>,
    pub resources: std::collections::HashMap<(SymbolId, EnvironmentId), ResourceFact<'a>>,
    pub queries: std::collections::HashMap<usize, QueryFact>,
    pub query_rows: std::collections::HashMap<TermId, resource_checks::QueryRowFact>,
    pub query_locals:
        std::collections::HashMap<resource_checks::LocalKey, resource_checks::QueryLocalFact>,
    pub joins: std::collections::HashMap<usize, JoinFact>,
    pub collection_result_types: std::collections::HashMap<usize, TermId>,
}

pub(crate) fn check_for_publication<'a>(
    session: &mut Session<'a>,
    symbol: SymbolId,
    environment: EnvironmentId,
) -> CheckedFacts<'a> {
    let mut state = State::new(session);
    state.analysis_mode = true;
    state.check(symbol, environment);
    CheckedFacts {
        diagnostics: state.diagnostics.as_slice().to_vec(),
        dependent_obligations: state.obligations,
        expressions: state.runtime_facts,
        callables: state.callable_facts,
        concepts: state.concept_facts,
        fields: state.field_facts,
        requirements: state.requirement_facts,
        target_scopes: state.target_scope_facts,
        opaque_types: state.opaque_types,
        primitives: state.primitive_facts,
        enum_types: state.enum_types,
        interface_types: state.interface_types,
        context_aliases: state.context_aliases,
        context_slots: state.context_slots,
        relations: state.relation_facts,
        types: state.type_facts,
        resources: state.resource_facts,
        queries: state.query_facts,
        query_rows: state.query_rows,
        query_locals: state.query_locals,
        joins: state.join_facts,
        collection_result_types: state.collection_result_types,
    }
}

fn error(code: &'static str, message: &str, file: &str) -> Diagnostic {
    Diagnostic {
        code,
        message: message.into(),
        file: file.into(),
        line: 1,
        column: 1,
        related: Vec::new(),
        source_node: None,
        cycle_origin: None,
    }
}

fn diagnostic_json(d: &Diagnostic) -> Json {
    json!({"code":d.code,"message":d.message,"file":d.file,"line":d.line,"column":d.column,
        "related":d.related.iter().map(|n|json!({"file":n.file,"line":n.line,"column":n.column,"declaration":n.declaration})).collect::<Vec<_>>()})
}

fn base(files: usize, entry: Option<&str>) -> Json {
    let mut result = json!({
        "schema":"garns.frontend.v1","files":files,"declarations":0,"resolutions":0,
        "template_applications":[],"dependent_obligations":[],"external_bindings":[],
        "selection_trace":[],"candidate_rejections":[],"representation_checks":[],
        "renamer_proposals":[],"relation_checks":[],"read_dependencies":[],
        "relation_references":{},"diagnostics":[],"passed":false,"complete":false,
        "native_naming_inputs":[],"native_resolution_events":[],"native_application_records":[],"native_selection_decisions":[],"native_route_audit":{"root":{},"in_task":{}},
        "report_capabilities":{
            "declarations":"collected","resolutions":"explicit_completed_scheduler_requests",
            "semantic_checks":"bounded_subset","template_applications":"not_observed",
            "selection_trace":"not_observed","candidate_rejections":"not_observed",
            "external_bindings":"native_source_host_and_backend_requirements","representation_checks":"unsupported",
            "renamer_proposals":"unsupported","relation_checks":"native_checked_portable_collection_contracts",
            "read_dependencies":"native_checked_read_contracts", "collection_expression_reports":"portable_checked_query_helper_trees","reference_coverage":"unsupported",
            "reference_identity":"session_local",
            "native_application_records":"published_semantic_applications_without_source_occurrences",
            "native_selection_decisions":"retained_semantic_decisions_without_source_occurrences"}
    });
    if let Some(entry) = entry {
        result["mode"] = json!("analysis");
        result["entry_file"] = json!(entry);
        result["analysis_targets"] = json!([]);
        result["coverage_status"] = json!("blocked_by_incomplete_analysis");
        result["coverage_complete"] = json!(false);
        for key in ["reference_groups", "reference_inventory", "reference_edges"] {
            result[key] = json!([]);
        }
    }
    result
}

fn failure_report(files: usize, entry: Option<&str>, code: &'static str, message: &str) -> Json {
    let mut report = base(files, entry);
    report["diagnostics"] = json!([diagnostic_json(&error(
        code,
        message,
        entry.unwrap_or("<input>")
    ))]);
    report
}

#[test]
fn cached_diagnostic_causes_merge_only_their_active_creation_context() {
    use crate::declarations::model::Note;
    let mut diagnostics = Diagnostics::default();
    let note = |name: &str| Note {
        file: "main.garns".into(),
        line: 1,
        column: 1,
        declaration: name.into(),
    };
    let checkpoint = diagnostics.related_context_checkpoint();
    diagnostics.push_related_context(note("first"));
    let recorded = diagnostics.recorded_checkpoint();
    diagnostics.record(error("E_MEMBER", "no member Missing", "main.garns"));
    let causes = diagnostics.recorded_since(recorded);
    diagnostics.truncate_related_context(checkpoint);
    diagnostics.push_related_context(note("second"));
    diagnostics.replay_failures(&causes);
    diagnostics.truncate_related_context(checkpoint);
    diagnostics.record(error("E_NAME", "unrelated name", "other.garns"));
    assert_eq!(diagnostics.as_slice().len(), 2);
    assert_eq!(
        diagnostics.as_slice()[0].related,
        vec![note("first"), note("second")]
    );
    assert!(diagnostics.as_slice()[1].related.is_empty());
    assert_eq!(diagnostics.attempted_epoch(), 3);
}

#[test]
fn publication_requirements_retain_primary_family_then_selected_local_actual_frames() {
    crate::stack::run(8192, || {
        let parser=Parser::embedded().unwrap();
        let source="module F[value N:Integer] requires all evaluate(N>0); specialize[value K:Integer] module F[K] requires evaluate(K>1) {} create F[2] as selected";
        let documents=vec![("requirements.garns".into(),parser.parse(source).unwrap_or_else(|_|panic!("synthetic requirement source must parse")).0)];
        let mut core=Core::new(&parser,&documents).unwrap();
        core.link_all();
        let authored=core.declared().iter().copied().find(|symbol|core.symbol(*symbol).name=="selected").unwrap();
        let view=core.symbol(authored);
        let at=core.grammar().first(view.origin.node().unwrap(),"name").unwrap();
        let scope=view.scope;
        let mut session=Session::new(core,128).unwrap();
        let term=session.resolve_scheduled(at,scope,session.store.empty_environment()).unwrap();
        let (symbol,environment)={let mut state=State::new(&mut session);state.context(term).unwrap()};
        let checked=check_for_publication(&mut session,symbol,environment);
        assert!(checked.diagnostics.as_slice().is_empty(),"{:?}",checked.diagnostics.as_slice());
        let requirements=&checked.requirements[&(symbol,environment)];
        assert_eq!(requirements.iter().map(|fact|fact.family).collect::<Vec<_>>(),vec![true,false]);
        assert_ne!(requirements[0].owner,symbol);
        assert_eq!(requirements[1].owner,symbol);
        for (requirement,name) in requirements.iter().zip(["N","K"]) {
            assert!(checked.expressions.iter().any(|fact|fact.owner==requirement.owner && crate::cst::first_text(fact.syntax)==Some(name) && fact.reference.and_then(|term|session.constant_value(term)).is_some_and(|value|matches!(value,garns_values::Constant::Integer(number) if number.to_string()=="2"))));
        }
        for requirement in requirements {
            assert!(checked.expressions[requirement.root].result_type.is_some());
            assert!(matches!(session.core.grammar().rule(requirement.syntax),"template_requires_clause"|"template_requires_all_clause"));
        }
        assert!(session.route_audit.root.is_empty());
        assert!(session.route_audit.in_task.is_empty());
    }).unwrap();
}

#[test]
fn scoped_creation_facts_keep_actual_instances_modules_and_persistent_paths() {
    crate::stack::run(8192,|| {
        let parser=Parser::embedded().unwrap();
        let documents=vec![("attachments.garns".into(),parser.parse("module Meta[type T] {} module Leaf {} module Parent {create Leaf as child target_scope Meta[Integer]} create Parent as parent target_scope Meta[Text]").unwrap_or_else(|_|panic!("synthetic source must parse")).0)];
        let mut core=Core::new(&parser,&documents).unwrap();core.link_all();
        let parent=core.declared().iter().copied().find(|symbol|core.symbol(*symbol).name=="parent").unwrap();
        let child=core.declared().iter().copied().find(|symbol|core.symbol(*symbol).name=="child").unwrap();
        let view=core.symbol(parent);let scope=view.scope;let at=core.grammar().first(view.origin.node().unwrap(),"name").unwrap();
        let mut session=Session::new(core,128).unwrap();
        let term=session.resolve_scheduled(at,scope,session.store.empty_environment()).unwrap();
        let mut state=State::new(&mut session);state.check_selected_component(term);
        assert!(state.diagnostics.as_slice().is_empty(),"{:?}",state.diagnostics.as_slice());
        let (_,environment)=state.context(term).unwrap();
        let view=state.session.core.symbol(child);let scope=view.scope;let at=state.session.core.grammar().first(view.origin.node().unwrap(),"name").unwrap();
        let term=state.session.resolve_scheduled(at,scope,environment).unwrap();
        let (symbol,environment)=state.context(term).unwrap();
        drop(state);
        let facts=check_for_publication(&mut session,symbol,environment);
        assert!(facts.diagnostics.is_empty(),"{:?}",facts.diagnostics);
        assert_eq!(facts.target_scopes.len(),2);
        let mut paths=Vec::new();
        for attachment in facts.target_scopes.values() {
            assert_eq!(session.core.grammar().rule(attachment.clause),"target_scope_clause");
            let mut names=session.store.creation_sites(session.store.instance_key(attachment.instance).creation).map(|symbol|session.core.symbol(symbol).name.clone()).collect::<Vec<_>>();names.reverse();paths.push(names);
            let selected=session.published_application(attachment.module).unwrap().0;
            assert_eq!(session.core.symbol(selected).name,"Meta");
        }
        paths.sort();assert_eq!(paths,vec![vec!["parent".to_string()],vec!["parent".to_string(),"child".to_string()]]);
        assert_eq!(session.store.counters.instances,2);
    }).unwrap();
}
