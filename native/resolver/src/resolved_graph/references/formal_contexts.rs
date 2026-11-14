use super::*;

/// The node-only metadata pass cannot compare redundant typed Value records.
/// Recheck the bounded one-formal exception using semantic actual equality.
pub(super) fn validate_formal_contexts(data: &Data) -> Result<(), Error> {
    let metadata = &data.metadata;
    for lookup in &metadata.lookups {
        if lookup.outcome != "ambiguous" || lookup.candidates.len() != 1 {
            continue;
        }
        let formal = lookup.candidates[0];
        let root = metadata.views[lookup.context_view]
            .projection_of
            .unwrap_or(lookup.context_view);
        let mut pending = vec![root];
        let mut seen = BTreeSet::new();
        let mut contexts: Vec<(usize, usize, Vec<(usize, Target)>)> = Vec::new();
        let mut lexical_actuals = Vec::new();
        while let Some(index) = pending.pop() {
            if !seen.insert(index) {
                continue;
            }
            let view = &metadata.views[index];
            if view.members.contains(&formal)
                && view
                    .bindings
                    .iter()
                    .any(|&(candidate, _)| candidate == formal)
            {
                let mut bindings = view.bindings.clone();
                bindings.sort_by_key(|&(formal, _)| formal);
                let owner = metadata.canonical_reference(view.component.unwrap_or(view.facade));
                let definition = metadata.canonical_reference(view.definition);
                if !contexts
                    .iter()
                    .any(|(other_owner, other_definition, other)| {
                        *other_owner == owner
                            && *other_definition == definition
                            && bindings.len() == other.len()
                            && bindings
                                .iter()
                                .zip(other)
                                .all(|(&(af, a), &(bf, b))| af == bf && actuals(data, &[a], &[b]))
                    })
                {
                    contexts.push((owner, definition, bindings));
                }
                lexical_actuals.extend(
                    view.bindings
                        .iter()
                        .filter_map(|&(candidate, actual)| (candidate == formal).then_some(actual)),
                );
            }
            pending.extend(
                view.edges
                    .iter()
                    .map(|&index| &metadata.edges[index])
                    .filter(|edge| matches!(edge.role, "owned_base" | "shared_base"))
                    .map(|edge| edge.target_view),
            );
        }
        if contexts.len() > 1 {
            continue;
        }
        if lookup.mode == "initial" {
            for scope in &metadata.views[root].lexical_scopes {
                lexical_actuals.extend(
                    scope
                        .bindings
                        .iter()
                        .filter_map(|&(candidate, actual)| (candidate == formal).then_some(actual)),
                );
            }
        }
        if lexical_actuals.first().is_some_and(|&first| {
            lexical_actuals
                .iter()
                .any(|&other| !actuals(data, &[first], &[other]))
        }) {
            continue;
        }
        return Err(json_profile::bad(
            "formal ambiguity lacks distinct semantic candidate contexts",
        ));
    }
    Ok(())
}
