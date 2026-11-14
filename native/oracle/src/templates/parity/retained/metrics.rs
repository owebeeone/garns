//! Counter snapshots make accidental observer work visible.
use super::*;
use crate::declarations::model::Counters;

pub(super) fn work(session: &Session<'_>) -> Json {
    let c = &session.store.counters;
    let set = session.guard_proofs.set_metrics();
    let Counters {
        lookups,
        provenance,
        files_linked,
        ancestry,
        bindings,
        pack_lookups,
        specialization_nodes,
    } = session.core.counters();
    let mut work = json!({"tasks": c.retained_tasks, "polls": c.retained_polls,
        "defaults": c.retained_defaults, "admissions": c.retained_admissions,
        "replays": c.retained_replays, "guards": c.retained_guards,
        "entry_requirements": c.retained_entry_requirements, "fallback_requirements": c.retained_fallback_requirements,
        "markers": c.retained_markers, "bindings": c.retained_bindings,
        "matching": c.pattern_steps, "causes": c.selection_causes,
        "paths": c.selection_paths, "projections": c.selection_projections,
        "causal_nodes": c.causal_value_nodes, "environment_steps": c.environment_steps.get(),
        "core": {"lookups": lookups.get(), "provenance": provenance.get(),
            "files_linked": files_linked.get(), "ancestry": ancestry.get(),
            "bindings": bindings.get(), "pack_lookups": pack_lookups.get(),
            "specialization_nodes": specialization_nodes.get()},
        "scheduler": {"requests": c.retained_requests, "join_slots": c.retained_join_slots,
            "notifications": c.retained_notifications, "stall_passes": c.retained_stall_passes,
            "stall_graph_visits": c.retained_stall_graph_visits, "peak_live_tasks": c.retained_peak_live_tasks},
        "retained_runs": c.retained_runs, "retained_plan_entries": c.retained_plan_entries,
        "retained_plan_lookups": c.retained_plan_lookups, "retained_preflight_requests": c.retained_preflight_requests,
        "retained_preflight_headers": c.retained_preflight_headers, "retained_preflight_nodes": c.retained_preflight_nodes.get(),
        "retained_preflight_edges": c.retained_preflight_edges,
        "retained_preflight_propagations": c.retained_preflight_propagations,
        "retained_failure_recipe_visits": c.retained_failure_recipe_visits,
        "retained_context_limits": c.retained_context_limits, "retained_max_depth": c.retained_max_depth,
        "retained_child_requests": c.retained_child_requests, "retained_supports": c.retained_supports,
        "retained_publication_rows": c.retained_publication_rows,
        "recipe_abstractions": c.recipe_abstractions, "recipe_instantiations": c.recipe_instantiations,
        "support_formation_slots": c.support_formation_slots,
        "support_rebase_slots": c.support_rebase_slots,
        "support_interface_visits": c.support_interface_visits});
    work["proof_processing"] = json!({"paths":c.projection_path_steps,"summaries":c.composition_summary_steps,"store_pack_nodes":c.pack_summary_nodes,"uses_evidence":session.uses.evidence_steps,"uses_pack_evidence":session.uses.pack_evidence_steps,"uses_pack_unions":session.uses.pack_union_steps,"uses_environment":session.uses.environment_steps,"uses_records":session.uses.retained_records()});
    work["recipe_sets"] = json!({"node_visits": set.node_visits, "nodes_allocated": set.nodes_allocated,
        "unions": set.unions, "lookups": set.lookups, "iteration_visits": set.iteration_visits,
        "recipe_conversions": set.recipe_conversions});
    work["retained_set_counters"] = json!({"node_visits": c.retained_set_node_visits, "nodes_allocated": c.retained_set_nodes,
        "unions": c.retained_set_unions, "lookups": c.retained_set_lookups, "iteration_visits": c.retained_set_iterations,
        "recipe_conversions": c.retained_set_conversions});
    work["concepts"] = json!({"bodies": c.retained_concept_bodies,
        "requests": c.retained_concept_requests, "expression_tasks": c.retained_expression_tasks,
        "scalar_operators": c.retained_scalar_operators, "scalar_source_visits": c.retained_scalar_source_visits,
        "boolean_operands": c.retained_boolean_operands,
        "operator_nodes": c.retained_operator_nodes, "operator_lookups": c.retained_operator_lookups});
    work
}
