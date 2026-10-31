//! Bounded authored creation-target operation. This is not component creation.
//!
//! The admitted source language has one file, one top-level create, flat module
//! headers, builtin type arguments/defaults, and empty bodies. Its sole caller
//! frame has no instance, bindings, lexical owner, access boundary or substitution
//! token. Reference lookup can only use a frame whose symbol owns the found
//! declaration; this instance owns none. Thus the source-derived frame has no
//! omitted semantic effect while existing resolution executes the target stage.
use super::*;
use crate::cst::descendant_tokens;
use crate::declarations::kinds::{Kind, ParameterKind};
use crate::declarations::model::FormalRole;

pub(super) struct Entry<'a> {
    pub scope: ScopeId,
    pub node: &'a Value,
    pub context: Json,
}

pub(super) fn reference_identity(
    session: &Session<'_>,
    term: TermId,
    uids: &Map<SymbolId, String>,
) -> Option<Json> {
    let mut projected = identity(session, term, uids, 0, &mut 100_000)?;
    if let Some(decision) = session.selection_decisions.get(&term)
        && let SelectionOutcome::Selected(selected) = decision.outcome
    {
        // Native selected-body environments retain primary public formals. The
        // reference's selected Ref retains only the candidate's captured and
        // lexical bindings. Admitted full specializations have neither: they
        // are file-owned and have no candidate formals. Keep the native body
        // environment in resolved_identity; project the reference view here.
        let symbol = session.core.symbol(selected);
        if !symbol.formals.is_empty()
            || session
                .core
                .file_scopes()
                .all(|(_, scope)| scope != symbol.scope)
        {
            return None;
        }
        projected[3] = json!([]);
    }
    Some(projected)
}

pub(super) fn execute<'a>(
    session: &mut Session<'a>,
    node: &'a Value,
    scope: ScopeId,
) -> super::super::resolve::Answer<TermId> {
    let environment = session.store.empty_environment();
    let term = session.resolve_at(node, scope, environment, 0)?;
    // Instantiation supplies omitted actuals. This invokes the existing binder
    // and selector on the authored target, without inventing a bracket AST or
    // obtaining default values from the captured reference result.
    if matches!(session.store.term(term), Term::Family { .. }) {
        session.bracket(term, &[], environment, node, scope, 0)
    } else {
        Ok(term)
    }
}

fn builtin(session: &Session<'_>, text: &str) -> bool {
    session.core.symbols().any(|(_, symbol)| {
        symbol.name == text
            && symbol.kind() == Kind::BuiltinType
            && matches!(symbol.origin, Origin::Builtin)
            && symbol.formals.is_empty()
    })
}

fn atomic_application(session: &Session<'_>, node: &Value, names: &[&str]) -> bool {
    let tokens: Vec<_> = descendant_tokens(node)
        .map(|token| token.text.as_str())
        .collect();
    let Some(head) = tokens.first() else {
        return false;
    };
    if !names.contains(head) {
        return false;
    }
    if tokens.len() == 1 {
        return true;
    }
    if tokens.len() < 4 || tokens[1] != "[" || tokens.last() != Some(&"]") {
        return false;
    }
    tokens[2..tokens.len() - 1]
        .iter()
        .enumerate()
        .all(|(index, token)| {
            if index % 2 == 0 {
                builtin(session, token)
            } else {
                *token == ","
            }
        })
        && tokens.len() % 2 == 0
}

