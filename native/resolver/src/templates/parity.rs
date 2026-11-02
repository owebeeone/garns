//! Phase-scoped replay of reference queries. This adapter emits the reference's
//! identity tuple for comparison; it is not the public graph adapter or switchover.
mod historical;
mod retained;
use super::capture_uses::{CandidateState, SelectionOutcome};
use super::guard_projection::InputPath;
use super::guard_proofs::Facet;
use super::matching::MatchReason;
use super::*;
use crate::cst::{after_token, nodes};
use crate::declarations::{
    Core,
    model::{Entity, Id, Origin, ScopeId, SymbolId},
};
use crate::intern::{Map, map};
use garns_syntax::{Parser, Value};
use serde_json::{Value as Json, json};

fn offset(node: &Value) -> usize {
    match node {
        Value::Tree(tree) => tree.span.map_or(0, |span| span.start.offset),
        Value::Token(token) => token.span.start.offset,
    }
}

/// Replay a prepared program batch. Every query gets an outcome, including scopes
/// or services not implemented yet; comparison must not silently discard failures.
/// `observe_selection_decisions` adds source-entry snapshots. An `entry_create`
/// uses the explicitly bounded historical source-operation harness; plain/alias
/// queries do not reconstruct captured environments or callers. Optional
/// `max_depth` (1..=65536, default 65536) exercises real resource-limit records.
pub fn replay_plain(batch: &Json) -> std::result::Result<Vec<Json>, String> {
    let observe = batch["observe_selection_decisions"]
        .as_bool()
        .unwrap_or(false);
    let max_depth = match batch.get("max_depth") {
        None => 65_536,
        Some(value) => value
            .as_u64()
            .filter(|depth| (1..=65_536).contains(depth))
            .ok_or("max_depth must be an integer in 1..=65536")? as usize,
    };
    let parser = Parser::embedded()?;
    crate::stack::run(65_536, || {
        let mut results = Vec::new();
        for (program_index, program) in batch["programs"]
            .as_array()
            .ok_or("missing programs")?
            .iter()
            .enumerate()
        {
            let mut documents = Vec::new();
            let mut aliases = map();
            for file in program["files"].as_array().ok_or("missing files")? {
                let path = file["path"].as_str().ok_or("missing path")?.to_owned();
                let source = file["source"].as_str().ok_or("missing source")?;
                let (tree, _) = parser
                    .parse(source)
                    .map_err(|_| "cannot parse captured source")?;
                aliases.insert(
                    path.clone(),
                    file["stable"]
                        .as_str()
                        .ok_or("missing stable path")?
                        .to_owned(),
                );
                documents.push((path, tree));
            }
            let mut core = Core::new(&parser, &documents)?;
            core.link_all();
            let mut session = Session::new(core, max_depth).map_err(|error| error.message)?;
            // A failed global registration is recorded for each affected query,
            // rather than being erased from the denominator.
            let _ = session.register_specializations();
            if !session.registration_diagnostics.is_empty() {
                let diagnostics: Vec<_> = session
                    .registration_diagnostics
                    .iter()
                    .map(|error| {
                        json!([
                            error.code,
                            error.message,
                            aliases.get(&error.file).unwrap_or(&error.file),
                            error.line,
                            error.column
                        ])
                    })
                    .collect();
                results.push(json!({"setup": program_index, "diagnostics": diagnostics}));
            }
            let uids: Map<SymbolId, String> = session
                .core
                .symbols()
                .map(|(id, symbol)| {
                    let (file, at) = match symbol.origin {
                        Origin::Builtin => ("<builtin>".to_owned(), 0),
                        Origin::Node { node, .. } => {
                            let file = session.core.note(id).file;
                            (aliases.get(&file).cloned().unwrap_or(file), offset(node))
                        }
                    };
                    (
                        id,
                        format!("{file}:{at}:{}:{}", symbol.kind().as_str(), symbol.name),
                    )
                })
                .collect();
            let by_uid: Map<String, SymbolId> =
                uids.iter().map(|(&id, uid)| (uid.clone(), id)).collect();
            let files: Map<String, ScopeId> = session
                .core
                .file_scopes()
                .map(|(file, scope)| {
                    (
                        aliases
                            .get(file)
                            .cloned()
                            .unwrap_or_else(|| file.to_owned()),
                        scope,
                    )
                })
                .collect();
            let mut syntax = map();
            let mut anchors = map();
            for (path, root) in &documents {
                let file = aliases.get(path).unwrap();
                let mut pending = vec![root];
                while let Some(node) = pending.pop() {
                    if let Value::Tree(tree) = node
                        && let Some(span) = tree.span
                    {
                        if observe {
                            anchors.insert(node as *const Value as usize, json!({"file": file, "node": [parser.symbol(tree.kind), span.start.offset, span.end.offset]}));
                        }
                        syntax.insert(
                            (
                                file.clone(),
                                parser.symbol(tree.kind).to_owned(),
                                span.start.offset,
                                span.end.offset,
                            ),
                            node,
                        );
                    } else if observe && let Value::Token(token) = node {
                        anchors.insert(node as *const Value as usize, json!({"file": file, "node": [parser.symbol(token.kind), token.span.start.offset, token.span.end.offset]}));
                    }
                    pending.extend(nodes(node));
                }
            }
            for query in program["queries"].as_array().ok_or("missing queries")? {
                let index = &query["index"];
                // Opt-in source aliases are authored entry operations, not a
                // reconstruction of an old speculative capture environment.
                let historical = if observe && query.get("entry_create").is_some() {
                    match historical::entry(&session, query, &documents, &aliases, &uids, &by_uid) {
                        Ok(entry) => Some(entry),
                        Err(reason) => {
                            results.push(json!({"index": index, "unavailable": reason}));
                            continue;
                        }
                    }
                } else {
                    None
                };
                let entry = if let Some(entry) = &historical {
                    Some((entry.scope, entry.node))
                } else if observe {
                    query["entry_alias"].as_str().and_then(|uid| {
                        let symbol = session.core.symbol(*by_uid.get(uid)?);
                        Some((symbol.members()?, after_token(symbol.origin.node()?, "=")?))
                    })
                } else {
                    let scope = scope(&session, &query["scope"], &files, &by_uid);
                    let node_key = (
                        query["file"].as_str().unwrap_or_default().to_owned(),
                        query["node"][0].as_str().unwrap_or_default().to_owned(),
                        query["node"][1].as_u64().unwrap_or(0) as usize,
                        query["node"][2].as_u64().unwrap_or(0) as usize,
                    );
                    scope.zip(syntax.get(&node_key).copied())
                };
                let Some((scope, node)) = entry else {
                    results.push(json!({"index": index, "unavailable": "query scope or authored node is not represented"}));
                    continue;
                };
                let records_before = session.selection_decisions.len();
                // The capture records diagnostics added *during this call*. The
                // Python run has already registered declarations before these
                // queries. Keep setup diagnostics separately, not on every query.
                let resolved = if historical.is_some() {
                    historical::execute(&mut session, node, scope)
                } else {
                    {
                        let site = session.source_site(node, scope);
                        session.run_source(
                            super::retained_selection::source_task::Source::RegisteredEntry(site),
                            session.store.empty_environment(),
                        )
                    }
                };
                let preparation_before = observe.then(|| retained::work(&session));
                let preparation_error = if observe {
                    session.materialize_retained_report().err()
                } else {
                    None
                };
                let work_before = observe.then(|| retained::work(&session));
                let (mut row, outcome) = match resolved {
                    Ok(term) => {
                        let kind = if session.store.contains_dependent(term) {
                            "pending"
                        } else {
                            "success"
                        };
                        let projected = if historical.is_some() {
                            historical::reference_identity(&session, term, &uids)
                        } else {
                            identity(&session, term, &uids, 0, &mut 100_000)
                        };
                        match projected {
                            Some(identity) => {
                                let outcome = if observe {
                                    json!({"kind": kind, "identity": identity, "resolved_identity": retained::root_identity(&session, session.store.unalias(term), &uids, &aliases, &anchors)})
                                } else {
                                    Json::Null
                                };
                                (
                                    json!({"index": index, "result": identity, "diagnostics": []}),
                                    outcome,
                                )
                            }
                            None => (
                                if observe {
                                    json!({"index": index, "plain_identity_unavailable": true})
                                } else {
                                    json!({"index": index, "unavailable": "result identity needs a later-phase adapter"})
                                },
                                if observe {
                                    json!({"kind": kind, "resolved_identity": retained::root_identity(&session, session.store.unalias(term), &uids, &aliases, &anchors)})
                                } else {
                                    Json::Null
                                },
                            ),
                        }
                    }
                    Err(error) => (
                        json!({"index": index, "raised": "StopResolution", "diagnostics": [[error.code, error.message, aliases.get(&error.file).unwrap_or(&error.file), error.line, error.column]]}),
                        json!({"kind": "hard", "code": error.code, "file": aliases.get(&error.file).unwrap_or(&error.file), "line": error.line, "column": error.column}),
                    ),
                };
                if observe {
                    let decisions = decision_snapshot(&session, &uids);
                    let retained = retained::snapshot(&session, &uids, &aliases, &anchors);
                    let work_after = retained::work(&session);
                    let source_node = match node {
                        Value::Tree(tree) => tree.span.map(|span| {
                            json!([parser.symbol(tree.kind), span.start.offset, span.end.offset])
                        }),
                        Value::Token(token) => Some(json!([
                            parser.symbol(token.kind),
                            token.span.start.offset,
                            token.span.end.offset
                        ])),
                    };
                    row["observation"] = json!({
                        "schema": "garns-source-selection-v1",
                        "execution": "authored-source-entry",
                        "limits": {"max_depth": max_depth},
                        "source": {"program": program_index, "entry_alias": query["entry_alias"], "file": query["file"], "node": source_node, "scope": query["scope"], "files": program["files"]},
                        "context": {"initial_environment": "empty", "nested_binding_uses": "established-by-source-execution", "historical_context_replay": false},
                        "outcome": outcome,
                        "records_before": records_before,
                        "records_after": session.selection_decisions.len(),
                        "snapshot_scope": "all-retained-decisions-after-entry",
                        "cause_coverage": "matching plus retained-route final causes/default facets; per-stage trace unavailable",
                        "decisions": decisions,
                        "retained": retained,
                        "work": work_after,
                        "report_preparation":{"before":preparation_before,"after":work_before,"error":preparation_error.map(|failure|json!({"code":failure.code,"message":failure.message}))},
                        "reporting_work":{"roots":session.store.counters.reporting_roots,"nodes":session.store.counters.reporting_nodes.get(),"path_steps":session.store.counters.reporting_path_steps.get()},
                        "observer_work_unchanged": work_before.as_ref() == Some(&work_after),
                    });
                    if let Some(entry) = historical {
                        row["observation"]["source"]["file"] =
                            entry.context["target"]["file"].clone();
                        row["observation"]["source"]["scope"] =
                            entry.context["target"]["scope"].clone();
                        row["observation"]["context"]["historical_context_replay"] = json!(true);
                        row["observation"]["historical_operation"] = entry.context;
                    }
                }
                results.push(row);
            }
        }
        Ok::<_, String>(results)
    })?
}

