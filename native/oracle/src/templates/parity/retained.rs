//! Read-only retained-route observations. Shared recipes are emitted once into a
//! snapshot-local DAG; observing never projects evidence or resumes semantic work.
mod concepts;
mod metrics;
mod recipes;
mod supports;
use super::*;
use crate::declarations::model::ScopeRole;
use crate::templates::retained_candidate::{
    RetainedCandidate, RetainedObligation, RetainedOutcome,
};
use crate::templates::retained_requirements::{
    RequirementOutcome, RequirementPhase, RetainedRequirement,
};
use crate::templates::retained_selection::SelectionFailureCause;
use recipes::Recipes;

fn contextual_limit(reusable: bool, code: Option<&str>) -> bool {
    !reusable && matches!(code, Some("E_ALIAS_LIMIT" | "E_CONCEPT_LIMIT"))
}

pub(super) fn work(session: &Session<'_>) -> Json {
    metrics::work(session)
}

pub(super) fn root_identity(
    session: &Session<'_>,
    term: TermId,
    uids: &Map<SymbolId, String>,
    aliases: &Map<String, String>,
    anchors: &Map<usize, Json>,
) -> Json {
    if let Term::PendingValue {
        syntax,
        environment,
    } = session.store.term(term)
    {
        let Some(&(node, scope)) = session.syntax_nodes.get(*syntax as usize) else {
            return json!({"unavailable": "pending value syntax is absent"});
        };
        let file_scopes = session
            .core
            .file_scopes()
            .map(|(file, scope)| {
                (
                    scope,
                    aliases
                        .get(file)
                        .cloned()
                        .unwrap_or_else(|| file.to_owned()),
                )
            })
            .collect();
        return json!({"pending_value": source_context(session, Some(node as *const Value as usize), scope, *environment, uids, &file_scopes, anchors)});
    }
    term_identity(session, term, uids, 0, &mut 100_000)
}

pub(super) fn term_identity(
    session: &Session<'_>,
    term: TermId,
    uids: &Map<SymbolId, String>,
    depth: usize,
    budget: &mut usize,
) -> Json {
    if depth > 256 || *budget == 0 {
        return json!({"unavailable": "term projection exceeds adapter bound"});
    }
    if let Some(value) = identity(session, term, uids, depth, budget) {
        return value;
    }
    *budget = budget.saturating_sub(1);
    match session.store.term(term) {
        Term::Constant { value, ty } => {
            let value = match session.constants.get(value.0) {
                garns_values::Constant::Integer(value) => {
                    json!({"kind": "integer", "value": value.to_string()})
                }
                garns_values::Constant::Boolean(value) => {
                    json!({"kind": "boolean", "value": value})
                }
                garns_values::Constant::Text(value) => {
                    json!({"kind": "text", "value": value.as_str()})
                }
                garns_values::Constant::List(_) => {
                    return json!({"unavailable": "list constant projection"});
                }
            };
            json!({"constant": value, "type": term_identity(session, *ty, uids, depth + 1, budget)})
        }
        Term::Application {
            family, arguments, ..
        } => json!({
            "family": term_identity(session, *family, uids, depth + 1, budget),
            "arguments": session.store.elements(*arguments).map(|term| term_identity(session, term, uids, depth + 1, budget)).collect::<Vec<_>>()
        }),
        Term::PendingApplication { family, segments } => {
            let segments: Vec<_> = segments.iter().map(|segment| match segment {
                Segment::Known(pack) => json!({"known": session.store.elements(*pack)
                    .map(|term| term_identity(session, term, uids, depth + 1, budget)).collect::<Vec<_>>()}),
                Segment::Pending(term) => json!({"pending": term_identity(session, *term, uids, depth + 1, budget)}),
            }).collect();
            json!({"pending_application": {"family": term_identity(session, *family, uids, depth + 1, budget), "segments": segments}})
        }
        Term::Family {
            symbol,
            environment,
            ..
        }
        | Term::Bound {
            symbol,
            environment,
            ..
        } => {
            json!({"symbol": uids[symbol], "environment": bindings(session, *environment, uids, depth, budget)})
        }
        Term::Alias { reference, .. } | Term::Declared { reference, .. } => {
            term_identity(session, *reference, uids, depth + 1, budget)
        }
        Term::FamilyView { family, .. } => term_identity(session, *family, uids, depth + 1, budget),
        Term::Pack(pack) => {
            json!({"pack": session.store.elements(*pack).map(|term| term_identity(session, term, uids, depth + 1, budget)).collect::<Vec<_>>()})
        }
        Term::Member { receiver, name } => {
            json!({"receiver": term_identity(session, *receiver, uids, depth + 1, budget), "member": name})
        }
        _ => json!({"unavailable": "term identity is outside the source adapter"}),
    }
}