pub(super) fn entry<'a>(
    session: &Session<'a>,
    query: &Json,
    documents: &'a [(String, Value)],
    aliases: &Map<String, String>,
    uids: &Map<SymbolId, String>,
    by_uid: &Map<String, SymbolId>,
) -> std::result::Result<Entry<'a>, &'static str> {
    if documents.len() != 1 {
        return Err("create-target: multiple files require source execution history");
    }
    if !session.registration_diagnostics.is_empty() || !session.core.diagnostics().is_empty() {
        return Err("create-target: registration diagnostics prevent a complete setup");
    }
    let grammar = session.core.grammar();
    let mut declarations = Vec::new();
    for node in nodes(&documents[0].1) {
        if grammar.is(node, "exported_decl") {
            declarations.extend(nodes(node));
        } else {
            declarations.push(node);
        }
    }
    let names: Vec<_> = session
        .core
        .symbols()
        .filter_map(|(_, symbol)| (symbol.kind() == Kind::Module).then_some(symbol.name.as_str()))
        .collect();
    let mut creates = Vec::new();
    for node in declarations {
        match grammar.rule(node) {
            "module_decl" => {
                if !nodes(node).all(|child| {
                    matches!(
                        grammar.rule(child),
                        "name" | "template_parameters" | "module_body"
                    )
                }) {
                    return Err(
                        "create-target: module header needs effects outside the admitted source shape",
                    );
                }
            }
            "specialization_decl" => {
                if !crate::cst::has_token(node, "module")
                    || !nodes(node)
                        .all(|child| matches!(grammar.rule(child), "type_ref" | "module_body"))
                    || !grammar
                        .first(node, "type_ref")
                        .is_some_and(|target| atomic_application(session, target, &names))
                {
                    return Err(
                        "create-target: specialization needs non-atomic or guarded context",
                    );
                }
            }
            "create_decl" => {
                if !nodes(node).all(|child| matches!(grammar.rule(child), "type_ref" | "name")) {
                    return Err("create-target: attached creation context is unavailable");
                }
                creates.push(node);
            }
            _ => {
                return Err("create-target: source contains an unexecuted declaration service");
            }
        }
        if grammar
            .first(node, "module_body")
            .is_some_and(|body| nodes(body).next().is_some())
        {
            return Err("create-target: nonempty body requires declaration traversal history");
        }
    }
    if creates.len() != 1 {
        return Err("create-target: multiple or absent creations require execution ordering");
    }
    let file_scope = session
        .core
        .file_scopes()
        .next()
        .ok_or("create-target: missing file scope")?
        .1;
    for (_, symbol) in session.core.symbols() {
        if matches!(symbol.origin, Origin::Builtin) {
            continue;
        }
        match &symbol.entity {
            Entity::Declaration(_)
                if matches!(symbol.kind(), Kind::Module | Kind::Instance)
                    && symbol.scope == file_scope => {}
            Entity::Formal(formal)
                if formal.role == FormalRole::Tagged(ParameterKind::Type)
                    && formal.constraint.is_none() =>
            {
                if let Some(default) = formal.default {
                    let tokens: Vec<_> = descendant_tokens(default).collect();
                    if tokens.len() != 1 || !builtin(session, &tokens[0].text) {
                        return Err(
                            "create-target: non-builtin default needs binding-use observation",
                        );
                    }
                }
            }
            _ => {
                return Err("create-target: lexical ownership or formal effects are not inert");
            }
        }
    }
    let id = query["entry_create"]
        .as_str()
        .and_then(|uid| by_uid.get(uid))
        .ok_or("create-target: authored creation is absent")?;
    let caller = session.core.symbol(*id);
    if caller.kind() != Kind::Instance
        || caller.origin.node().map(|node| node as *const Value) != Some(creates[0] as *const Value)
    {
        return Err("create-target: entry does not identify the unique authored creation");
    }
    let node = grammar
        .first(creates[0], "type_ref")
        .ok_or("create-target: missing authored target")?;
    if !atomic_application(session, node, &names) {
        return Err("create-target: target needs non-atomic bindings or member access");
    }
    let Value::Tree(tree) = node else {
        return Err("create-target: target is not a syntax node");
    };
    let span = tree
        .span
        .ok_or("create-target: target has no source span")?;
    let file = &aliases[&documents[0].0];
    Ok(Entry {
        scope: caller.scope,
        node,
        context: json!({
            "schema": "garns-historical-create-target-v1",
            "operation": "create-target",
            "target": {"file": file, "node": [grammar.rule(node), span.start.offset, span.end.offset], "scope": ["file", file], "purpose": "instantiate"},
            "context": {"env": [], "frames": [[uids[id], [], false, [], [], null]], "speculating": false, "opener": null, "openers": []},
            "frame_effect": "inert-top-level-instance-proved-by-admitted-source-shape",
            "executed": "authored-target-resolution-only",
            "unexecuted": ["component-creation", "body-traversal"],
            "history": "cold-registration-then-unique-create-target"
        }),
    })
}
