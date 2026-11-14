use super::*;

pub(in crate::templates::retained_selection) async fn compatible<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    actual: TermId,
    owner: TermId,
    site: u32,
    depth: usize,
) -> Answer<bool> {
    let Some((field, actual_owner)) = host.borrow().contextual_field(actual) else {
        return Ok(false);
    };
    let owner_matches = {
        let s = host.borrow();
        let owner = s.store.unalias(owner);
        s.store.equivalent(actual_owner, owner)
            || matches!(s.store.term(owner),Term::Nominal{symbol,..}|Term::Bound{symbol,..} if s.core.symbol(*symbol).kind()==Kind::ResourceKind)
    };
    if !owner_matches {
        return Ok(false);
    }
    let (value, uc) = {
        let mut s = host.borrow_mut();
        let (at, scope) = s.syntax_nodes[site as usize];
        let origin = s.use_site(at, scope);
        let closed = s.uses.closed();
        (
            s.fallback_argument(field, origin, closed),
            UseContext {
                token: s.substitution.fresh_token(),
                environment: s.uses.empty_environment(),
            },
        )
    };
    let ty = field_type(context, key, host, value, site, uc, depth + 1)
        .await
        .map_err(|failure| failure.diagnostic)?;
    if host
        .borrow()
        .store
        .contains_dependent(host.borrow().uses.get(ty).term)
    {
        return Ok(true);
    }
    Ok(identity_target(context, key, host, ty, site, uc, depth + 1)
        .await
        .map_err(|failure| failure.diagnostic)?
        .is_some())
}
