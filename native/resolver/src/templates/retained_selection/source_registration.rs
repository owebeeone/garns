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
    let (at, scope, arguments, signature) = {
        let session = host.borrow();
        let (at, scope) = session.syntax_nodes[site as usize];
        (
            at,
            scope,
            written(&session, site),
            session.store.signature_of(signature).clone(),
        )
    };
    let fixed = signature.fixed_len();
    let missing_required = arguments.len() < fixed
        && (!defaults
            || signature.formals[arguments.len()..fixed].iter().any(|f| {
                !matches!(
                    f.slot,
                    Slot::Fixed {
                        default: Some(_),
                        ..
                    }
                )
            }));
    if missing_required || (!signature.has_pack() && arguments.len() > fixed) {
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
            let (node, node_scope) = if let Some(&node) = arguments.get(index) {
                (node, scope)
            } else {
                let s = host.borrow();
                let Entity::Formal(view) = &s.core.symbol(formal.symbol).entity else {
                    unreachable!()
                };
                (
                    view.default.expect("checked default"),
                    view.constraint_scope,
                )
            };
            let child = host.borrow_mut().source_site(node, node_scope);
            let value = term(
                context,
                key,
                host,
                Source::Reference(child, true),
                local,
                depth + 1,
            )
            .await?;
            let mut session = host.borrow_mut();
            let value = session.store.unalias(value);
            session.store.admit(&formal.slot, value).map_err(|e| {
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