fn scope(
    session: &Session<'_>,
    key: &Json,
    files: &Map<String, ScopeId>,
    symbols: &Map<String, SymbolId>,
) -> Option<ScopeId> {
    let tag = key[0].as_str()?;
    if tag == "file" {
        return files.get(key[1].as_str()?).copied();
    }
    let owner = symbols.get(key[1].as_str()?)?;
    let symbol = session.core.symbol(*owner);
    if tag == "prefix" {
        let formal = symbol.formals.get(key[2].as_u64()? as usize)?;
        let Entity::Formal(formal) = &session.core.symbol(*formal).entity else {
            return None;
        };
        Some(formal.constraint_scope)
    } else {
        symbol.members()
    }
}

/// Debug projection only: no interned IDs or caller tokens escape this adapter.
/// Hash-map records and unordered captures/causes are sorted. Candidate order is
/// authoritative registration order and is deliberately preserved.
fn decision_snapshot(session: &Session<'_>, uids: &Map<SymbolId, String>) -> Vec<Json> {
    let mut records = Vec::new();
    for (&term, record) in &session.selection_decisions {
        let outcome = match &record.outcome {
            SelectionOutcome::Pending => json!({"kind": "pending"}),
            SelectionOutcome::Primary => {
                json!({"kind": "primary", "selected": uids[&record.primary]})
            }
            SelectionOutcome::Selected(symbol) => {
                json!({"kind": "selected", "selected": uids[symbol]})
            }
            SelectionOutcome::NoImplementation => json!({"kind": "no-implementation"}),
            SelectionOutcome::Ambiguous(candidates) => {
                let candidates: Vec<_> = candidates
                    .iter()
                    .map(|id| &uids[&SymbolId::from_index(*id as usize)])
                    .collect();
                json!({"kind": "ambiguous", "candidates": candidates})
            }
            SelectionOutcome::HardFailure(code) => json!({"kind": "hard", "code": code}),
        };
        let mut candidates = Vec::new();
        for (ordinal, candidate) in record.candidates.iter().enumerate() {
            let stage = match candidate.state {
                CandidateState::PatternRejected => "pattern",
                CandidateState::AdmissionRejected => "admission",
                CandidateState::ReplayRejected => "replay",
                CandidateState::GuardRejected => "guard",
                // Pending can originate in replay or guard evaluation; the
                // retained state does not yet distinguish the operation.
                CandidateState::Pending => "pending-stage-unavailable",
                CandidateState::Viable => "viable",
            };
            let status = if candidate.failure.is_some() {
                "hard"
            } else if candidate.state == CandidateState::Pending {
                "pending"
            } else if candidate.state == CandidateState::Viable {
                "viable"
            } else {
                "rejected"
            };
            let reason = candidate.matching.reason.map(|reason| match reason {
                MatchReason::Kind => "kind",
                MatchReason::Shape => "shape",
                MatchReason::Value => "value",
                MatchReason::FamilySignature => "family-signature",
                MatchReason::RepeatedCapture => "repeated-capture",
            });
            let mut causes: Vec<_> = candidate
                .matching
                .causes
                .iter()
                .map(|&(path, facet)| {
                    let facet = match facet {
                        Facet::Value => "value",
                        Facet::Kind => "kind",
                        Facet::Type => "type",
                        Facet::Validity => "validity",
                        Facet::Shape => "shape",
                        Facet::Member => "member",
                    };
                    json!({"path": input_path(session, path, uids), "facet": facet})
                })
                .collect();
            sort_json(&mut causes);
            let mut captures: Vec<_> = candidate.matching.captures.iter().map(|&(symbol, path)| {
                json!({"formal": uids[&symbol], "path": input_path(session, path, uids)})
            }).collect();
            sort_json(&mut captures);
            let deferred: Vec<_> = candidate.matching.deferred.iter().map(|&(pattern, actual, path)| {
                json!({"pattern": observed_identity(session, pattern, uids), "actual": observed_identity(session, actual, uids), "path": input_path(session, path, uids)})
            }).collect();
            candidates.push(json!({
                "candidate": uids[&candidate.candidate], "record_ordinal": ordinal, "stage": stage, "status": status,
                "failure": candidate.failure, "match_reason": reason,
                "reason_available": reason.is_some() || candidate.failure.is_some() || status == "viable",
                "needed_for_choice": candidate.needed_for_choice,
                "matched": candidate.matching.matched, "requires_replay": candidate.matching.replay,
                "captures": captures, "matching_causes": causes, "deferred": deferred,
            }));
        }
        records.push(json!({"application": observed_identity(session, term, uids), "primary": uids[&record.primary], "outcome": outcome, "candidates": candidates}));
    }
    sort_json(&mut records);
    records
}