fn bindings(
    session: &Session<'_>,
    mut environment: EnvironmentId,
    uids: &Map<SymbolId, String>,
    depth: usize,
    budget: &mut usize,
) -> Vec<Json> {
    let mut bindings = map();
    loop {
        for &(symbol, term) in session.store.bindings(environment) {
            bindings.entry(symbol).or_insert(term);
        }
        if let Some(parent) = session.store.parent_environment(environment) {
            environment = parent;
        } else {
            break;
        }
    }
    let mut bindings: Vec<_> = bindings.into_iter().collect();
    bindings.sort_by_key(|(symbol, _)| &uids[symbol]);
    bindings
        .into_iter()
        .map(|(symbol, term)| {
            json!([
                uids[&symbol],
                term_identity(session, term, uids, depth + 1, budget)
            ])
        })
        .collect()
}

fn environment_layers(
    session: &Session<'_>,
    mut environment: EnvironmentId,
    uids: &Map<SymbolId, String>,
) -> Vec<Json> {
    let mut layers = Vec::new();
    loop {
        let mut bindings: Vec<_> = session
            .store
            .bindings(environment)
            .iter()
            .copied()
            .collect();
        bindings.sort_by_key(|(symbol, _)| &uids[symbol]);
        let bindings: Vec<_> = bindings
            .into_iter()
            .map(|(symbol, term)| json!([uids[&symbol], observed_identity(session, term, uids)]))
            .collect();
        layers.push(json!({"owner": session.store.environment_owner(environment).map(|owner| &uids[&owner]), "bindings": bindings}));
        if let Some(parent) = session.store.parent_environment(environment) {
            environment = parent;
        } else {
            break;
        }
    }
    layers
}

fn scope_lineage(
    session: &Session<'_>,
    mut scope: ScopeId,
    uids: &Map<SymbolId, String>,
    file_scopes: &Map<ScopeId, String>,
) -> Vec<Json> {
    let mut lineage = Vec::new();
    loop {
        let view = session.core.scope(scope);
        let (role, owner) = match view.role {
            ScopeRole::Owned(owner) => ("owned", json!(uids[&owner])),
            ScopeRole::Builtins => ("builtins", Json::Null),
            ScopeRole::File(_) => ("file", json!(file_scopes[&scope])),
        };
        let mut visible: Vec<_> = session
            .core
            .names(scope)
            .iter()
            .map(|(_, symbol)| uids[&symbol].clone())
            .collect();
        visible.sort();
        lineage.push(json!({"role": role, "owner": owner, "visible": visible}));
        if let Some(parent) = view.parent {
            scope = parent;
        } else {
            break;
        }
    }
    lineage
}

fn candidate(
    session: &Session<'_>,
    candidate: &RetainedCandidate,
    uids: &Map<SymbolId, String>,
    aliases: &Map<String, String>,
    file_scopes: &Map<ScopeId, String>,
    anchors: &Map<usize, Json>,
    applications: &Map<TermId, usize>,
    needed_for_choice: Option<bool>,
    recipes: &mut Recipes,
) -> Json {
    let outcome = match candidate.outcome {
        RetainedOutcome::Viable => "viable",
        RetainedOutcome::Rejected => "rejected",
        RetainedOutcome::Pending => "pending",
        RetainedOutcome::Hard => "hard",
    };
    let (stage, reason) = match candidate.state {
        CandidateState::PatternRejected => (
            "pattern",
            candidate
                .matching
                .reason
                .map(|reason| format!("{reason:?}")),
        ),
        CandidateState::AdmissionRejected => ("admission-or-default", None),
        CandidateState::ReplayRejected => (
            "replay",
            (candidate.failure.is_none()).then(|| "replay-mismatch".to_owned()),
        ),
        CandidateState::GuardRejected => (
            "guard",
            (candidate.failure.is_none()).then(|| "guard-false".to_owned()),
        ),
        CandidateState::Pending => ("pending", Some("unresolved".to_owned())),
        CandidateState::Viable => ("viable", Some("accepted".to_owned())),
    };
    let reason = candidate
        .failure
        .as_ref()
        .map(|failure| failure.code.to_owned())
        .or(reason);
    let failure = candidate.failure.as_ref().map(|failure| json!({
        "code": failure.code, "origin": if candidate.failure_at_callsite { "current-caller" } else { "authored" },
        "file": aliases.get(&failure.file).unwrap_or(&failure.file), "line": failure.line, "column": failure.column,
    }));
    let cause = recipes.insert(session, candidate.cause, uids);
    let defaults: Vec<_> = candidate.defaults.iter().map(|binding| {
        let facets: Vec<_> = binding.facets.iter().map(|recipe| recipes.insert(session, *recipe, uids)).collect();
        json!({"formal": uids[&binding.symbol], "value": observed_identity(session, binding.term, uids), "facets": facets})
    }).collect();
    let obligations: Vec<_> = candidate
        .obligations
        .iter()
        .map(|value| obligation(session, value, uids, file_scopes, anchors))
        .collect();
    let supports: Vec<_> = candidate
        .supports
        .iter()
        .enumerate()
        .map(|(ordinal, value)| {
            supports::observe(
                session,
                value,
                ordinal,
                uids,
                aliases,
                file_scopes,
                anchors,
                applications,
                recipes,
            )
        })
        .collect();
    json!({"candidate": uids[&candidate.candidate], "stage": stage, "outcome": outcome,
        "reason": reason, "failure": failure, "cause": cause, "defaults": defaults,
        "needed_for_choice": needed_for_choice, "obligations": obligations, "supports": supports,
        "cause_scope": if outcome == "pending" { "known-prerequisites; unresolved operations are separate obligations" } else { "retained-final-cause" }})
}

