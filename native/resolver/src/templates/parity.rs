//! Phase-scoped replay of reference queries. This adapter emits the reference's
//! identity tuple for comparison; it is not the public graph adapter or switchover.
use super::*;
use crate::cst::nodes;
use crate::declarations::{
    Core,
    model::{Entity, Origin, ScopeId, SymbolId},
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
pub fn replay_plain(batch: &Json) -> std::result::Result<Vec<Json>, String> {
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
            let mut session = Session::new(core, 65_536).map_err(|error| error.message)?;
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
            for (path, root) in &documents {
                let file = aliases.get(path).unwrap();
                let mut pending = vec![root];
                while let Some(node) = pending.pop() {
                    if let Value::Tree(tree) = node
                        && let Some(span) = tree.span
                    {
                        syntax.insert(
                            (
                                file.clone(),
                                parser.symbol(tree.kind).to_owned(),
                                span.start.offset,
                                span.end.offset,
                            ),
                            node,
                        );
                    }
                    pending.extend(nodes(node));
                }
            }
            for query in program["queries"].as_array().ok_or("missing queries")? {
                let index = &query["index"];
                let scope = scope(&session, &query["scope"], &files, &by_uid);
                let node_key = (
                    query["file"].as_str().unwrap_or_default().to_owned(),
                    query["node"][0].as_str().unwrap_or_default().to_owned(),
                    query["node"][1].as_u64().unwrap_or(0) as usize,
                    query["node"][2].as_u64().unwrap_or(0) as usize,
                );
                let (Some(scope), Some(&node)) = (scope, syntax.get(&node_key)) else {
                    results.push(json!({"index": index, "unavailable": "query scope or authored node is not represented"}));
                    continue;
                };
                // The capture records diagnostics added *during this call*. The
                // Python run has already registered declarations before these
                // queries. Keep setup diagnostics separately, not on every query.
                match session.resolve_at(node, scope, session.store.empty_environment(), 0) {
                    Ok(term) => match identity(&session, term, &uids, 0, &mut 100_000) {
                        Some(identity) => results.push(json!({"index": index, "result": identity, "diagnostics": []})),
                        None => results.push(json!({"index": index, "unavailable": "result identity needs a later-phase adapter"})),
                    }
                    Err(error) => results.push(json!({"index": index, "raised": "StopResolution", "diagnostics": [[error.code, error.message, aliases.get(&error.file).unwrap_or(&error.file), error.line, error.column]]})),
                }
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
