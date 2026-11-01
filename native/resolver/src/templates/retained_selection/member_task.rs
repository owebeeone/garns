//! M1: module member values as graph nodes. A member node requests its
//! application's selection, then evaluates the selected body's member alias as
//! a retained expression; nested `F[args].Name` calls request member nodes of
//! the same runtime instead of starting another resolution.
use super::super::retained_candidate::RetainedObligation;
use super::super::retained_support::PreparedSupport;
use super::*;
use garns_values::validity::ValidType;

pub(super) async fn run<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    _jobs: Jobs<'a>,
    job: Rc<Job<'a>>,
    name: u32,
) -> Output {
    let Operation::Member(_, probe) = key.operation else {
        unreachable!()
    };
    if let Some(value) = host
        .borrow()
        .retained_members
        .get(&(key.application, name, probe))
    {
        return Output::Value(Rc::new(ValueUse {
            canonical: value.clone(),
            dependent: [false; 6],
        }));
    }
    let plan = &job.plan;
    let cached = {
        let session = host.borrow();
        if let Some(error) = session.retained_failure(key.application, plan.at, plan.scope) {
            Some(Err(error))
        } else if session.retained_selection_reusable(key.application) {
            session.selected.get(&key.application).copied().map(Ok)
        } else {
            None
        }
    };
    let selected = if let Some(result) = cached {
        result
    } else {
        let output = context
            .request(Key {
                operation: Operation::Selection,
                ..key
            })
            .await;
        let Output::Selection(result) = output.as_ref() else {
            unreachable!()
        };
        host.borrow_mut().publish_retained_selection(
            key.application,
            plan,
            result,
            plan.at,
            plan.scope,
            !job.external_selection,
        )
    };
    let (selected, environment) = match selected {
        Ok(selected) => selected,
        Err(error) => {
            let mut session = host.borrow_mut();
            let cause = session
                .retained_failure_recipe(key.application)
                .unwrap_or_else(|| session.guard_proofs.closed_recipe());
            let mut value = RetainedValue::failed(cause, error);
            if let Some(record) = session.retained_selections.get(&key.application) {
                value.reusable = record.reusable;
                value.execution_complete = record.execution_complete;
            }
            return finish(&mut session, key, name, value);
        }
    };
    if host.borrow().retained_selection_pending(key.application) {
        // An open selection completes as a semantic pending value; its
        // obligations are the selection record's, never copied per caller.
        let mut session = host.borrow_mut();
        let mut value =
            RetainedValue::pending(session.guard_proofs.closed_recipe(), ValidType::UNKNOWN);
        let record = session.retained_selections[&key.application].clone();
        value
            .obligations
            .extend(record.entry.obligations.iter().cloned());
        value
            .obligations
            .extend(record.fallback.obligations.iter().cloned());
        for candidate in &record.candidates {
            value
                .obligations
                .extend(candidate.obligations.iter().cloned());
        }
        return finish(&mut session, key, name, value);
    }
    let frame = {
        let mut session = host.borrow_mut();
        let member_name = session.retained_member_names.get(name).clone();
        let Some(member) = session.retained_member_alias(selected, &member_name) else {
            // Certification admits only a name no body declares (formal-bound
            // reads); the legacy member read reports it the same way. A formal
            // caller re-anchors it at its member step.
            let error = session.diagnostic(
                Failure::new(
                    "E_MEMBER",
                    format!(
                        "{} has no member {member_name}",
                        session.core.symbol(selected).name
                    ),
                ),
                plan.at,
                plan.scope,
            );
            let closed = session.guard_proofs.closed_recipe();
            let mut value = RetainedValue::failed(closed, error);
            if probe {
                value.facets[0] = session.retained_concept_choice_recipe(key.application);
                // The ordinary source member interface includes formation of
                // its receiver. Preserve those exact input facets on absence.
                for formal in session.core.symbol(plan.primary).formals.clone() {
                    let path = session
                        .guard_proofs
                        .intern_path(super::super::guard_projection::InputPath::Root(formal))
                        .0;
                    let set = session
                        .guard_proofs
                        .atom_set(super::super::recipe_sets::Atom {
                            path,
                            facet: super::super::guard_proofs::Facet::Value,
                        });
                    let cause = session.guard_proofs.recipe_from_set(set);
                    value.facets[0] = session.guard_proofs.join(value.facets[0], cause);
                }
            }
            return finish(&mut session, key, name, value);
        };
        session
            .alias_target(member, plan.at, plan.scope)
            .and_then(|(source, scope)| {
                session.retained_concept_frame(
                    key.application,
                    selected,
                    environment,
                    source,
                    scope,
                )
            })
            .map(|mut frame| {
                let frame_mut = Rc::get_mut(&mut frame).expect("new member frame has one owner");
                frame_mut.expected = None;
                frame_mut.member = true;
                frame
            })
    };
    let value = match frame {
        Ok(frame) => {
            tasks::evaluate(
                &context,
                key,
                &host,
                &job,
                EvaluationOwner::Member(name, probe),
                frame,
            )
            .await
        }
        Err(error) => Rc::new(ValueUse::closed(RetainedValue::failed(
            host.borrow().guard_proofs.closed_recipe(),
            error,
        ))),
    };
    let mut session = host.borrow_mut();
    let mut value = value.canonical.as_ref().clone();
    if value.failure.is_none() {
        // The member's value depends on which body was selected.
        let choice = session.retained_concept_choice_recipe(key.application);
        value.facets[0] = session.guard_proofs.join(choice, value.facets[0]);
    } else {
        // Selected-body failures cross the hard body boundary.
        value.facets = [session.guard_proofs.closed_recipe(); 6];
    }
    finish(&mut session, key, name, value)
}

