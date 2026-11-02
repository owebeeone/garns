//! Registration separates declaration bookkeeping from graph-evaluated family
//! and pattern dependencies. It shares collection, duplicate checks and ranking
//! identities with the scheduler's existing selection machinery.
use super::source_task::{Source, term};
use super::*;
use crate::cst::nodes;
use crate::declarations::model::Entity;
use crate::declarations::references::{Step, spine};

pub(super) async fn register<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    depth: usize,
    at: &'a Value,
    scope: ScopeId,
) -> Answer<TermId> {
    if !host.borrow().registered {
        let (list, environment, site) = {
            let mut s = host.borrow_mut();
            (
                s.core.intrinsic("list").unwrap(),
                s.store.empty_environment(),
                s.source_site(at, scope),
            )
        };
        term(
            context,
            key,
            host,
            Source::Symbol(list, site),
            environment,
            depth,
        )
        .await?;
        let mut pending =
            std::collections::VecDeque::from(host.borrow().core.specialization_sources());
        while let Some((node, local, file)) = pending.pop_front() {
            let result = async {
                let (header, view) = {
                    let session = host.borrow();
                    let header =
                        session
                            .core
                            .grammar()
                            .first(node, "type_ref")
                            .ok_or_else(|| {
                                session.diagnostic(
                                    Failure::new("E_INTERNAL", "specialization without a header"),
                                    node,
                                    local,
                                )
                            })?;
                    let view = spine(session.core.grammar(), header).map_err(|e| {
                        session.diagnostic(Failure::new("E_INTERNAL", e.message), e.at, local)
                    })?;
                    (header, view)
                };
                let Some(mut view) = view else {
                    return host.borrow().fail(
                        "E_SPECIALIZATION_FAMILY",
                        "specialization header requires an applied family",
                        header,
                        local,
                    );
                };
                let Some(Step::Bracket { at: bracket, .. }) = view.steps.pop() else {
                    return host.borrow().fail(
                        "E_SPECIALIZATION_FAMILY",
                        "specialization header requires an applied family",
                        header,
                        local,
                    );
                };
                let (site, empty) = {
                    let mut session = host.borrow_mut();
                    (
                        session.source_site(view.root, local),
                        session.store.empty_environment(),
                    )
                };
                let mut family = term(
                    context,
                    key,
                    host,
                    Source::Reference(site, false),
                    empty,
                    depth + 1,
                )
                .await?;
                for step in view.steps {
                    let Step::Member { at, name } = step else {
                        return host.borrow().fail(
                            "E_SPECIALIZATION_FAMILY",
                            "specialization owner must be an unapplied family",
                            header,
                            local,
                        );
                    };
                    let (name, site) = {
                        let mut session = host.borrow_mut();
                        (
                            session.retained_member_names.intern(name.to_owned()).0,
                            session.source_site(at, local),
                        )
                    };
                    family = term(
                        context,
                        key,
                        host,
                        Source::Member(family, name, site),
                        empty,
                        depth + 1,
                    )
                    .await?;
                }
                let (symbol, signature) = {
                    let session = host.borrow();
                    let family = session.store.unalias(family);
                    let Term::Family {
                        symbol, signature, ..
                    } = *session.store.term(family)
                    else {
                        return session.fail(
                            "E_SPECIALIZATION_FAMILY",
                            "specialization needs a matching template family definition",
                            header,
                            local,
                        );
                    };
                    (symbol, signature)
                };
                let (candidate, nested) = host
                    .borrow_mut()
                    .prepare_specialization(node, local, file, symbol)?;
                let site = {
                    let mut session = host.borrow_mut();
                    let members = session.core.symbol(candidate).members().unwrap();
                    session.source_site(bracket, members)
                };
                let pattern = term(
                    context,
                    key,
                    host,
                    Source::PatternArguments(signature, site, false),
                    empty,
                    depth + 1,
                )
                .await?;
                let mut session = host.borrow_mut();
                let Term::Pack(pattern) = *session.store.term(pattern) else {
                    unreachable!()
                };
                session.finish_specialization(node, symbol, candidate, pattern)?;
                Ok(nested)
            }
            .await;
            match result {
                Ok(nested) => pending.extend(nested),
                Err(error) => {
                    let mut session = host.borrow_mut();
                    if session.registration_failure.is_none() {
                        session.registration_failure = Some(error.clone());
                    }
                    session.registration_diagnostics.push(error);
                }
            }
        }
        host.borrow_mut().registered = true;
    }
    let mut session = host.borrow_mut();
    if let Some(error) = &session.registration_failure {
        return Err(error.clone());
    }
    session.budget(depth, at, scope)?;
    let empty = session.store.pack([]);
    Ok(session.store.intern(Term::Pack(empty)))
}

