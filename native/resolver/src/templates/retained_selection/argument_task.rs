//! M4: call preparation driven by the graph. The binder's one schedule runs a
//! step at a time; a written argument or a required default bound to a value
//! formal is requested as a graph value in its frame before the step that
//! consumes it, so its value and causes come from that one execution and no
//! binder step is replayed. Other inputs keep the binder's own formation.
use super::super::reference_uses::{UseContext, UseFailure};
use super::super::retained_support::{PreparedSupport, SupportPreparation};
use super::*;
use crate::templates::reference_uses::FailureCause;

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
    _arguments: &[&'a Value],
    source: &'a Value,
    scope: ScopeId,
    probe: bool,
) -> Prepared<'a> {
    // A probe binds in a context decorated with its own token, exactly as
    // the synchronous probe preparation did; every formed use carries it.
    let (bind_context, token, _decoration, outer) = {
        let mut session = host.borrow_mut();
        let outer = session.declaration_environment(primary, caller.environment);
        if probe {
            let token = session.substitution.fresh_token();
            // A nested probe changes rejection permission, not the canonical
            // producer whose inputs its proof recipes are relative to.
            session
                .guard_proofs
                .context_seeds
                .insert(token, caller.seed);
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
            cause: FailureCause::Ordinary(closed),
        })?;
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
        let actual_origins = host.borrow().core.symbol(primary).kind() == Kind::Concept;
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
            job.plan.depth,
            None,
            actual_origins,
            false,
        )
        .await?;
        let arguments = bound.2;
        let binding_context = bound.1;
        let own_formals = {
            let session = host.borrow();
            match &bound.0 {
                Binding::Bound { environment, .. } => session
                    .store
                    .bindings(*environment)
                    .iter()
                    .map(|(formal, _)| *formal)
                    .collect::<Vec<_>>(),
                _ => Vec::new(),
            }
        };
        let mut session = host.borrow_mut();
        let mut prepared = session.retained_support_bound(
            primary,
            outer,
            signature,
            bound,
            source,
            scope,
            caller.environment,
            caller.seed,
        )?;
        if actual_origins && !probe {
            let Term::Application { family, .. } = *session.store.term(prepared.application) else {
                unreachable!("completed binder returns an application");
            };
            let parent = session.source_frame_owner(caller.context.environment);
            let event = session.report_events.begin(
                site,
                caller.environment,
                false,
                family,
                caller.context.environment,
                None,
                parent,
            );
            session.report_events.formed(event, prepared.application);
            session.report_events.completed_arguments(
                event,
                arguments,
                binding_context.environment,
            );
            let bindings = own_formals
                .into_iter()
                .filter_map(|formal| {
                    session
                        .uses
                        .binding(binding_context.environment, formal)
                        .map(|argument| (formal, argument))
                })
                .collect();
            session.report_events.bound(event, bindings);
            prepared.source_frame = Some(event);
        }
        return Ok(prepared);
    }
    .await
    .map_err(|mut failure: UseFailure| {
        let session = host.borrow();
        if failure.diagnostic.code == "E_ALIAS_LIMIT"
            && session.core.symbol(primary).kind() == Kind::Concept
        {
            failure.diagnostic.code = "E_CONCEPT_LIMIT";
        }
        failure
    });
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
