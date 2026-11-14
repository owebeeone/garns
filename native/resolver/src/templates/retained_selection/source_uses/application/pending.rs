//! A symbolic suffix does not postpone admission of a known fixed prefix.
//! The same resumable source binder validates that prefix; only the remaining
//! positions stay symbolic. No required default beyond the prefix is demanded.
use super::*;
use crate::intern::Map;
use crate::templates::reference_uses::FailureCause;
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
    expanded: &mut Map<usize, ExpansionUse>,
    actual_origins: bool,
    term_only: bool,
) -> std::result::Result<(Binding, UseContext, UsePackId), UseFailure> {
    let (at, scope) = host.borrow().syntax_nodes[site as usize];
    let first = written
        .iter()
        .position(|node| pending.contains_key(&(*node as *const Value as usize)))
        .unwrap();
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
    let prefix = host.borrow().source_binding_prefix_arguments(&state);
    super::finish(context, key, host, uc, depth, state).await?;
    let mut segments = Vec::new();
    let mut uses = host.borrow_mut().uses.pack([]);
    let mut position = 0;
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
            let value = if let Some(value) = expanded.get(&ptr).copied() {
                value
            } else {
                let pattern = crate::cst::nodes(node).next().unwrap();
                let value =
                    super::expand(context, key, host, pattern, node, scope, uc, depth + 1).await?;
                expanded.insert(ptr, value);
                value
            };
            let mut s = host.borrow_mut();
            let count = s.store.len(value.terms);
            let known = prefix.len().saturating_sub(position).min(count);
            let changed = (0..known).any(|offset| {
                s.store.element(value.terms, offset)
                    != Some(s.uses.get(prefix[position + offset]).term)
            });
            let (terms, arguments) = if changed {
                let arguments = s
                    .uses
                    .pack(prefix[position..position + known].iter().copied());
                let terms: Vec<_> = prefix[position..position + known]
                    .iter()
                    .map(|&id| s.uses.get(id).term)
                    .collect();
                let terms = s.store.pack(terms);
                let tail = s.store.slice(value.terms, known, count);
                let terms = s.store.concat(terms, tail);
                let tail = s.uses.slice(value.uses, known, count);
                let arguments = s.uses.concat(arguments, tail);
                (terms, arguments)
            } else {
                (value.terms, value.uses)
            };
            position += count;
            segments.push(Segment::Known(terms));
            uses = s.uses.concat(uses, arguments);
        } else {
            let id = if let Some(&id) = prefix.get(position) {
                id
            } else if let Some(&(_, id)) = preformed.get(&ptr) {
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
            position += 1;
        }
    }
    let mut s = host.borrow_mut();
    let binding = s
        .store
        .bind(signature, ArgumentList::Pending(segments))
        .map_err(|error| UseFailure {
            diagnostic: s.diagnostic(error, at, scope),
            cause: FailureCause::Ordinary(s.uses.closed()),
        })?;
    Ok((binding, outer_context, uses))
}
