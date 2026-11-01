//! M4: call preparation driven by the graph. The binder's one schedule runs a
//! step at a time; a written argument or a required default bound to a value
//! formal is requested as a graph value in its frame before the step that
//! consumes it, so its value and causes come from that one execution and no
//! binder step is replayed. Other inputs keep the binder's own formation.
use super::super::reference_uses::{UseContext, UseFailure};
use super::super::retained_support::{PreparedSupport, SupportPreparation};
use super::super::source_binding::BindingRequest;
use super::super::uses::UseId;
use super::*;
use garns_values::ConstantType;

/// The caller frame a call is prepared in.
#[derive(Clone, Copy)]
pub(super) struct Caller {
    pub context: UseContext,
    pub environment: EnvironmentId,
    pub seed: u32,
}

pub(super) enum Prepared<'a> {
    Probe(Answer<SupportPreparation<'a>>),
    Call(std::result::Result<PreparedSupport<'a>, UseFailure>),
}

#[allow(clippy::too_many_arguments)]
pub(super) async fn prepare<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    job: &Rc<Job<'a>>,
    caller: Caller,
    primary: SymbolId,
    signature: Answer<SignatureId>,
    arguments: &[&'a Value],
    source: &'a Value,
    scope: ScopeId,
    probe: bool,
) -> Prepared<'a> {
    // A probe binds in a context decorated with its own token, exactly as
    // the synchronous probe preparation did; every formed use carries it.
    let (bind_context, token, decoration, outer) = {
        let mut session = host.borrow_mut();
        let outer = session.declaration_environment(primary, caller.environment);
        if probe {
            let token = session.substitution.fresh_token();
            let decoration = session.uses.token(token);
            let environment = session
                .uses
                .decorate_environment(caller.context.environment, decoration);
            (
                UseContext { token, environment },
                Some(token),
                decoration,
                outer,
            )
        } else {
            // An ordinary call binds under the caller's own token.
            let closed = session.uses.closed();
            (caller.context, Some(caller.context.token), closed, outer)
        }
    };
    let bounded = |host: &Rc<RefCell<&'run mut Session<'a>>>| {
        token.map(|token| host.borrow_mut().substitution.enter_token(token))
    };
    let leave = |host: &Rc<RefCell<&'run mut Session<'a>>>, boundary| {
        if let Some(boundary) = boundary {
            host.borrow_mut().substitution.leave(boundary);
        }
    };
    let result = async {
        let closed = host.borrow().uses.closed();
        let signature = signature.map_err(|diagnostic| UseFailure {
            diagnostic,
            evidence: closed,
        })?;
        let boundary = bounded(host);
        let begun = host.borrow_mut().retained_support_begin(
            primary,
            outer,
            signature,
            arguments,
            source,
            scope,
            caller.environment,
            bind_context,
            0,
            caller.seed,
        );
        leave(host, boundary);
        let mut run = begun?;
        loop {
            let request = {
                let session = host.borrow();
                if session.retained_argument_route {
                    session.source_binding_request(&run.state)
                } else {
                    None
                }
            };
            let formed = match request {
                Some(BindingRequest::Written { node, scope, slot }) => {
                    let expected = host.borrow_mut().retained_value_slot(&slot);
                    match expected {
                        Some(expected) => Some((
                            node,
                            scope,
                            None,
                            form_value(
                                context,
                                key,
                                host,
                                job,
                                &caller,
                                node,
                                scope,
                                caller.environment,
                                bind_context,
                                expected,
                                decoration,
                            )
                            .await,
                        )),
                        None => None,
                    }
                }
                Some(BindingRequest::Default(request)) => {
                    let expected = host.borrow_mut().retained_value_slot(&request.slot);
                    match expected {
                        Some(expected) => {
                            host.borrow_mut().store.counters.retained_default_values += 1;
                            Some((
                                request.node,
                                request.scope,
                                Some(request.formal),
                                form_value(
                                    context,
                                    key,
                                    host,
                                    job,
                                    &caller,
                                    request.node,
                                    request.scope,
                                    request.environment,
                                    request.context,
                                    expected,
                                    // A default that reads an earlier parameter
                                    // reads the probe's decorated binding.
                                    decoration,
                                )
                                .await,
                            ))
                        }
                        None => None,
                    }
                }
                None => None,
            };
            if let Some((node, scope, formal, formed)) = formed {
                let mut session = host.borrow_mut();
                match (formed, formal) {
                    (Ok(formed), Some(formal)) => {
                        session.source_binding_supply_default(&mut run.state, formal, formed)
                    }
                    (Ok(formed), None) => {
                        session.source_binding_supply_written(&mut run.state, node, formed)
                    }
                    (Err(failure), _) => {
                        session.source_binding_fail(&mut run.state, node, scope, failure)
                    }
                }
            }
            let boundary = bounded(host);
            let done = host.borrow_mut().source_binding_step(&mut run.state);
            leave(host, boundary);
            if done {
                break;
            }
        }
        let boundary = bounded(host);
        let ended = host.borrow_mut().retained_support_end(run);
        leave(host, boundary);
        ended
    }
    .await;
    if probe {
        let boundary = bounded(host);
        let prepared = host.borrow_mut().retained_support_preparation(
            result,
            primary,
            source,
            scope,
            caller.environment,
        );
        leave(host, boundary);
        Prepared::Probe(prepared)
    } else {
        Prepared::Call(result)
    }
}

/// One argument or default value from a graph request in `environment` and
/// `use_context`, with its causes projected through the caller's frame.
#[allow(clippy::too_many_arguments)]
async fn form_value<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    job: &Rc<Job<'a>>,
    caller: &Caller,
    node: &'a Value,
    scope: ScopeId,
    environment: EnvironmentId,
    use_context: UseContext,
    expected: Option<ConstantType>,
    decoration: super::super::uses::EvidenceId,
) -> std::result::Result<(TermId, UseId), UseFailure> {
    let owner = {
        let mut session = host.borrow_mut();
        session.store.counters.retained_argument_values += 1;
        session.retained_argument_owners += 1;
        EvaluationOwner::Argument(session.retained_argument_owners)
    };
    let frame = Rc::new(EvaluationFrame {
        environment,
        context: use_context,
        seed: caller.seed,
        source: node,
        scope,
        expected,
        root_expr: None,
        member: false,
        value: true,
    });
    let value = tasks::evaluate(context, key, host, job, owner, frame).await;
    let mut session = host.borrow_mut();
    session.retained_formed_use(
        &value,
        caller.context,
        caller.environment,
        node,
        scope,
        environment,
        decoration,
    )
}