fn sort_json(values: &mut [Json]) {
    values.sort_by_cached_key(Json::to_string);
}

fn observed_identity(session: &Session<'_>, term: TermId, uids: &Map<SymbolId, String>) -> Json {
    retained::term_identity(session, term, uids, 0, &mut 100_000)
}

/// Paths are projected iteratively and bounded independently of resolver depth.
/// A missing projection is visible; it is never replaced with an empty cause.
fn input_path(session: &Session<'_>, mut path: u32, uids: &Map<SymbolId, String>) -> Json {
    let mut steps = Vec::new();
    for _ in 0..256 {
        session
            .store
            .counters
            .reporting_path_steps
            .set(session.store.counters.reporting_path_steps.get() + 1);
        let (parent, step) = match *session.guard_proofs.paths.get(path) {
            InputPath::Root(symbol) => {
                steps.push(json!(["root", uids[&symbol]]));
                steps.reverse();
                return json!(steps);
            }
            InputPath::Binding(parent, symbol) => (parent, json!(["binding", uids[&symbol]])),
            InputPath::Element(parent, index) => (parent, json!(["element", index])),
            InputPath::Slice(parent, start, end) => (parent, json!(["slice", start, end])),
            InputPath::Argument(parent, index) => (parent, json!(["argument", index])),
            InputPath::Family(parent) => (parent, json!(["family"])),
            InputPath::Target(parent) => (parent, json!(["target"])),
            InputPath::Reference(parent) => (parent, json!(["reference"])),
            InputPath::Surface(parent) => (parent, json!(["surface"])),
        };
        steps.push(step);
        path = parent;
    }
    json!({"unavailable": "input path exceeds the 256-step adapter bound"})
}