pub(super) fn written<'a>(session: &Session<'a>, site: u32) -> Vec<&'a Value> {
    let (at, _) = session.syntax_nodes[site as usize];
    session
        .core
        .grammar()
        .first(at, "bracket_arguments")
        .map(|args| nodes(args).collect())
        .unwrap_or_default()
}

pub(super) async fn arguments<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    signature: SignatureId,
    site: u32,
    depth: usize,
    defaults: bool,
) -> Answer<TermId> {
    let inputs = Inputs::Written(written(&host.borrow(), site));
    complete(context, key, host, signature, site, depth, defaults, inputs).await
}

enum Inputs<'a> {
    Written(Vec<&'a Value>),
    Formed { fixed: PackId, tail: Option<TermId> },
}

/// Reuse the pattern argument completer when an admitted formal family forwards
/// its completed slots to a differently shaped supplied signature.
pub(super) async fn rebind<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    formal: SignatureId,
    supplied: SignatureId,
    arguments: PackId,
    site: u32,
    depth: usize,
) -> Answer<PackId> {
    let inputs = {
        let mut s = host.borrow_mut();
        let formals = s.store.signature_of(formal).formals.clone();
        let mut fixed = s.store.pack([]);
        let mut tail = None;
        for (index, formal) in formals.iter().enumerate() {
            let value = s
                .store
                .element(arguments, index)
                .expect("completed pattern slot");
            let part = if formal.slot == Slot::Pack {
                match *s.store.term(value) {
                    Term::Sequence { fixed, tail: rest } => {
                        tail = rest;
                        fixed
                    }
                    Term::Pack(pack) => pack,
                    _ => unreachable!("pattern pack slot"),
                }
            } else {
                s.store.pack([value])
            };
            fixed = s.store.concat(fixed, part);
        }
        Inputs::Formed { fixed, tail }
    };
    let value = complete(context, key, host, supplied, site, depth, true, inputs).await?;
    let s = host.borrow();
    let Term::Pack(arguments) = *s.store.term(value) else {
        unreachable!()
    };
    Ok(arguments)
}