fn source_context(
    session: &Session<'_>,
    source: Option<usize>,
    scope: ScopeId,
    environment: EnvironmentId,
    uids: &Map<SymbolId, String>,
    file_scopes: &Map<ScopeId, String>,
    anchors: &Map<usize, Json>,
) -> Json {
    let view = session.core.scope(scope);
    let owner = match view.role {
        ScopeRole::Owned(symbol) => json!(uids[&symbol]),
        ScopeRole::Builtins => json!("<builtin>"),
        ScopeRole::File(_) => json!(file_scopes[&scope]),
    };
    let mut visible: Vec<_> = session
        .core
        .names(scope)
        .iter()
        .map(|(_, symbol)| uids[&symbol].clone())
        .collect();
    visible.sort();
    json!({"source": source.map(|source| anchors.get(&source).cloned().unwrap_or_else(|| json!({"unavailable": "source anchor not in parsed documents"}))),
        "scope": {"owner": owner, "visible": visible, "lineage": scope_lineage(session, scope, uids, file_scopes)},
        "environment": bindings(session, environment, uids, 0, &mut 100_000),
        "environment_layers": environment_layers(session, environment, uids), "environment_layer_order": "inner-to-outer"})
}

fn obligation(
    session: &Session<'_>,
    value: &RetainedObligation,
    uids: &Map<SymbolId, String>,
    file_scopes: &Map<ScopeId, String>,
    anchors: &Map<usize, Json>,
) -> Json {
    let mut context = source_context(
        session,
        Some(value.source),
        value.scope,
        value.environment,
        uids,
        file_scopes,
        anchors,
    );
    context["stage"] = json!(match value.stage {
        CandidateState::ReplayRejected => "replay",
        CandidateState::GuardRejected => "guard",
        _ => "unavailable",
    });
    context
}

fn requirement(
    session: &Session<'_>,
    value: &RetainedRequirement,
    uids: &Map<SymbolId, String>,
    aliases: &Map<String, String>,
    file_scopes: &Map<ScopeId, String>,
    anchors: &Map<usize, Json>,
    recipes: &mut Recipes,
) -> Json {
    let phase = match value.phase {
        RequirementPhase::Entry => "entry",
        RequirementPhase::Fallback => "fallback",
    };
    let outcome = match value.outcome {
        RequirementOutcome::Absent => "absent",
        RequirementOutcome::Unreached => "unreached",
        RequirementOutcome::True => "true",
        RequirementOutcome::False => "false",
        RequirementOutcome::Pending => "pending",
        RequirementOutcome::Failure => "failure",
    };
    let reached = !matches!(
        value.outcome,
        RequirementOutcome::Absent | RequirementOutcome::Unreached
    );
    let failure = value.failure.as_ref().map(|failure| json!({
        "code": failure.code, "origin": if value.failure_at_callsite { "current-caller" } else { "authored" },
        "file": aliases.get(&failure.file).unwrap_or(&failure.file), "line": failure.line, "column": failure.column,
    }));
    let cause = value
        .cause
        .map(|cause| recipes.insert(session, cause, uids));
    let obligations: Vec<_> = value
        .obligations
        .iter()
        .map(|value| obligation(session, value, uids, file_scopes, anchors))
        .collect();
    json!({"phase": phase, "outcome": outcome, "reached": reached, "cause": cause,
        "failure": failure, "context": source_context(session, value.source, value.scope, value.environment, uids, file_scopes, anchors),
        "obligations": obligations, "cause_scope": if value.outcome == RequirementOutcome::Pending { "known-prerequisites; unresolved operations are separate obligations" } else { "retained-requirement-cause" }})
}

