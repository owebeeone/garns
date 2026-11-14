use super::*;

pub(in crate::templates::retained_selection) async fn validate<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    receiver: TermId,
    site: u32,
    depth: usize,
) -> Answer<TermId> {
    let (argument, uc, missing) = {
        let mut s = host.borrow_mut();
        let (at, scope) = s.syntax_nodes[site as usize];
        let origin = s.use_site(at, scope);
        let closed = s.uses.closed();
        let argument = s.fallback_argument(receiver, origin, closed);
        let uc = UseContext {
            token: s.substitution.fresh_token(),
            environment: s.uses.empty_environment(),
        };
        let missing = s.retained_member_names.intern(String::new()).0;
        (argument, uc, missing)
    };
    {
        let mut s = host.borrow_mut();
        if super::source_task::member_context(&mut s, receiver, site)?.is_none()
            && s.store.contains_dependent(receiver)
        {
            s.namespace_dependencies.insert(
                (receiver, key.effects),
                vec![NamespaceDependency {
                    target: receiver,
                    argument,
                    site,
                    kind: NamespaceDependencyKind::ReceiverShape,
                    alias: None,
                    visibility: Visibility::Public,
                }],
            );
            s.composition_edges
                .insert((receiver, key.effects), Vec::new());
        }
    }
    match lookup(context, key, host, argument, missing, site, uc, depth + 1).await {
        Ok(_) => {}
        Err(error) if error.diagnostic.code == "E_MEMBER" => {}
        Err(error) => return Err(error.diagnostic),
    }
    // Enumerate only actual local declarations; ambiguities without a local
    // declaration remain lazy and can be selected by an explicit name alias.
    let contexts = {
        let mut s = host.borrow_mut();
        let mut contexts = vec![receiver];
        let mut seen = crate::intern::map();
        let mut names = Vec::new();
        while let Some(receiver) = contexts.pop() {
            if seen.insert(receiver, ()).is_some() {
                continue;
            }
            if let Some(edges) = s.composition_edges.get(&(receiver, key.effects)) {
                contexts.extend(
                    edges
                        .iter()
                        .filter(|edge| !edge.shared)
                        .map(|edge| edge.target),
                );
            }
            let Some((symbol, environment, _)) =
                super::source_task::member_context(&mut s, receiver, site)?
            else {
                continue;
            };
            if let Some(members) = s.core.symbol(symbol).members() {
                let local: Vec<_> = s
                    .core
                    .names(members)
                    .iter()
                    .map(|(name, symbol)| (name.to_owned(), symbol))
                    .collect();
                for (name, symbol) in local {
                    if matches!(s.core.symbol(symbol).kind(), Kind::Shared | Kind::NameAlias)
                        || matches!(s.core.symbol(symbol).entity, Entity::Formal(_))
                    {
                        continue;
                    }
                    let name = s.retained_member_names.intern(name).0;
                    let view = s.core.symbol(symbol);
                    let local_site = view.origin.node().map(|node| (node, view.scope));
                    let local_site = local_site
                        .map(|(node, scope)| s.source_site(node, scope))
                        .unwrap_or(site);
                    names.push((receiver, environment, name, local_site));
                }
            }
        }
        names
    };
    for (receiver, environment, name, local_site) in contexts {
        let argument = {
            let mut s = host.borrow_mut();
            let (at, scope) = s.syntax_nodes[site as usize];
            let origin = s.use_site(at, scope);
            let closed = s.uses.closed();
            s.fallback_argument(receiver, origin, closed)
        };
        lookup(
            context,
            Key { environment, ..key },
            host,
            argument,
            name,
            local_site,
            uc,
            depth + 1,
        )
        .await
        .map_err(|error| error.diagnostic)?;
    }
    storage::validate(context, key, host, receiver, site, uc, depth + 1).await?;
    Ok(receiver)
}
