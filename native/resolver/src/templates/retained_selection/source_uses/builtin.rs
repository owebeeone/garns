//! Pack builtin arguments retain unknown lengths instead of treating them as empty.
use super::*;
use crate::templates::indexing::PackResult;

pub(super) async fn apply<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    builtin: PackBuiltin,
    receiver: UseId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (at, scope) = host.borrow().syntax_nodes[site as usize];
    let written = super::super::source_registration::written(&host.borrow(), site);
    let mut segments = Vec::new();
    let mut syntax = Vec::new();
    let mut shape = host.borrow().uses.closed();
    let mut deferred_failure = None;
    for node in written {
        let formed = async {
            if host.borrow().core.grammar().is(node, "pack_expansion") {
                let pattern = crate::cst::nodes(node).next().unwrap();
                let (plan, pending) = host.borrow_mut().expansion_bindings_partial_use(
                    vec![pattern],
                    key.environment,
                    uc,
                    node,
                    scope,
                )?;
                if pending {
                    let site = host.borrow_mut().source_site(node, scope);
                    return Ok((None, Some(site), plan.shape));
                }
                let segment =
                    application::expand(context, key, host, pattern, node, scope, uc, depth + 1)
                        .await?;
                Ok((Some(segment), None, plan.shape))
            } else {
                let child = host.borrow_mut().source_site(node, scope);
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
                let mut s = host.borrow_mut();
                let term = s.uses.get(id).term;
                let terms = s.store.pack([term]);
                let uses = s.uses.pack([id]);
                let closed = s.uses.closed();
                Ok((
                    Some(super::super::super::expansion_uses::ExpansionUse {
                        terms,
                        uses,
                        shape: closed,
                    }),
                    None,
                    closed,
                ))
            }
        }
        .await;
        match formed {
            Ok((segment, source, evidence)) => {
                shape = host.borrow_mut().uses.join(shape, evidence);
                segments.push(segment);
                syntax.push(source);
            }
            Err(error) => {
                if !super::scalar::soft(&mut host.borrow_mut(), &error, uc, site)? {
                    return Err(error);
                }
                if deferred_failure.is_none() {
                    deferred_failure = Some(error);
                }
            }
        }
    }
    if let Some(error) = deferred_failure {
        return Err(error);
    }
    let packs: Vec<_> = segments
        .iter()
        .map(|segment| segment.as_ref().map(|s| s.terms))
        .collect();
    let result = host.borrow().pack_builtin_result(builtin, &packs);
    if matches!(result, Ok(PackResult::Pending)) {
        let mut s = host.borrow_mut();
        if builtin == PackBuiltin::Element {
            if let Some(Some(first)) = segments.first() {
                if let Some(index) = s.use_element(first.uses, 0) {
                    let evidence = s.uses.get(index).evidence;
                    shape = s.uses.join(shape, evidence);
                }
            }
        }
        let mut pending = Vec::new();
        for (segment, syntax) in segments.iter().zip(syntax) {
            if let Some(segment) = segment {
                pending.push(Segment::Known(segment.terms));
                shape = s.uses.join(shape, segment.shape);
            } else {
                let term = s.store.intern(Term::PendingExpansion {
                    syntax: syntax.unwrap(),
                    environment: key.environment,
                });
                pending.push(Segment::Pending(term));
            }
        }
        let family = s.uses.get(receiver).term;
        let term = s.store.intern(Term::PendingApplication {
            family,
            segments: pending,
        });
        let use_site = s.use_site(at, scope);
        let closed = s.uses.closed();
        return Ok(s.uses.derived(ArgumentUse {
            term,
            site: use_site,
            environment: uc.environment,
            evidence: shape,
            kind_evidence: closed,
            type_evidence: closed,
            validity_evidence: shape,
            shape_evidence: shape,
            member_evidence: shape,
            pack: None,
            family: None,
            target: None,
        }));
    }
    // A known prefix may establish an element or an invalid index before an
    // unknown suffix. Consume that prefix through the shared selection policy.
    let known = segments
        .into_iter()
        .take_while(Option::is_some)
        .map(Option::unwrap)
        .collect::<Vec<_>>();
    host.borrow_mut()
        .pack_builtin_formed_use(builtin, &known, at, scope, depth)
}
