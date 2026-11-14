use super::*;

/// Missing lexical names may be supplied by the active owner's bound bases.
/// The declaration's own body is still evaluated in its original owner context.
pub(in crate::templates::retained_selection) async fn name_origin<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    name: &str,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (local, owner, header) = {
        let s = host.borrow();
        let (_, scope) = s.syntax_nodes[site as usize];
        let local = s.core.lookup(name, scope);
        let mut current = Some(scope);
        let mut owner = None;
        while let Some(scope) = current {
            let view = s.core.scope(scope);
            if let ScopeRole::Owned(symbol) = view.role
                && matches!(
                    s.core.symbol(symbol).kind(),
                    Kind::Module | Kind::World | Kind::Deployment
                )
            {
                owner = Some(symbol);
                break;
            }
            current = view.parent;
        }
        (local, owner, s.composition_header_sites.contains_key(&site))
    };
    if let Some(owner) = owner
        && !header
    {
        let owned_local = local.is_some();
        if !owned_local {
            let (receiver, name_id) = {
                let mut s = host.borrow_mut();
                let name_id = s.retained_member_names.intern(name.to_owned()).0;
                let term = s
                    .composition_owners
                    .get(&(owner, key.environment))
                    .copied()
                    .unwrap_or_else(|| {
                        s.store.intern(Term::Bound {
                            symbol: owner,
                            environment: key.environment,
                            category: Category::Module,
                        })
                    });
                let (at, scope) = s.syntax_nodes[site as usize];
                let origin = s.use_site(at, scope);
                let closed = s.uses.closed();
                let receiver = s.fallback_argument(term, origin, closed);
                let value = s.uses.get(receiver);
                let receiver = s.uses.derived(ArgumentUse {
                    environment: uc.environment,
                    ..value
                });
                (receiver, name_id)
            };
            match lookup(context, key, host, receiver, name_id, site, uc, depth + 1).await {
                Ok(argument) => return Ok(argument),
                Err(error) if error.diagnostic.code == "E_MEMBER" => {}
                Err(error) => return Err(error),
            }
        }
    }
    let symbol = local.ok_or_else(|| {
        error(
            &host.borrow(),
            site,
            "E_NAME",
            format!("unresolved identifier {name}"),
        )
    })?;
    let mut s = host.borrow_mut();
    let environment = if matches!(s.core.symbol(symbol).entity, Entity::Formal(_)) {
        // A resumable binder's prefix is not an owned body environment yet.
        // Keep its actual earlier bindings until Symbol consumes the formal.
        key.environment
    } else {
        s.declaration_environment(symbol, key.environment)
    };
    let category = super::super::super::resolve::category(s.core.symbol(symbol).kind())
        .unwrap_or(Category::Module);
    let term = s.store.intern(Term::Bound {
        symbol,
        environment,
        category,
    });
    let (at, scope) = s.syntax_nodes[site as usize];
    let origin = s.use_site(at, scope);
    let closed = s.uses.closed();
    let argument = s.fallback_argument(term, origin, closed);
    let value = s.uses.get(argument);
    Ok(s.uses.derived(ArgumentUse {
        environment: uc.environment,
        ..value
    }))
}

pub(in crate::templates::retained_selection) async fn lexical<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    name: &str,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let origin = name_origin(context, key, host, name, site, uc, depth).await?;
    let value = host.borrow().uses.get(origin);
    let identity = {
        let s = host.borrow();
        match *s.store.term(value.term) {
            Term::Bound {
                symbol,
                environment,
                ..
            } => Some((symbol, environment)),
            _ => None,
        }
    };
    if let Some((symbol, environment)) = identity {
        request(
            context,
            key,
            host,
            UseOp::Symbol(symbol, site),
            environment,
            UseContext {
                environment: value.environment,
                ..uc
            },
            depth + 1,
        )
        .await
    } else {
        Ok(origin)
    }
}
