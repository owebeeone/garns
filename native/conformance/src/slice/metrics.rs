use crate::growth::Metrics;

/// Keep both value and semantic pack stores visible to the growth check.
pub(super) fn metrics(db: &garns_engine::db::Db<'_>) -> Metrics {
    let (store, runtime, decl) = db.metrics();
    let mut out = Metrics::new();
    macro_rules! fields {
        ($group:expr, $record:expr => $($field:ident),+ $(,)?) => {
            $(out.insert(format!("{}.{}", $group, stringify!($field)), $record.$field as u64);)+
        };
    }
    fields! {
        "work", store.work => unions, node_visits, projection_misses, path_steps,
        classification_steps, matcher_steps, ordering_pairs, environment_steps,
        bindings, pack_elements, instances, frames
    }
    fields! {
        "runtime", runtime => completed_hits, limits, evicted, aborts, components,
        peak_depth, unique_tasks, polls, completed_tasks, requests, join_slot_updates,
        notifications, stall_passes, stall_graph_visits, blocked_tasks_observed,
        peak_live_tasks
    }
    fields! { "set", store.sets => nodes_allocated, lookups, iteration_visits }
    for (group, p) in [("pack", store.packs), ("semantic_pack", store.semantic_packs)] {
        fields! {
            group, p => stored_elements, hashed_elements, hash_ranges, comparisons,
            traversed_elements, arrays, slices, node_visits, concat_nodes,
            structural_storage, power_steps
        }
    }
    let names = [
        "lookups",
        "provenance",
        "files_linked",
        "ancestry",
        "bindings",
        "pack_lookups",
        "specialization_nodes",
    ];
    for (name, value) in names.into_iter().zip(decl) {
        out.insert(format!("decl.{name}"), value);
    }
    out
}
