//! Explicit pack indices evaluate only the selected expansion element. The
//! lexical pack planner and checked usize bounds are shared with expansion.
use super::source_task::{Source, term};
use super::*;
use crate::declarations::references::{Spine, Step};

pub(super) async fn indexed<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    view: &Spine<'a>,
    whole: &'a Value,
    scope: ScopeId,
    pattern: bool,
    depth: usize,
) -> Answer<TermId> {
    let mut start = 0;
    let mut base = None;
    for (position, step) in view.steps.iter().enumerate() {
        let Step::PackIndex { at, index } = step else {
            continue;
        };
        let mut roots = Vec::new();
        if base.is_none() {
            roots.push(view.root);
        }
        for step in &view.steps[start..position] {
            if let Step::Bracket { arguments, .. } = step {
                roots.extend(arguments.iter().copied());
            }
        }
        let bindings = host
            .borrow_mut()
            .expansion_bindings(roots, key.environment, at, scope)?;
        let site = host.borrow_mut().source_site(index, scope);
        let index_term = term(
            context,
            key,
            host,
            Source::Reference(site, false),
            key.environment,
            depth + 1,
        )
        .await?;
        let index = host.borrow().pack_index_value(index_term);
        if index == PackIndex::Invalid {
            return host.borrow().fail(
                "E_PACK_INDEX",
                "pack index must be a nonnegative compile-time Integer",
                at,
                scope,
            );
        }
        let (Some(bindings), PackIndex::Known(index)) = (bindings, index) else {
            let mut session = host.borrow_mut();
            let syntax = session.source_site(whole, scope);
            return Ok(session.store.intern(Term::PendingPackIndex {
                syntax,
                environment: key.environment,
            }));
        };
        let local = {
            let mut session = host.borrow_mut();
            if index >= session.store.len(bindings[0].1) {
                return session.fail("E_PACK_INDEX", "pack index is out of range", at, scope);
            }
            let bindings = bindings
                .iter()
                .map(|&(symbol, pack)| (symbol, session.store.element(pack, index).unwrap()))
                .collect();
            session.store.counters.expansion_elements += 1;
            session.store.extend_environment(key.environment, bindings)
        };
        base = Some(
            super::source_task::segment(
                context,
                Key {
                    environment: local,
                    ..key
                },
                host,
                view,
                &view.steps[start..position],
                base,
                whole,
                scope,
                pattern,
                depth + 1,
            )
            .await?,
        );
        start = position + 1;
    }
    super::source_task::segment(
        context,
        key,
        host,
        view,
        &view.steps[start..],
        base,
        whole,
        scope,
        pattern,
        depth + 1,
    )
    .await
}
