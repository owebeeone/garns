//! Bounded authored creation-target operation. This is not component creation.
//!
//! The admitted source language has one file, one top-level create, flat module
//! headers, builtin type arguments/defaults, unguarded type capture patterns,
//! and bodies containing only inert type aliases. Its sole caller
//! frame has no instance, bindings, lexical owner, access boundary or substitution
//! token. Reference lookup can only use a frame whose symbol owns the found
//! declaration; this instance owns none. Thus the source-derived frame has no
//! omitted semantic effect while existing resolution executes the target stage.
use super::*;
use crate::cst::descendant_tokens;
use crate::declarations::kinds::{Kind, ParameterKind};
use crate::declarations::model::FormalRole;
use crate::declarations::references::{Step, spine};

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
        // lexical bindings. Admitted specializations are file-owned, so only
        // their own formals can occur here. Read their actual values from the
        // selected environment; never infer captures from a reference result.
        let symbol = session.core.symbol(selected);
        if session
            .core
            .file_scopes()
            .all(|(_, scope)| scope != symbol.scope)
        {
            return None;
        }
        let own: Vec<_> = symbol.formals.iter().map(|formal| &uids[formal]).collect();
        let bindings = projected[3].as_array_mut()?;
        bindings.retain(|binding| {
            binding[0]
                .as_str()
                .is_some_and(|uid| own.iter().any(|formal| formal.as_str() == uid))
        });
        if bindings.len() != own.len() {
            return None;
        }
    }
    Some(projected)
}

pub(super) fn execute<'a>(
    session: &mut Session<'a>,
    node: &'a Value,
    scope: ScopeId,
) -> super::super::resolve::Answer<TermId> {
    let environment = session.store.empty_environment();
    let site = session.source_site(node, scope);
    let term = session.run_source(
        crate::templates::retained_selection::source_task::Source::RegisteredEntry(site),
        environment,
    )?;
    // Instantiation supplies omitted actuals. This invokes the existing binder
    // and selector on the authored target, without inventing a bracket AST or
    // obtaining default values from the captured reference result.
    if matches!(session.store.term(term), Term::Family { .. }) {
        {
            let site = session.source_site(node, scope);
            session.run_source(
                crate::templates::retained_selection::source_task::Source::Apply(term, site),
                environment,
            )
        }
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

fn type_expression<'a>(
    session: &Session<'a>,
    node: &'a Value,
    captures: &[&str],
    depth: usize,
) -> bool {
    if depth > 64 {
        return false;
    }
    let Ok(Some(view)) = spine(session.core.grammar(), node) else {
        return false;
    };
    let Some(name) = view.name else {
        return false;
    };
    if view.steps.is_empty() {
        return captures.contains(&name) || builtin(session, name);
    }
    // The existing resolver handles these type constructors. No member, call,
    // runtime index, user family or omitted constructor actual is certified.
    if !matches!(name, "list" | "optional") || view.steps.len() != 1 {
        return false;
    }
    let Step::Bracket { arguments, .. } = &view.steps[0] else {
        return false;
    };
    arguments.len() == 1 && type_expression(session, arguments[0], captures, depth + 1)
}

fn family_application<'a>(
    session: &Session<'a>,
    node: &'a Value,
    names: &[&str],
    captures: &[&str],
) -> bool {
    let Ok(Some(view)) = spine(session.core.grammar(), node) else {
        return false;
    };
    if !view.name.is_some_and(|name| names.contains(&name)) {
        return false;
    }
    if view.steps.is_empty() {
        return true;
    }
    if view.steps.len() != 1 {
        return false;
    }
    let Step::Bracket { arguments, .. } = &view.steps[0] else {
        return false;
    };
    arguments
        .iter()
        .all(|argument| type_expression(session, argument, captures, 0))
}

fn inert_body<'a>(session: &Session<'a>, body: &'a Value, captures: &[&str]) -> bool {
    let grammar = session.core.grammar();
    nodes(body).all(|declaration| {
        let alias = if grammar.is(declaration, "declaration") {
            if !nodes(declaration)
                .all(|node| matches!(grammar.rule(node), "visibility" | "alias_decl"))
            {
                return false;
            }
            grammar.first(declaration, "alias_decl")
        } else if grammar.is(declaration, "alias_decl") {
            Some(declaration)
        } else {
            None
        };
        let Some(alias) = alias else {
            return false;
        };
        // No guards, generic alias headers, clauses or nested declarations.
        // Resolving the allowed RHS reads only a builtin or this body's formal;
        // it cannot select a module, create a component or affect target lookup.
        let Some(rhs) = after_token(alias, "=") else {
            return false;
        };
        let Some(name) = grammar
            .first(alias, "name")
            .and_then(|name| descendant_tokens(name).next())
        else {
            return false;
        };
        if captures.contains(&name.text.as_str()) {
            return false;
        }
        nodes(alias).all(|node| grammar.is(node, "name") || std::ptr::eq(node, rhs))
            && type_expression(session, rhs, captures, 0)
    })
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
    // Spelling proves builtin identity only if no authored declaration can
    // shadow that binding. Check every scope, including unused body aliases
    // and candidate formals, before certifying any source expression as inert.
    let builtins: Vec<_> = session
        .core
        .symbols()
        .filter_map(|(_, symbol)| {
            matches!(symbol.entity, Entity::Builtin(_)).then_some(symbol.name.as_str())
        })
        .collect();
    if session.core.symbols().any(|(_, symbol)| {
        !matches!(symbol.origin, Origin::Builtin) && builtins.contains(&symbol.name.as_str())
    }) {
        return Err("create-target: authored binding shadows a builtin");
    }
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
        let owner = session
            .core
            .symbols()
            .find(|(_, symbol)| {
                symbol
                    .origin
                    .node()
                    .is_some_and(|origin| std::ptr::eq(origin, node))
            })
            .map(|(_, symbol)| symbol);
        let captures: Vec<_> = owner
            .into_iter()
            .flat_map(|symbol| &symbol.formals)
            .map(|formal| session.core.symbol(*formal).name.as_str())
            .collect();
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
                    || !nodes(node).all(|child| {
                        matches!(
                            grammar.rule(child),
                            "template_parameters" | "type_ref" | "module_body"
                        )
                    })
                    || !grammar.first(node, "type_ref").is_some_and(|target| {
                        family_application(session, target, &names, &captures)
                    })
                {
                    return Err(
                        "create-target: specialization needs unsupported or guarded context",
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
            .is_some_and(|body| !inert_body(session, body, &captures))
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
            Entity::Declaration(_) if symbol.kind() == Kind::Type && symbol.formals.is_empty() => {}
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
    if !family_application(session, node, &names, &[]) {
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