fn finish(session: &mut Session<'_>, key: Key, name: u32, value: RetainedValue) -> Output {
    let value = Rc::new(value);
    if value.reusable && value.execution_complete {
        let Operation::Member(_, probe) = key.operation else {
            unreachable!()
        };
        session
            .retained_members
            .insert((key.application, name, probe), value.clone());
    }
    Output::Value(Rc::new(ValueUse {
        canonical: value,
        dependent: [false; 6],
    }))
}

/// A member call inside a retained expression: create or join the child job
/// in the current runtime, request its member node, and compose the child's
/// value facets into this caller through the existing support composition.
pub(super) async fn call<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    jobs: &Jobs<'a>,
    job: &Rc<Job<'a>>,
    frame: &EvaluationFrame<'a>,
    prepared: PreparedSupport<'a>,
    member: &str,
    scope: ScopeId,
    probe_site: Option<&'a Value>,
) -> Output {
    let probe = probe_site.is_some();
    let name = host
        .borrow_mut()
        .retained_member_names
        .intern(member.to_owned())
        .0;
    host.borrow_mut().store.counters.retained_member_calls += 1;
    let cached = host
        .borrow()
        .retained_members
        .get(&(prepared.application, name, probe))
        .cloned();
    let value = if let Some(value) = cached {
        value
    } else {
        let existing = jobs.borrow().get(&prepared.application).cloned();
        if existing.is_none() {
            let depth = job.plan.depth.saturating_add(1);
            let mut session = host.borrow_mut();
            if let Err(error) = session.budget(depth, prepared.source, scope) {
                session.store.counters.retained_context_limits += 1;
                let mut value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                value.reusable = false;
                value.execution_complete = false;
                return Output::Value(Rc::new(ValueUse::closed(value)));
            }
            session.store.counters.retained_max_depth =
                session.store.counters.retained_max_depth.max(depth as u64);
            let child = match session.retained_job(
                prepared.application,
                prepared.primary,
                prepared.environment,
                prepared.source,
                prepared.scope,
                depth,
            ) {
                Ok(child) => child,
                Err(error) => {
                    let value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                    return Output::Value(Rc::new(ValueUse::closed(value)));
                }
            };
            jobs.borrow_mut().insert(prepared.application, child);
        }
        job.call_targets
            .borrow_mut()
            .insert(key.operation, (prepared.application, false));
        let output = context
            .request(Key {
                application: prepared.application,
                environment: prepared.environment,
                operation: Operation::Member(name, probe),
            })
            .await;
        let Output::Value(value) = output.as_ref() else {
            unreachable!()
        };
        value.canonical.clone()
    };
    let mut session = host.borrow_mut();
    if value.failure.is_some() {
        if probe && super::super::rules::permits_rejection(value.failure.as_ref().unwrap().code) {
            let result = (|| {
                let (_, inner) = session.retained_support_compose_token(
                    &prepared,
                    value.facets[0],
                    0,
                    prepared.context.token,
                )?;
                if !inner {
                    return Ok(None);
                }
                let (mut cause, mut outer) = session.retained_support_compose_token(
                    &prepared,
                    value.facets[0],
                    0,
                    frame.context.token,
                )?;
                probe_formation(&mut session, &prepared, frame, &mut cause, &mut outer)?;
                let mut canonical = value.as_ref().clone();
                canonical.failure = None;
                canonical.value = Some(garns_values::Constant::Boolean(false));
                canonical.ty = ValidType::BOOLEAN;
                canonical.facets = [session.guard_proofs.closed_recipe(); 6];
                canonical.facets[0] = cause;
                Ok(Some(ValueUse {
                    canonical: Rc::new(canonical),
                    dependent: [outer, false, false, false, false, false],
                }))
            })();
            match result {
                Ok(Some(value)) => return Output::Value(Rc::new(value)),
                Ok(None) => {}
                Err(error) => {
                    return Output::Value(Rc::new(ValueUse::closed(RetainedValue::failed(
                        session.guard_proofs.closed_recipe(),
                        error,
                    ))));
                }
            }
        }
        // Member reads have the ordinary hard boundary; only supports
        // introduces a rejection permission.
        let mut failed = value.as_ref().clone();
        failed.facets = [session.guard_proofs.closed_recipe(); 6];
        // A shared child selection failure anchored at a caller's demand site
        // is reported at this caller's own site, as the legacy route does.
        if let Some(projected) =
            session.retained_failure(prepared.application, prepared.source, prepared.scope)
        {
            failed.failure = Some(projected);
        } else if let Some(source) = probe_site {
            let missing =
                session
                    .selected
                    .get(&prepared.application)
                    .is_some_and(|&(selected, _)| {
                        session.retained_member_alias(selected, member).is_none()
                    });
            if missing {
                if let Some(error) = &value.failure {
                    let at = crate::declarations::references::spine(session.core.grammar(), source)
                        .ok()
                        .flatten()
                        .and_then(|reference| match reference.steps.last() {
                            Some(crate::declarations::references::Step::Member { at, .. }) => {
                                Some(*at)
                            }
                            _ => None,
                        })
                        .unwrap_or(source);
                    failed.failure = Some(session.diagnostic(
                        Failure::new(error.code, error.message.clone()),
                        at,
                        scope,
                    ));
                }
            }
        }
        return Output::Value(Rc::new(ValueUse::closed(failed)));
    }
    let mut canonical = value.as_ref().clone();
    canonical.obligations = Vec::new();
    let mut dependent = [false; 6];
    for index in 0..6 {
        match session.retained_support_compose_token(
            &prepared,
            value.facets[index],
            0,
            frame.context.token,
        ) {
            Ok((recipe, permission)) => {
                canonical.facets[index] = recipe;
                dependent[index] = permission;
            }
            Err(error) => {
                let value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                return Output::Value(Rc::new(ValueUse::closed(value)));
            }
        }
    }
    if probe {
        if let Err(error) = probe_formation(
            &mut session,
            &prepared,
            frame,
            &mut canonical.facets[0],
            &mut dependent[0],
        ) {
            return Output::Value(Rc::new(ValueUse::closed(RetainedValue::failed(
                session.guard_proofs.closed_recipe(),
                error,
            ))));
        }
    }
    if canonical.value.is_none() {
        canonical.obligations.push(RetainedObligation {
            stage: CandidateState::GuardRejected,
            source: prepared.source as *const Value as usize,
            scope: prepared.scope,
            environment: frame.environment,
        });
    }
    session.sync_retained_set_metrics();
    Output::Value(Rc::new(ValueUse {
        canonical: Rc::new(canonical),
        dependent,
    }))
}

