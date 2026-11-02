//! Plain source consumers use the causal application continuation. Selection is
//! shared with retained guards; operands and required defaults are graph edges.
use super::*;
pub(super) async fn apply<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    receiver: TermId,
    site: u32,
    depth: usize,
) -> Answer<TermId> {
    let (receiver, uc) = {
        let mut s = host.borrow_mut();
        let (at, scope) = s.syntax_nodes[site as usize];
        let use_site = s.use_site(at, scope);
        let closed = s.uses.closed();
        let receiver = s.fallback_argument(receiver, use_site, closed);
        let uc = super::super::reference_uses::UseContext {
            token: s.substitution.fresh_token(),
            environment: s.uses.empty_environment(),
        };
        s.creation_contexts.insert(uc.token, ());
        (receiver, uc)
    };
    let result = super::source_uses::request(
        context,
        key,
        host,
        super::source_uses::UseOp::ApplyTerm(receiver, site),
        key.environment,
        uc,
        depth,
    )
    .await;
    host.borrow_mut().creation_contexts.remove(&uc.token);
    let id = result.map_err(|e| e.diagnostic)?;
    Ok(host.borrow().uses.get(id).term)
}
pub(super) async fn select<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    _key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    jobs: &Jobs<'a>,
    application: TermId,
    primary: SymbolId,
    environment: EnvironmentId,
    at: &'a Value,
    scope: ScopeId,
    depth: usize,
) -> Answer<()> {
    let cached = {
        let s = host.borrow();
        if let Some(e) = s.retained_failure(application, at, scope) {
            return Err(e);
        }
        s.retained_selection_reusable(application)
    };
    if cached {
        let s = host.borrow();
        let needs_body = s.core.symbol(primary).kind() == Kind::Concept
            && !s.retained_selection_pending(application)
            && !s
                .retained_concepts
                .get(&application)
                .is_some_and(|r| r.value.reusable && r.value.execution_complete);
        if !needs_body {
            return Ok(());
        }
    }
    let existing = jobs.borrow().get(&application).cloned();
    let job = if let Some(job) = existing {
        job
    } else {
        let mut session = host.borrow_mut();
        let job = session.retained_job(application, primary, environment, at, scope, depth + 1)?;
        session.route_selections.entry(primary).or_default().0 += 1;
        jobs.borrow_mut().insert(application, job.clone());
        job
    };
    if !cached {
        let result = context
            .request(Key {
                application,
                environment,
                operation: Operation::Selection,
            })
            .await;
        let Output::Selection(result) = result.as_ref() else {
            unreachable!()
        };
        host.borrow_mut().publish_retained_selection(
            application,
            &job.plan,
            result,
            at,
            scope,
            true,
        )?;
    }
    Ok(())
}