fn environment(
    session: &Session<'_>,
    mut env: EnvironmentId,
    uids: &Map<SymbolId, String>,
    depth: usize,
    budget: &mut usize,
) -> Option<Vec<Json>> {
    let mut bindings = map();
    loop {
        for &(symbol, term) in session.store.bindings(env) {
            bindings.entry(symbol).or_insert(term);
        }
        if let Some(parent) = session.store.parent_environment(env) {
            env = parent;
        } else {
            break;
        }
    }
    let mut bindings: Vec<_> = bindings.into_iter().collect();
    bindings.sort_by_key(|&(symbol, _)| &uids[&symbol]);
    bindings
        .into_iter()
        .map(|(symbol, term)| {
            Some(json!([
                uids[&symbol],
                identity(session, term, uids, depth + 1, budget)?
            ]))
        })
        .collect()
}

fn identity(
    session: &Session<'_>,
    term: TermId,
    uids: &Map<SymbolId, String>,
    depth: usize,
    budget: &mut usize,
) -> Option<Json> {
    // The reference tuple duplicates shared children. Bound this test projection;
    // production identity remains one interned ID, not this expanded JSON shape.
    if depth > 256 || *budget == 0 {
        return None;
    }
    *budget -= 1;
    if let Term::Surface(inner) = *session.store.term(term) {
        let mut view = identity(session, inner, uids, depth + 1, budget)?;
        view[2] = json!(true);
        return Some(view);
    }
    let (symbol, env, args) = match session.store.term(term) {
        Term::Alias { reference, .. } => {
            return identity(session, *reference, uids, depth + 1, budget);
        }
        Term::Declared { reference, .. } => {
            return identity(session, *reference, uids, depth + 1, budget);
        }
        Term::Nominal { symbol, .. }
        | Term::Variable { symbol, .. }
        | Term::FamilyVariable { symbol, .. } => (*symbol, None, None),
        Term::Bound {
            symbol,
            environment,
            ..
        }
        | Term::Family {
            symbol,
            environment,
            ..
        } => (*symbol, Some(*environment), None),
        Term::FamilyView { family, .. } => {
            return identity(session, *family, uids, depth + 1, budget);
        }
        Term::Application {
            family, arguments, ..
        } => {
            let Term::Family {
                symbol,
                environment: outer,
                ..
            } = session.store.term(*family)
            else {
                return None;
            };
            let selected = session
                .selected
                .get(&term)
                .copied()
                .unwrap_or((*symbol, *outer));
            (selected.0, Some(selected.1), Some(*arguments))
        }
        _ => {
            return None;
        }
    };
    let env = if let Some(env) = env {
        environment(session, env, uids, depth + 1, budget)?
    } else {
        Vec::new()
    };
    let mut args_json = Vec::new();
    if let Some(args) = args {
        for term in session.store.elements(args) {
            args_json.push(identity(session, term, uids, depth + 1, budget)?);
        }
    }
    Some(json!([uids.get(&symbol)?, [], false, env, args_json, null]))
}