async fn complete<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    signature: SignatureId,
    site: u32,
    depth: usize,
    defaults: bool,
    inputs: Inputs<'a>,
) -> Answer<TermId> {
    let (at, scope, signature, length, tail) = {
        let s = host.borrow();
        let (at, scope) = s.syntax_nodes[site as usize];
        let (length, tail) = match &inputs {
            Inputs::Written(arguments) => (arguments.len(), None),
            Inputs::Formed { fixed, tail } => (s.store.len(*fixed), *tail),
        };
        (
            at,
            scope,
            s.store.signature_of(signature).clone(),
            length,
            tail,
        )
    };
    let fixed = signature.fixed_len();
    let missing_required = length < fixed
        && (!defaults
            || signature.formals[length..fixed].iter().any(|f| {
                !matches!(
                    f.slot,
                    Slot::Fixed {
                        default: Some(_),
                        ..
                    }
                )
            }));
    if missing_required || (!signature.has_pack() && (length > fixed || tail.is_some())) {
        return host.borrow().fail(
            "E_SPECIALIZATION_ARITY",
            "specialization pattern must name every family parameter",
            at,
            scope,
        );
    }
    let mut result = Vec::with_capacity(signature.formals.len());
    let mut local = key.environment;
    for (index, formal) in signature.formals.iter().enumerate() {
        if formal.slot == Slot::Pack {
            if let Inputs::Formed { fixed, tail } = &inputs {
                let mut s = host.borrow_mut();
                let length = s.store.len(*fixed);
                let fixed = s.store.slice(*fixed, index.min(length), length);
                result.push(s.store.intern(Term::Sequence { fixed, tail: *tail }));
                continue;
            }
            let Inputs::Written(arguments) = &inputs else {
                unreachable!()
            };
            let mut prefix = Vec::new();
            let mut tail = None;
            for (offset, &node) in arguments
                .get(index..)
                .unwrap_or_default()
                .iter()
                .enumerate()
            {
                let expansion = host.borrow().core.grammar().is(node, "pack_expansion");
                let child = if expansion {
                    if tail.is_some() || offset + index + 1 != arguments.len() {
                        return host.borrow().fail(
                            "E_PACK_PATTERN",
                            "a sequence pattern has at most one trailing pack",
                            node,
                            scope,
                        );
                    }
                    nodes(node).next().expect("expansion child")
                } else {
                    node
                };
                let child = host.borrow_mut().source_site(child, scope);
                let value = term(
                    context,
                    key,
                    host,
                    Source::Reference(child, true),
                    key.environment,
                    depth + 1,
                )
                .await?;
                if expansion {
                    if !matches!(host.borrow().store.term(value), Term::DependentPack(_)) {
                        return host.borrow().fail(
                            "E_PACK_PATTERN",
                            "a sequence tail must be a bare pack formal",
                            node,
                            scope,
                        );
                    }
                    tail = Some(value);
                } else {
                    prefix.push(value);
                }
            }
            let mut session = host.borrow_mut();
            let fixed = session.store.pack(prefix);
            result.push(session.store.intern(Term::Sequence { fixed, tail }));
        } else {
            let slot = super::source_signature::slot(
                context,
                Key {
                    environment: local,
                    ..key
                },
                host,
                formal.symbol,
                site,
                depth + 1,
            )
            .await?;
            let provided = match &inputs {
                Inputs::Written(arguments) => arguments.get(index).map(|&node| (Some(node), None)),
                Inputs::Formed { fixed, .. } => host
                    .borrow()
                    .store
                    .element(*fixed, index)
                    .map(|term| (None, Some(term))),
            };
            let (node, node_scope, formed) = if let Some((node, formed)) = provided {
                (node.unwrap_or(at), scope, formed)
            } else {
                let s = host.borrow();
                let Entity::Formal(view) = &s.core.symbol(formal.symbol).entity else {
                    unreachable!()
                };
                (
                    view.default.expect("checked default"),
                    view.constraint_scope,
                    None,
                )
            };
            let value = if let Some(value) = formed {
                value
            } else {
                let reference = {
                    let s = host.borrow();
                    spine(s.core.grammar(), node)
                        .map_err(|e| {
                            s.diagnostic(Failure::new("E_INTERNAL", e.message), e.at, node_scope)
                        })?
                        .is_some_and(|view| view.name.is_some() || !view.steps.is_empty())
                };
                if reference {
                    let child = host.borrow_mut().source_site(node, node_scope);
                    term(
                        context,
                        key,
                        host,
                        Source::Reference(child, true),
                        local,
                        depth + 1,
                    )
                    .await?
                } else {
                    let expected = host.borrow_mut().retained_value_slot(&slot).flatten();
                    super::source_scalar::evaluate_expected(
                        context,
                        Key {
                            environment: local,
                            ..key
                        },
                        host,
                        node,
                        node_scope,
                        expected,
                        depth + 1,
                    )
                    .await
                    .or_else(|error| {
                        let mut session = host.borrow_mut();
                        if super::super::rules::untyped_empty_list(error.code, &error.message)
                            && matches!(slot, Slot::Fixed { constraint: Some(ty), .. }
                                if session.store.contains_dependent(ty))
                        {
                            Ok(session.defer_constant(node, node_scope, local))
                        } else {
                            Err(error)
                        }
                    })?
                }
            };
            let mut session = host.borrow_mut();
            let value = session.store.unalias(value);
            session.store.admit(&slot, value).map_err(|e| {
                session.diagnostic(
                    super::super::rules::specialization_pattern_failure(e),
                    node,
                    node_scope,
                )
            })?;
            local = session
                .store
                .extend_environment(local, vec![(formal.symbol, value)]);
            result.push(value);
        }
    }
    let mut session = host.borrow_mut();
    let pack = session.store.pack(result);
    Ok(session.store.intern(Term::Pack(pack)))
}
