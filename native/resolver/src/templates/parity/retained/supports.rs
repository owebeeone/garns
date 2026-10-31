//! Support observations read completed canonical records. Child edges address the
//! snapshot's existing selections; missing selection records are never invented.
use super::*;
use crate::templates::retained_support::SupportOutcome;
use crate::templates::retained_support_records::RetainedSupport;

pub(super) fn observe(
    session: &Session<'_>,
    value: &RetainedSupport,
    ordinal: usize,
    uids: &Map<SymbolId, String>,
    aliases: &Map<String, String>,
    file_scopes: &Map<ScopeId, String>,
    anchors: &Map<usize, Json>,
    applications: &Map<TermId, usize>,
    recipes: &mut Recipes,
) -> Json {
    let outcome = match value.outcome {
        SupportOutcome::True => "true",
        SupportOutcome::False => "false",
        SupportOutcome::Pending => "pending",
        SupportOutcome::Hard => "hard",
    };
    let child = value.child.map(|child| {
        let selection = applications.get(&child.application).copied();
        json!({"application": observed_identity(session, child.application, uids),
            "primary": uids[&child.primary],
            "environment": bindings(session, child.environment, uids, 0, &mut 100_000),
            "selection_index": selection,
            "selection_availability": if selection.is_some() { "retained" } else { "not-retained; no child execution inferred" }})
    });
    let failure = value.child_failure.as_ref().map(|failure| {
        json!({"code": failure.code, "file": aliases.get(&failure.file).unwrap_or(&failure.file),
            "line": failure.line, "column": failure.column,
            "source": failure.source_node.map(|source| anchors.get(&source).cloned().unwrap_or_else(|| json!({"unavailable": "source anchor not in parsed documents"})))})
    });
    json!({"operation_ordinal": ordinal, "outcome": outcome,
        "context": source_context(session, Some(value.source), value.scope, value.environment, uids, file_scopes, anchors),
        "child": child, "child_failure": failure,
        "cause": recipes.insert(session, value.cause, uids),
        "cause_scope": if outcome == "pending" { "known-prerequisites; unresolved operation is in candidate obligations" } else { "retained-support-cause" },
        "failure_scope": "actual preparation or child diagnostic before support classification"})
}
