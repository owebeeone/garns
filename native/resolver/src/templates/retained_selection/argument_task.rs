//! M4: call preparation driven by the graph. The binder's one schedule runs a
//! step at a time; a written argument or a required default bound to a value
//! formal is requested as a graph value in its frame before the step that
//! consumes it, so its value and causes come from that one execution and no
//! binder step is replayed. Other inputs keep the binder's own formation.
use super::super::reference_uses::{UseContext, UseFailure};
use super::super::retained_support::{PreparedSupport, SupportPreparation};
use super::super::source_binding::{BindingRequest, SourceBindingState};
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
        if host.borrow().source_active {
            let bracket = {
                let s = host.borrow();
                crate::declarations::references::spine(s.core.grammar(), source)
                    .ok()
                    .flatten()
                    .and_then(|v| {
                        v.steps.iter().find_map(|step| match step {
                            crate::declarations::references::Step::Bracket { at, .. } => Some(*at),
                            _ => None,
                        })
                    })
                    .unwrap_or(source)
            };
            let site = host.borrow_mut().source_site(bracket, scope);
            let bound = source_uses::application::bind(
                context,
                Key {
                    environment: caller.environment,
                    ..key
                },
                host,
                signature,
                outer,
                bind_context,
                bind_context,
                site,
                0,
                None,
            )
            .await?;
            return host.borrow_mut().retained_support_bound(
                primary,
                outer,
                signature,
                bound,
                source,
                scope,
                caller.environment,
                caller.seed,
            );
        }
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
        drive(
            context,
            key,
            host,
            job,
            &caller,
            &mut run.state,
            bind_context,
            decoration,
            token,
            // M4b: a written constructor argument is formed in the graph only
            // where the preflight admits it, a guard's support call.
            probe,
        )
        .await;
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

/// The binder's one schedule, a step at a time. Before each step, the input it
/// consumes is formed by a graph request when the graph forms it: a written
/// fixed value argument, a required value default, a written value element of
/// a pack slot (M4b; every one is requested before the step that captures
/// them), or, where `constructors`, a written constructor argument (M4b).
/// Anything else keeps the binder's own formation. No step is replayed.
#[allow(clippy::too_many_arguments)]
async fn drive<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    job: &Rc<Job<'a>>,
    caller: &Caller,
    state: &mut SourceBindingState<'a>,
    bind_context: UseContext,
    decoration: super::super::uses::EvidenceId,
    token: Option<super::super::uses::Token>,
    constructors: bool,
) {
    loop {
        let request = {
            let session = host.borrow();
            if session.retained_argument_route {
                session.source_binding_request(state)
            } else {
                None
            }
        };
        let mut pack = false;
        let formed = match request {
            Some(BindingRequest::Written { node, scope, slot }) => {
                pack = slot == Slot::Pack;
                let expected = if pack {
                    host.borrow()
                        .retained_pack_value_element(node, scope)
                        .then_some(None)
                } else {
                    host.borrow_mut().retained_value_slot(&slot)
                };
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
                            caller,
                            node,
                            scope,
                            caller.environment,
                            bind_context,
                            expected,
                            decoration,
                        )
                        .await,
                    )),
                    None if constructors && !pack => Box::pin(form_constructor(
                        context,
                        key,
                        host,
                        job,
                        caller,
                        node,
                        scope,
                        state.depth(),
                        bind_context,
                        decoration,
                        token,
                    ))
                    .await
                    .map(|formed| (node, scope, None, formed)),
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
                                caller,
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
        match formed {
            Some((node, scope, formal, formed)) => {
                let mut session = host.borrow_mut();
                match (formed, formal) {
                    (Ok(formed), Some(formal)) => {
                        session.source_binding_supply_default(state, formal, formed)
                    }
                    (Ok(formed), None) => {
                        session.source_binding_supply_written(state, node, formed)
                    }
                    (Err(failure), _) => session.source_binding_fail(state, node, scope, failure),
                }
            }
            None if pack => host.borrow().source_binding_decline(state),
            None => {}
        }
        // A pack slot captures every remaining input in one step: keep forming
        // its elements until none is left to request.
        if pack {
            continue;
        }
        let boundary = token.map(|token| host.borrow_mut().substitution.enter_token(token));
        let done = host.borrow_mut().source_binding_step(state);
        if let Some(boundary) = boundary {
            host.borrow_mut().substitution.leave(boundary);
        }
        if done {
            break;
        }
    }
}

/// M4b: a written constructor argument bound through the same schedule: its
/// signature from a graph signature node, its inputs by `drive` (without
/// further constructors), then the existing application completion (M5b).
/// `None` when the argument is not the admitted constructor shape.
#[allow(clippy::too_many_arguments)]
async fn form_constructor<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    job: &Rc<Job<'a>>,
    caller: &Caller,
    node: &'a Value,
    scope: ScopeId,
    depth: usize,
    bind_context: UseContext,
    decoration: super::super::uses::EvidenceId,
    token: Option<super::super::uses::Token>,
) -> Option<std::result::Result<(TermId, UseId), UseFailure>> {
    // `depth` is the binding's own; the binder forms an input at depth + 1
    // (`form_actual_use`), its head at depth + 2 (`reference_use`) and the
    // bracket's budget and binding at depth + 3 (`bracket_use`). Head, start
    // and finish run inside the binding's token boundary, as the binder's own
    // formation does.
    let enter = |host: &Rc<RefCell<&'run mut Session<'a>>>| {
        token.map(|token| host.borrow_mut().substitution.enter_token(token))
    };
    let leave = |host: &Rc<RefCell<&'run mut Session<'a>>>, boundary| {
        if let Some(boundary) = boundary {
            host.borrow_mut().substitution.leave(boundary);
        }
    };
    let boundary = enter(host);
    let head = host.borrow_mut().written_constructor_head(
        node,
        scope,
        caller.environment,
        bind_context,
        depth + 2,
    );
    leave(host, boundary);
    let head = head?;
    let head = match head {
        Ok(head) => head,
        Err(failure) => return Some(Err(failure)),
    };
    host.borrow_mut().store.counters.retained_constructor_values += 1;
    let output = context
        .request(Key {
            environment: head.environment,
            operation: Operation::Signature(head.symbol),
            ..key
        })
        .await;
    let Output::Signature(signature) = output.as_ref() else {
        unreachable!()
    };
    let signature = match signature.clone() {
        Ok(signature) => signature,
        Err(diagnostic) => {
            let evidence = host.borrow().uses.closed();
            return Some(Err(UseFailure {
                diagnostic,
                evidence,
            }));
        }
    };
    let boundary = enter(host);
    let started = host.borrow_mut().written_constructor_start(
        &head,
        signature,
        caller.environment,
        bind_context,
        scope,
        depth + 3,
    );
    leave(host, boundary);
    let mut state = match started {
        Ok(state) => state,
        Err(failure) => return Some(Err(failure)),
    };
    drive(
        context,
        key,
        host,
        job,
        caller,
        &mut state,
        bind_context,
        decoration,
        token,
        false,
    )
    .await;
    let boundary = enter(host);
    let formed =
        host.borrow_mut()
            .written_constructor_finish(head, signature, state, scope, depth + 3);
    leave(host, boundary);
    Some(formed)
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
