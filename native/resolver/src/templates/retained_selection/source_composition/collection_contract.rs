//! Keyed relation overrides use actual member/type producers, not report facts.
use super::*;
use crate::declarations::references::{Step, spine};

type CollectionView<'a> = (EnvironmentId, &'a Value, Vec<Vec<String>>, bool);

fn view<'a>(
    s: &Session<'a>,
    term: TermId,
    site: u32,
) -> std::result::Result<CollectionView<'a>, UseFailure> {
    let Term::Bound {
        symbol,
        environment,
        ..
    } = *s.store.term(term)
    else {
        unreachable!()
    };
    let view = s.core.symbol(symbol);
    let node = view.origin.node().expect("authored collection");
    let key = s
        .core
        .grammar()
        .first(node, "collection_key")
        .and_then(|key| s.core.grammar().first(key, "path_list"))
        .ok_or_else(|| error(s, site, "E_COLLECTION_KEY", "collection has no key"))?;
    let mut paths = Vec::new();
    for path in nodes(key) {
        let reference = spine(s.core.grammar(), path)
            .map_err(|_| {
                error(
                    s,
                    site,
                    "E_COLLECTION_KEY",
                    "collection key requires a static path",
                )
            })?
            .ok_or_else(|| {
                error(
                    s,
                    site,
                    "E_COLLECTION_KEY",
                    "collection key requires a static path",
                )
            })?;
        let mut parts = vec![
            reference
                .name
                .ok_or_else(|| {
                    error(
                        s,
                        site,
                        "E_COLLECTION_KEY",
                        "collection key requires a name",
                    )
                })?
                .to_owned(),
        ];
        for step in reference.steps {
            match step {
                Step::Member { name, .. } => parts.push(name.to_owned()),
                _ => {
                    return Err(error(
                        s,
                        site,
                        "E_COLLECTION_KEY",
                        "collection key requires a static member path",
                    ));
                }
            }
        }
        paths.push(parts);
    }
    let contextual = view
        .declaration()
        .is_some_and(|view| view.modifiers.contains(Modifier::Contextual));
    Ok((environment, node, paths, contextual))
}

async fn declared_value_type<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    id: UseId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let declared = {
        let mut s = host.borrow_mut();
        let term = s.uses.get(id).term;
        let (at, scope) = s.syntax_nodes[site as usize];
        let identity = s
            .application_context(term, at, scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(s.uses.get(id).type_evidence),
            })?;
        identity.and_then(|(symbol, environment)| {
            let view = s.core.symbol(symbol);
            view.declaration()
                .and_then(|decl| decl.declared_type)
                .map(|node| (node, view.members().unwrap_or(view.scope), environment))
        })
    };
    if let Some((node, scope, environment)) = declared {
        let site = host.borrow_mut().source_site(node, scope);
        request(
            context,
            key,
            host,
            UseOp::TypeReference(site),
            environment,
            uc,
            depth + 1,
        )
        .await
    } else {
        Ok(id)
    }
}

pub(super) async fn requirements<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    own: TermId,
    base: TermId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> std::result::Result<Vec<super::contracts::ContractPair>, UseFailure> {
    let (left, right) = {
        let s = host.borrow();
        (view(&s, own, site)?, view(&s, base, site)?)
    };
    if left.3 && !right.3 || left.2 != right.2 {
        return Err(error(
            &host.borrow(),
            site,
            "E_OVERRIDE_CONTRACT",
            "override changes collection key or contextual contract",
        ));
    }
    let mut obligations = Vec::new();
    for path in left.2 {
        let mut values = Vec::with_capacity(2);
        for (term, environment) in [(own, left.0), (base, right.0)] {
            let mut id = {
                let mut s = host.borrow_mut();
                let (at, scope) = s.syntax_nodes[site as usize];
                let origin = s.use_site(at, scope);
                let closed = s.uses.closed();
                s.fallback_argument(term, origin, closed)
            };
            for part in &path {
                id = declared_value_type(context, key, host, id, site, uc, depth + 1).await?;
                let name = host
                    .borrow_mut()
                    .retained_member_names
                    .intern(part.clone())
                    .0;
                id = request(
                    context,
                    key,
                    host,
                    UseOp::Member(id, name, site),
                    environment,
                    uc,
                    depth + 1,
                )
                .await?;
            }
            id = declared_value_type(context, key, host, id, site, uc, depth + 1).await?;
            values.push(host.borrow().uses.get(id));
        }
        let evidence = host
            .borrow_mut()
            .uses
            .join(values[0].type_evidence, values[1].type_evidence);
        for (actual, expected) in [
            (values[0].term, values[1].term),
            (values[1].term, values[0].term),
        ] {
            obligations.push(super::contracts::ContractPair {
                actual,
                expected,
                evidence,
            });
        }
    }
    Ok(obligations)
}
