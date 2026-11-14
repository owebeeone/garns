//! Canonical concept values and interface proofs, observed without evaluation.
//! First-demand coordinates and reached-body contexts are deliberately separate.
use super::*;
use garns_values::{Constant, validity::Leaf};

fn constant(value: &Constant) -> Json {
    match value {
        Constant::Boolean(value) => json!({"kind": "boolean", "value": value}),
        Constant::Integer(value) => json!({"kind": "integer", "value": value.to_string()}),
        Constant::Text(value) => json!({"kind": "text", "value": value.as_str()}),
        Constant::List(_) => json!({"unavailable": "list concept value projection"}),
    }
}

pub(super) fn observe(
    session: &Session<'_>,
    uids: &Map<SymbolId, String>,
    aliases: &Map<String, String>,
    file_scopes: &Map<ScopeId, String>,
    anchors: &Map<usize, Json>,
    applications: &Map<TermId, usize>,
    recipes: &mut Recipes,
) -> Vec<Json> {
    let mut records: Vec<_> = session
        .retained_concepts
        .values()
        .map(|record| (observed_identity(session, record.application, uids), record))
        .collect();
    records.sort_by_cached_key(|(application, _)| application.to_string());
    records.into_iter().map(|(application, record)| {
        let value = &record.value;
        let selection_index = applications.get(&record.application).copied();
        let selection_outcome = session.selection_decisions.get(&record.application).map(|decision| {
            match &decision.outcome {
                SelectionOutcome::Pending => "pending",
                SelectionOutcome::Primary => "primary",
                SelectionOutcome::Selected(_) => "selected",
                SelectionOutcome::NoImplementation => "no-implementation",
                SelectionOutcome::Ambiguous(_) => "ambiguous",
                SelectionOutcome::HardFailure(_) => "hard",
            }
        });
        let failure = value.failure.as_ref().map(|failure| json!({
            "code": failure.code,
            "origin": if record.failure_at_callsite { "current-caller" } else { "authored" },
            "file": aliases.get(&failure.file).unwrap_or(&failure.file),
            "line": failure.line, "column": failure.column,
            "source": failure.source_node.map(|source| anchors.get(&source).cloned().unwrap_or_else(|| json!({"unavailable": "source anchor not in parsed documents"}))),
        }));
        let body = match (record.body_source, record.body_scope) {
            (Some(source), Some(scope)) => json!({"reached": true,
                "context": source_context(session, Some(source), scope, record.environment, uids, file_scopes, anchors)}),
            (None, None) if value.execution_complete => json!({"reached": false, "context": null}),
            _ => json!({"reached": null, "context": null,
                "unavailable": "incomplete concept execution does not establish body reachability"}),
        };
        let first_demand = json!({
            "source": anchors.get(&record.source).cloned().unwrap_or_else(|| json!({"unavailable": "source anchor not in parsed documents"})),
            "scope_lineage": scope_lineage(session, record.scope, uids, file_scopes),
            "scope": "first-demand coordinates; current caller diagnostics are projected separately",
        });
        let ty = match value.ty.leaf {
            Some(Leaf::Integer) => json!({"lists": value.ty.lists, "leaf": "integer"}),
            Some(Leaf::Boolean) => json!({"lists": value.ty.lists, "leaf": "boolean"}),
            Some(Leaf::Text) => json!({"lists": value.ty.lists, "leaf": "text"}),
            None => json!({"lists": value.ty.lists, "leaf": null}),
            Some(Leaf::Entity(_)) => json!({"unavailable": "entity concept type projection"}),
        };
        let outcome = if value.failure.is_some() { "hard" }
            else if value.value.is_some() { "constant" } else { "pending" };
        let (interface, facets) = if value.execution_complete {
            (json!(recipes.insert(session, record.interface, uids)),
                json!(value.facets.iter().map(|recipe| recipes.insert(session, *recipe, uids)).collect::<Vec<_>>()))
        } else {
            let unavailable = json!({"unavailable": "concept execution incomplete; complete cause unavailable"});
            (unavailable.clone(), unavailable)
        };
        let obligations: Vec<_> = value.obligations.iter()
            .map(|value| obligation(session, value, uids, file_scopes, anchors)).collect();
        json!({"application": application, "primary": uids[&record.primary],
            "selected_symbol": uids[&record.selected], "selection_outcome": selection_outcome,
            "selection_index": selection_index,
            "selection_availability": if selection_index.is_some() { "retained" } else { "unavailable" },
            "selected_environment": bindings(session, record.environment, uids, 0, &mut 100_000),
            "first_demand": first_demand, "body": body,
            "interface_cause": interface,
            "value": {"outcome": outcome, "constant": value.value.as_ref().map(constant),
                "type": ty, "facets": facets, "failure": failure,
                "execution_complete": value.execution_complete, "reusable": value.reusable,
                "contextual_limit": contextual_limit(value.reusable, value.failure.as_ref().map(|failure| failure.code)),
                "contextual_cycle": !value.reusable && value.failure.as_ref().is_some_and(|failure| matches!(failure.code, "E_ALIAS_CYCLE" | "E_CONCEPT_CYCLE")),
                "obligations": obligations,
                "cause_scope": if !value.execution_complete { "unavailable" } else if outcome == "pending" { "known-prerequisites; unresolved operations are separate obligations" } else { "retained-concept-value-facets" }}})
    }).collect()
}
