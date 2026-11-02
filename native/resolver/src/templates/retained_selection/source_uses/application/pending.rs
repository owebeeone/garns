//! A symbolic suffix does not postpone admission of a known fixed prefix.
//! The same resumable source binder validates that prefix; only the remaining
//! positions stay symbolic. No required default beyond the prefix is demanded.
use super::*;
use crate::intern::Map;
use crate::templates::uses::EvidenceId;

pub(super) async fn bind<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    signature: SignatureId,
    outer: EnvironmentId,
    outer_context: UseContext,
    uc: UseContext,
    site: u32,
    depth: usize,
    written: &[&'a Value],
    pending: &Map<usize, EvidenceId>,
    actual_origins: bool,
    term_only: bool,
) -> std::result::Result<(Binding, UseContext, UsePackId), UseFailure> {
    let (at, scope) = host.borrow().syntax_nodes[site as usize];
    let first = written
        .iter()
        .position(|node| pending.contains_key(&(*node as *const Value as usize)))
        .unwrap();
    let mut expanded = map();
    let mut length = 0;
    for &node in &written[..first] {
        if host.borrow().core.grammar().is(node, "pack_expansion") {
            let pattern = crate::cst::nodes(node).next().unwrap();
            let value =
                super::expand(context, key, host, pattern, node, scope, uc, depth + 1).await?;
            length += host.borrow().store.len(value.terms);
            expanded.insert(node as *const Value as usize, value);
        } else {
            length += 1;
        }
    }
    let stop = length.min(host.borrow().store.signature_of(signature).fixed_len());
    let state = host.borrow_mut().source_binding_graph(
        signature,
        &written[..first],
        &expanded,
        key.environment,
        outer,
        uc,
        outer_context,
        at,
        scope,
        depth,
        actual_origins,
    );
    let state = super::drive(
        context,
        key,
        host,
        site,
        uc,
        depth,
        state,
        Some(stop),
        term_only,
    )
    .await?;
    let preformed = host.borrow().source_binding_preformed(&state);
    if let Err(error) = super::finish(context, key, host, uc, depth, state).await {
        if !super::super::scalar::soft(&mut host.borrow_mut(), &error, uc, site)? {
            return Err(error);
        }
        // As with ordinary binding, a substituted prefix failure cannot hide a
        // later independent expression error. Positions after an unknown pack
        // are not admitted against guessed slots.
        for &node in &written[first..] {
            if pending.contains_key(&(node as *const Value as usize)) {
                continue;
            }
            let result = if host.borrow().core.grammar().is(node, "pack_expansion") {
                let pattern = crate::cst::nodes(node).next().unwrap();
                super::expand(context, key, host, pattern, node, scope, uc, depth + 1)
                    .await
                    .map(|_| ())
            } else {
                let child = host.borrow_mut().source_site(node, scope);
                request(
                    context,
                    key,
                    host,
                    UseOp::Form(child, None),
                    key.environment,
                    uc,
                    depth + 1,
                )
                .await
                .map(|_| ())
            };
            if let Err(later) = result {
                if !super::super::scalar::soft(&mut host.borrow_mut(), &later, uc, site)? {
                    return Err(later);
                }
            }
        }
        return Err(error);
    }
    let mut segments = Vec::new();
    let mut uses = host.borrow_mut().uses.pack([]);
    for &node in written {
        let ptr = node as *const Value as usize;
        if let Some(&shape) = pending.get(&ptr) {
            let mut s = host.borrow_mut();
            let syntax = s.source_site(node, scope);
            let term = s.store.intern(Term::PendingExpansion {
                syntax,
                environment: key.environment,
            });
            segments.push(Segment::Pending(term));
            let use_site = s.use_site(node, scope);
            let id = s.uses.argument(term, use_site, shape);
            let one = s.uses.pack([id]);
            uses = s.uses.concat(uses, one);
        } else if host.borrow().core.grammar().is(node, "pack_expansion") {
            let value = if let Some(value) = expanded.remove(&ptr) {
                value
            } else {
                let pattern = crate::cst::nodes(node).next().unwrap();
                super::expand(context, key, host, pattern, node, scope, uc, depth + 1).await?
            };
            segments.push(Segment::Known(value.terms));
            uses = host.borrow_mut().uses.concat(uses, value.uses);
        } else {
            let id = if let Some(&(_, id)) = preformed.get(&ptr) {
                id
            } else {
                let child = host.borrow_mut().source_site(node, scope);
                request(
                    context,
                    key,
                    host,
                    UseOp::Form(child, None),
                    key.environment,
                    uc,
                    depth + 1,
                )
                .await?
            };
            let mut s = host.borrow_mut();
            let value = s.uses.get(id).term;
            let terms = s.store.pack([value]);
            segments.push(Segment::Known(terms));
            let one = s.uses.pack([id]);
            uses = s.uses.concat(uses, one);
        }
    }
    let mut s = host.borrow_mut();
    let binding = s
        .store
        .bind(signature, ArgumentList::Pending(segments))
        .map_err(|error| UseFailure {
            diagnostic: s.diagnostic(error, at, scope),
            evidence: s.uses.closed(),
        })?;
    Ok((binding, outer_context, uses))
}