fn probe_formation<'a>(
    session: &mut Session<'a>,
    prepared: &PreparedSupport<'a>,
    frame: &EvaluationFrame<'a>,
    cause: &mut super::super::guard_proofs::RecipeId,
    dependent: &mut bool,
) -> super::super::resolve::Answer<()> {
    let formation = session.retained_support_formation_recipe(prepared, 0)?;
    *cause = session.guard_proofs.join(*cause, formation);
    *dependent |= session
        .uses
        .contains(prepared.formation, frame.context.token, &mut session.store)
        .map_err(|error| session.diagnostic(error, prepared.source, prepared.scope))?;
    Ok(())
}

/// M1b: `Head.Name` where `Head` is a captured module formal. The bound
/// application joins this runtime as a job whose member node is requested;
/// its value's causes compose through the sub-uses the projector's Argument
/// step yields from `Head`'s use, as the legacy use evaluator reads an alias
/// in the receiver's environment. A name no body of the bound family declares
/// is E_MEMBER at this member step, with `Head`'s member evidence.
pub(super) async fn formal_call<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    jobs: &Jobs<'a>,
    job: &Rc<Job<'a>>,
    frame: &EvaluationFrame<'a>,
    call: &super::super::retained_expression_plan::CallSpec<'a>,
    scope: ScopeId,
) -> Output {
    let member = call.member.expect("a formal member call names its member");
    let (argument, term, primary, input, at, name) = {
        let mut session = host.borrow_mut();
        session.store.counters.retained_member_calls += 1;
        session.store.counters.retained_formal_member_reads += 1;
        let name = session.retained_member_names.intern(member.to_owned()).0;
        let at = crate::declarations::references::spine(session.core.grammar(), call.source)
            .ok()
            .flatten()
            .and_then(|reference| match reference.steps.last() {
                Some(crate::declarations::references::Step::Member { at, .. }) => Some(*at),
                _ => None,
            })
            .unwrap_or(call.source);
        let internal = |session: &Session<'a>, message: &str| {
            let value = RetainedValue::failed(
                session.guard_proofs.closed_recipe(),
                session.diagnostic(
                    Failure::new("E_INTERNAL", message.to_owned()),
                    call.source,
                    scope,
                ),
            );
            Output::Value(Rc::new(ValueUse::closed(value)))
        };
        let Some(argument) = session.use_binding(frame.context.environment, call.primary) else {
            return internal(&session, "captured module formal has no use");
        };
        let term = session.store.unalias(session.uses.get(argument).term);
        let primary = match *session.store.term(term) {
            Term::Application { family, .. } => match *session.store.term(family) {
                Term::Family { symbol, .. } => symbol,
                _ => return internal(&session, "bound module has no family"),
            },
            _ => return internal(&session, "certified module formal is not an application"),
        };
        let Some(&input) = session.application_environments.get(&term) else {
            return internal(
                &session,
                "bound module application has no input environment",
            );
        };
        if !session.retained_member_declared(primary, member) {
            // Dynamic E_MEMBER, decided without entering the bound family.
            let owner = session
                .selected
                .get(&term)
                .map_or(primary, |&(symbol, _)| symbol);
            let error = session.diagnostic(
                Failure::new(
                    "E_MEMBER",
                    format!("{} has no member {member}", session.core.symbol(owner).name),
                ),
                at,
                scope,
            );
            return member_failure(&mut session, frame, argument, error);
        }
        (argument, term, primary, input, at, name)
    };
    let cached = host
        .borrow()
        .retained_members
        .get(&(term, name, false))
        .cloned();
    let value = if let Some(value) = cached {
        value
    } else {
        if jobs.borrow().get(&term).is_none() {
            let depth = job.plan.depth.saturating_add(1);
            let mut session = host.borrow_mut();
            if let Err(error) = session.budget(depth, at, scope) {
                session.store.counters.retained_context_limits += 1;
                let mut value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                value.reusable = false;
                value.execution_complete = false;
                return Output::Value(Rc::new(ValueUse::closed(value)));
            }
            let child = match session.retained_job(term, primary, input, at, scope, depth) {
                Ok(child) => child,
                Err(error) => {
                    let value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                    return Output::Value(Rc::new(ValueUse::closed(value)));
                }
            };
            jobs.borrow_mut().insert(term, child);
        }
        job.call_targets
            .borrow_mut()
            .insert(key.operation, (term, false));
        let output = context
            .request(Key {
                application: term,
                environment: input,
                operation: Operation::Member(name, false),
            })
            .await;
        let Output::Value(value) = output.as_ref() else {
            unreachable!()
        };
        value.canonical.clone()
    };
    let mut session = host.borrow_mut();
    if value.failure.is_some() {
        let mut failed = value.as_ref().clone();
        failed.facets = [session.guard_proofs.closed_recipe(); 6];
        return Output::Value(Rc::new(ValueUse::closed(failed)));
    }
    // Bind the bound family's formals to the projector's Argument children.
    let Term::Application { family, .. } = *session.store.term(term) else {
        unreachable!()
    };
    let Term::Family { signature, .. } = *session.store.term(family) else {
        unreachable!()
    };
    let formals: Vec<_> = session
        .store
        .signature_of(signature)
        .formals
        .iter()
        .map(|formal| formal.symbol)
        .collect();
    let mut bindings = Vec::with_capacity(formals.len());
    for (index, symbol) in formals.into_iter().enumerate() {
        match session.argument_child_use(argument, index) {
            Ok(child) => bindings.push((symbol, child)),
            Err(error) => {
                let error = session.diagnostic(error, at, scope);
                let value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                return Output::Value(Rc::new(ValueUse::closed(value)));
            }
        }
    }
    let empty = session.uses.empty_environment();
    let environment = session.uses.extend_environment(empty, bindings);
    let site = session.use_site(call.source, scope);
    let mut canonical = value.as_ref().clone();
    canonical.obligations = Vec::new();
    let mut dependent = [false; 6];
    // Which module supplies the member is itself an input of every facet, as
    // the legacy use evaluator joins the receiver's member evidence into each.
    let receiver = session.uses.get(argument).member_evidence;
    let current = &mut **session;
    let receiver_dependent =
        match current
            .uses
            .contains(receiver, frame.context.token, &mut current.store)
        {
            Ok(value) => value,
            Err(error) => {
                let error = session.diagnostic(error, at, scope);
                let value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                return Output::Value(Rc::new(ValueUse::closed(value)));
            }
        };
    let markers = std::mem::take(&mut session.guard_proofs.seeds[frame.seed as usize].markers);
    let receiver_cause =
        session.abstract_guard_proof(receiver, &markers, &mut crate::intern::map(), 0);
    session.guard_proofs.seeds[frame.seed as usize].markers = markers;
    let receiver_cause = match receiver_cause {
        Ok(cause) => cause,
        Err(error) => {
            let error = session.diagnostic(error, at, scope);
            let value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
            return Output::Value(Rc::new(ValueUse::closed(value)));
        }
    };
    for index in 0..6 {
        let composition = super::super::guard_proofs::Composition {
            inner: value.facets[index],
            primary,
            token: frame.context.token,
            environment,
            semantic: input,
            site,
            parent_seed: frame.seed,
        };
        match session.retained_compose(composition, 0, frame.context.token) {
            Ok((recipe, permission)) => {
                canonical.facets[index] = session.guard_proofs.join(recipe, receiver_cause);
                dependent[index] = permission || receiver_dependent;
            }
            Err(error) => {
                let error = session.diagnostic(error, at, scope);
                let value = RetainedValue::failed(session.guard_proofs.closed_recipe(), error);
                return Output::Value(Rc::new(ValueUse::closed(value)));
            }
        }
    }
    if canonical.value.is_none() {
        canonical.obligations.push(RetainedObligation {
            stage: CandidateState::GuardRejected,
            source: call.source as *const Value as usize,
            scope,
            environment: frame.environment,
        });
    }
    session.sync_retained_set_metrics();
    Output::Value(Rc::new(ValueUse {
        canonical: Rc::new(canonical),
        dependent,
    }))
}

/// A member the bound module does not declare is a hard E_MEMBER at the
/// member step, as the legacy route reports it; it never rejects softly.
fn member_failure<'a>(
    session: &mut Session<'a>,
    _frame: &EvaluationFrame<'a>,
    _argument: super::super::uses::UseId,
    error: crate::declarations::model::Diagnostic,
) -> Output {
    let closed = session.guard_proofs.closed_recipe();
    Output::Value(Rc::new(ValueUse::closed(RetainedValue::failed(
        closed, error,
    ))))
}
