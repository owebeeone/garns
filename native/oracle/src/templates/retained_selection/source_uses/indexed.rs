//! Select an expansion element before evaluating its authored prefix.
use super::*;
use crate::declarations::references::Spine;
use crate::templates::reference_uses::FailureCause;
pub(super) async fn evaluate<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    view: &Spine<'a>,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (_, scope) = host.borrow().syntax_nodes[site as usize];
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
        let (plan, pending) = host.borrow_mut().expansion_bindings_partial_use(
            roots,
            key.environment,
            uc,
            at,
            scope,
        )?;
        let child = host.borrow_mut().source_site(index, scope);
        let id = request(
            context,
            key,
            host,
            UseOp::Form(child, None),
            key.environment,
            uc,
            depth + 1,
        )
        .await?;
        let (env, use_env, selection) = {
            let mut s = host.borrow_mut();
            let a = s.uses.get(id);
            if s.pack_index_value(a.term) != PackIndex::Invalid
                && (pending || s.pack_index_value(a.term) == PackIndex::Pending)
            {
                let selection = s.uses.join(plan.shape, a.evidence);
                let term = s.store.intern(Term::PendingPackIndex {
                    syntax: site,
                    environment: key.environment,
                });
                let (whole, _) = s.syntax_nodes[site as usize];
                let use_site = s.use_site(whole, scope);
                return Ok(s.uses.argument(term, use_site, selection));
            }
            let selected = match s.pack_index_value(a.term) {
                PackIndex::Known(i) => i,
                PackIndex::Invalid => {
                    let evidence = if matches!(
                        s.constant_value(a.term),
                        Some(garns_values::Constant::Integer(_))
                    ) {
                        a.evidence
                    } else {
                        s.uses.join(a.kind_evidence, a.type_evidence)
                    };
                    let mut e = failure(
                        &s,
                        child,
                        "E_PACK_INDEX",
                        "pack index must be a nonnegative compile-time Integer",
                    );
                    e.cause = FailureCause::Ordinary(evidence);
                    return Err(e);
                }
                PackIndex::Pending => {
                    return Err(failure(
                        &s,
                        child,
                        "E_CONSTANT_UNSUPPORTED",
                        "pending pack index needs symbolic selection",
                    ));
                }
            };
            let selection = s.uses.join(plan.shape, a.evidence);
            if selected >= s.store.len(plan.terms[0].1) {
                let mut e = failure(&s, child, "E_PACK_INDEX", "pack index is out of range");
                e.cause = FailureCause::Ordinary(selection);
                return Err(e);
            }
            let bindings = plan
                .terms
                .iter()
                .map(|&(symbol, pack)| (symbol, s.store.element(pack, selected).unwrap()))
                .collect();
            let env = s.store.extend_environment(key.environment, bindings);
            let bindings = plan
                .uses
                .iter()
                .map(|&(symbol, pack)| (symbol, s.use_element(pack, selected).unwrap()))
                .collect();
            let use_env = s.uses.extend_environment(uc.environment, bindings);
            s.store.counters.expansion_elements += 1;
            (env, use_env, selection)
        };
        let id = segment(
            context,
            Key {
                environment: env,
                ..key
            },
            host,
            view,
            &view.steps[start..position],
            base,
            site,
            UseContext {
                environment: use_env,
                ..uc
            },
            depth + 1,
        )
        .await?;
        base = Some(host.borrow_mut().uses.decorate_argument(id, selection));
        start = position + 1;
    }
    segment(
        context,
        key,
        host,
        view,
        &view.steps[start..],
        base,
        site,
        uc,
        depth + 1,
    )
    .await
}