pub(super) fn snapshot(
    session: &Session<'_>,
    uids: &Map<SymbolId, String>,
    aliases: &Map<String, String>,
    anchors: &Map<usize, Json>,
) -> Json {
    let file_scopes: Map<_, _> = session
        .core
        .file_scopes()
        .map(|(file, scope)| {
            (
                scope,
                aliases
                    .get(file)
                    .cloned()
                    .unwrap_or_else(|| file.to_owned()),
            )
        })
        .collect();
    let mut applications: Vec<_> = session
        .retained_selections
        .iter()
        .map(|(term, selection)| (observed_identity(session, *term, uids), *term, selection))
        .collect();
    applications.sort_by_cached_key(|(application, _, _)| application.to_string());
    let application_indices: Map<_, _> = applications
        .iter()
        .enumerate()
        .map(|(index, (_, term, _))| (*term, index))
        .collect();
    let mut recipes = Recipes::new();
    let applications: Vec<_> = applications
        .into_iter()
        .map(|(application, term, selection)| {
            if !selection.execution_complete {
                let limit = contextual_limit(selection.reusable, selection.failure_snapshot().map(|(failure, _)| failure.code));
                let failure = selection.failure_snapshot().map(|(failure, caller_origin)| json!({
                    "code": failure.code, "origin": if caller_origin { "current-caller" } else { "authored" },
                    "file": aliases.get(&failure.file).unwrap_or(&failure.file), "line": failure.line, "column": failure.column,
                    "source": failure.source_node.map(|source| anchors.get(&source).cloned().unwrap_or_else(|| json!({"unavailable": "source anchor not in parsed documents"}))),
                }));
                return json!({"application": application, "execution_complete": false, "reusable": selection.reusable, "contextual_limit": limit,
                    "candidates": {"unavailable": "execution aborted before complete candidate trace"},
                    "requirements": {"unavailable": "execution aborted; placeholder metadata does not establish reachability"},
                    "failure_cause": {"kind": "unavailable"}, "failure": failure});
            }
            let needed: Map<_, _> = session
                .selection_decisions
                .get(&term)
                .into_iter()
                .flat_map(|record| {
                    record
                        .candidates
                        .iter()
                        .map(|candidate| (candidate.candidate, candidate.needed_for_choice))
                })
                .collect();
            let candidates: Vec<_> = selection
                .candidates
                .iter()
                .map(|value| {
                    candidate(
                        session,
                        value,
                        uids,
                        aliases,
                        &file_scopes,
                        anchors,
                        &application_indices,
                        needed.get(&value.candidate).copied(),
                        &mut recipes,
                    )
                })
                .collect();
            let entry = requirement(session, &selection.entry, uids, aliases, &file_scopes, anchors, &mut recipes);
            let fallback = requirement(session, &selection.fallback, uids, aliases, &file_scopes, anchors, &mut recipes);
            let failure_cause = match selection.failure_cause {
                SelectionFailureCause::Closed => json!({"kind": "closed"}),
                SelectionFailureCause::EntryRequirement => json!({"kind": "entry-requirement"}),
                SelectionFailureCause::Candidate(symbol) => json!({"kind": "candidate", "candidate": uids[&symbol]}),
                SelectionFailureCause::PrimaryRequirement => json!({"kind": "primary-requirement"}),
                SelectionFailureCause::Exhaustion => json!({"kind": "exhaustion"}),
                SelectionFailureCause::ExhaustionPlusPrimary => json!({"kind": "exhaustion-plus-primary"}),
            };
            let limit = contextual_limit(selection.reusable, selection.failure_snapshot().map(|(failure, _)| failure.code));
            json!({"application": application, "execution_complete": true, "reusable": selection.reusable, "contextual_limit": limit, "candidates": candidates, "requirements": {"entry": entry, "fallback": fallback}, "failure_cause": failure_cause})
        })
        .collect();
    let concepts = concepts::observe(
        session,
        uids,
        aliases,
        &file_scopes,
        anchors,
        &application_indices,
        &mut recipes,
    );
    session
        .store
        .counters
        .reporting_nodes
        .set(session.store.counters.reporting_nodes.get() + recipes.nodes.len() as u64);
    json!({"applications": applications, "concepts": concepts, "recipes": recipes.nodes,
        "facet_order": ["value", "kind", "type", "validity", "shape", "member"],
        "coverage": "retained scalar candidate causes/default facets, atomic primary requirements, actual positive scalar supports operations and scalar concept value/interface records; intermediate candidate traces and nonretained causes unavailable"})
}
