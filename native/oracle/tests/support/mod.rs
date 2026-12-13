use garns_resolver::cst::after_token;
use garns_resolver::declarations::Core;
use garns_resolver::declarations::model::{Diagnostic, ScopeId};
use garns_resolver::templates::{Session, TermId};
use garns_syntax::Parser;

pub fn program(source: &str, work: impl FnOnce(&mut Session<'_>, ScopeId) + Send) {
    program_with_depth(source, 4096, work);
}

pub fn program_with_depth(
    source: &str,
    max_depth: usize,
    work: impl FnOnce(&mut Session<'_>, ScopeId) + Send,
) {
    // Conformance capture (redesign plan section 3.4); inactive unless GARNS_CAPTURE_DIR is set.
    let capture = garns_resolver::templates::capture::test_name();
    garns_resolver::stack::run(8192, || {
        garns_resolver::templates::capture::install(&capture, &[("/p/main.garns", source)], max_depth);
        let parser = Parser::embedded().unwrap();
        let (root, _) = parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid test program: {source}"));
        let documents = vec![("/p/main.garns".to_owned(), root)];
        let mut core = Core::new(&parser, &documents).unwrap();
        core.link_all();
        assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
        let file = core.file_scopes().next().unwrap().1;
        let scope = core
            .symbol(core.lookup("Test", file).unwrap())
            .members()
            .unwrap();
        let mut session = Session::new(core, max_depth).unwrap();
        // Differential evidence for X-12: every deferred composition is also
        // composed eagerly and compared when this variable is set.
        session.verify_deferred_composition = std::env::var_os("G6AU_VERIFY_COMPOSITION").is_some();
        work(&mut session, scope);
    })
    .unwrap();
}

pub fn reference(
    session: &mut Session<'_>,
    scope: ScopeId,
    name: &str,
) -> Result<TermId, Diagnostic> {
    let view = session
        .core
        .symbol(session.core.names(scope).get(name).unwrap());
    let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
    session.resolve(
        rhs,
        view.members().unwrap(),
        session.store.empty_environment(),
    )
}

pub fn resolve(
    session: &mut Session<'_>,
    scope: ScopeId,
    name: &str,
) -> Result<TermId, Diagnostic> {
    reference(session, scope, name).map(|term| session.store.unalias(term))
}

/// Every work counter, including the Cell counters (omitting those once hid
/// a quadratic), for growth checks.
#[allow(dead_code)]
pub fn counters(s: &Session<'_>) -> Vec<(&'static str, u64)> {
    let c = &s.store.counters;
    vec![
        ("reporting_roots", c.reporting_roots),
        ("source_alias_bodies", c.source_alias_bodies),
        ("source_alias_projections", c.source_alias_projections),
        (
            "source_alias_projection_nodes",
            c.source_alias_projection_nodes,
        ),
        ("reporting_nodes", c.reporting_nodes.get()),
        ("reporting_path_steps", c.reporting_path_steps.get()),
        ("uses_evidence_steps", s.uses.evidence_steps),
        ("uses_environment_steps", s.uses.environment_steps),
        ("uses_pack_evidence_steps", s.uses.pack_evidence_steps),
        ("uses_pack_union_steps", s.uses.pack_union_steps),
        ("uses_lookup_records", s.uses.environment_lookup_state()),
        ("uses_retained_records", s.uses.retained_records()),
        ("projection_path_steps", c.projection_path_steps),
        ("composition_summary_steps", c.composition_summary_steps),
        ("pack_summary_nodes", c.pack_summary_nodes),
        ("retained_preflight_nodes", c.retained_preflight_nodes.get()),
        ("environment_steps", c.environment_steps.get()),
        ("constraint_pairs", c.constraint_pairs),
        ("constraint_members", c.constraint_members),
        ("validity_nodes", c.validity_nodes),
        ("causal_value_nodes", c.causal_value_nodes),
        ("terms", c.terms),
        ("environments", c.environments),
        ("instances", c.instances),
        ("bindings", c.bindings),
        ("expansion_elements", c.expansion_elements),
        ("pack_elements", c.pack_elements),
        ("pattern_steps", c.pattern_steps),
        ("selection_records", c.selection_records),
        ("selection_candidates", c.selection_candidates),
        ("selection_causes", c.selection_causes),
        ("selection_paths", c.selection_paths),
        ("selection_projections", c.selection_projections),
        ("retained_tasks", c.retained_tasks),
        ("retained_runs", c.retained_runs),
        ("retained_concept_bodies", c.retained_concept_bodies),
        ("retained_concept_requests", c.retained_concept_requests),
        ("retained_expression_tasks", c.retained_expression_tasks),
        ("retained_scalar_operators", c.retained_scalar_operators),
        (
            "retained_scalar_source_visits",
            c.retained_scalar_source_visits,
        ),
        ("retained_boolean_operands", c.retained_boolean_operands),
        ("retained_operator_nodes", c.retained_operator_nodes),
        ("retained_operator_lookups", c.retained_operator_lookups),
        ("retained_plan_entries", c.retained_plan_entries),
        ("retained_plan_lookups", c.retained_plan_lookups),
        ("retained_preflight_requests", c.retained_preflight_requests),
        ("retained_preflight_headers", c.retained_preflight_headers),
        ("retained_preflight_edges", c.retained_preflight_edges),
        (
            "retained_preflight_propagations",
            c.retained_preflight_propagations,
        ),
        (
            "retained_failure_recipe_visits",
            c.retained_failure_recipe_visits,
        ),
        ("retained_child_requests", c.retained_child_requests),
        ("retained_context_limits", c.retained_context_limits),
        ("retained_set_node_visits", c.retained_set_node_visits),
        ("retained_set_nodes", c.retained_set_nodes),
        ("retained_set_unions", c.retained_set_unions),
        ("retained_set_lookups", c.retained_set_lookups),
        ("retained_set_iterations", c.retained_set_iterations),
        ("retained_set_conversions", c.retained_set_conversions),
        ("retained_max_depth", c.retained_max_depth),
        ("retained_supports", c.retained_supports),
        ("support_formation_slots", c.support_formation_slots),
        ("support_rebase_slots", c.support_rebase_slots),
        ("support_structural_atoms", c.support_structural_atoms),
        ("composition_deferred", c.composition_deferred),
        ("retained_member_calls", c.retained_member_calls),
        ("retained_member_roots", c.retained_member_roots),
        (
            "retained_formal_member_reads",
            c.retained_formal_member_reads,
        ),
        (
            "retained_deferred_selections",
            c.retained_deferred_selections,
        ),
        ("retained_slot_nodes", c.retained_slot_nodes),
        ("retained_signature_nodes", c.retained_signature_nodes),
        ("retained_argument_values", c.retained_argument_values),
        ("retained_default_values", c.retained_default_values),
        ("retained_constructor_values", c.retained_constructor_values),
        ("composition_root_visits", c.composition_root_visits),
        (
            "composition_materializations",
            c.composition_materializations,
        ),
        (
            "composition_materialized_atoms",
            c.composition_materialized_atoms,
        ),
        ("composition_map_descriptors", c.composition_map_descriptors),
        ("composition_map_segments", c.composition_map_segments),
        ("composition_map_hashing", c.composition_map_hashing),
        ("composition_map_comparisons", c.composition_map_comparisons),
        ("composition_map_steps", c.composition_map_steps),
        ("composition_map_hits", c.composition_map_hits),
        ("composition_map_entries", c.composition_map_entries),
        ("support_interface_visits", c.support_interface_visits),
        ("retained_publication_rows", c.retained_publication_rows),
        ("retained_polls", c.retained_polls),
        ("retained_requests", c.retained_requests),
        ("retained_join_slots", c.retained_join_slots),
        ("retained_notifications", c.retained_notifications),
        ("retained_stall_passes", c.retained_stall_passes),
        ("retained_stall_graph_visits", c.retained_stall_graph_visits),
        ("retained_peak_live_tasks", c.retained_peak_live_tasks),
        ("retained_defaults", c.retained_defaults),
        ("retained_admissions", c.retained_admissions),
        ("retained_replays", c.retained_replays),
        ("retained_guards", c.retained_guards),
        ("retained_entry_requirements", c.retained_entry_requirements),
        (
            "retained_fallback_requirements",
            c.retained_fallback_requirements,
        ),
        ("retained_markers", c.retained_markers),
        ("retained_bindings", c.retained_bindings),
        ("recipe_abstractions", c.recipe_abstractions),
        ("recipe_instantiations", c.recipe_instantiations),
        ("ordering_pairs", c.ordering_pairs),
        ("normalization_steps", c.normalization_steps),
        ("frames", c.frames),
    ]
}

/// Each uncached authored root owns one runtime; children stay in that runtime.
pub fn assert_scheduler_roots(s: &Session<'_>) {
    assert_eq!(
        s.store.counters.retained_runs,
        s.route_audit.scheduler.get("entry").copied().unwrap_or(0),
        "a dependency started a separate runtime"
    );
    assert!(
        s.route_audit.root.is_empty(),
        "legacy root transitions: {:?}",
        s.route_audit.root
    );
    assert!(
        s.route_audit.in_task.is_empty(),
        "legacy nested transitions: {:?}",
        s.route_audit.in_task
    );
}
