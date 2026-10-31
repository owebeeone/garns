//! Counter snapshots make accidental observer work visible.
use super::*;
use crate::declarations::model::Counters;

pub(super) fn work(session: &Session<'_>) -> Json {
    let c = &session.store.counters;
    let Counters {
        lookups,
        provenance,
        files_linked,
        ancestry,
        bindings,
        pack_lookups,
        specialization_nodes,
    } = session.core.counters();
    json!({"tasks": c.retained_tasks, "polls": c.retained_polls,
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
        "retained_child_requests": c.retained_child_requests, "retained_supports": c.retained_supports,
        "retained_publication_rows": c.retained_publication_rows,
        "recipe_abstractions": c.recipe_abstractions, "recipe_instantiations": c.recipe_instantiations,
        "support_formation_slots": c.support_formation_slots,
        "support_interface_visits": c.support_interface_visits})
}
