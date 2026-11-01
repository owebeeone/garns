//! Source scalar demands share the causal continuation; literals/operators only
//! consume immediate graph results. There is no parallel plain scalar driver.
use super::*;
pub(super) async fn evaluate<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    at: &'a Value,
    scope: ScopeId,
    depth: usize,
) -> Answer<TermId> {
    let (site, uc) = {
        let mut s = host.borrow_mut();
        let site = s.source_site(at, scope);
        let uc = super::super::reference_uses::UseContext {
            token: s.substitution.fresh_token(),
            environment: s.uses.empty_environment(),
        };
        (site, uc)
    };
    let id = super::source_uses::request(
        context,
        key,
        host,
        super::source_uses::UseOp::Form(site, None),
        key.environment,
        uc,
        depth,
    )
    .await
    .map_err(|e| e.diagnostic)?;
    Ok(host.borrow().uses.get(id).term)
}
