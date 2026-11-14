//! Causal arguments drive the same resumable binder and selection dependency.
use super::super::super::expansion_uses::ExpansionUse;
use super::super::super::source_binding::BindingRequest;
use super::super::super::uses::UsePackId;
use super::*;
use crate::intern::{Map, map};
use crate::templates::reference_uses::FailureCause;

mod pending;

pub(super) async fn apply<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    jobs: &Jobs<'a>,
    receiver: UseId,
    site: u32,
    uc: UseContext,
    depth: usize,
    formed: Option<(PackId, UsePackId)>,
    term_only: bool,
) -> UseAnswer {
    let event = {
        let mut s = host.borrow_mut();
        let term = s.uses.get(receiver).term;
        let template = matches!(
            s.store.term(s.store.unalias(term)),
            Term::Family { .. }
                | Term::FamilyView { .. }
                | Term::FamilyVariable { .. }
                | Term::Nominal {
                    category: Category::Module,
                    ..
                }
                | Term::Bound {
                    category: Category::Module,
                    ..
                }
        );
        let parent = s.source_frame_owner(uc.environment);
        template.then(|| {
            s.report_events.begin(
                site,
                key.environment,
                key.effects,
                term,
                uc.environment,
                Some(receiver),
                parent,
            )
        })
    };
    let result = apply_inner(
        context, key, host, jobs, receiver, site, uc, depth, formed, term_only, event,
    )
    .await;
    if let Some(event) = event {
        let mut s = host.borrow_mut();
        let outcome = result
            .as_ref()
            .map(|&id| s.uses.get(id).term)
            .map_err(|error| error.diagnostic.code);
        s.report_events.finish(event, outcome);
        s.report_events.finish_use(
            event,
            result
                .as_ref()
                .copied()
                .map_err(|error| error.diagnostic.code),
        );
    }
    result
}

async fn apply_inner<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    jobs: &Jobs<'a>,
    receiver: UseId,
    site: u32,
    uc: UseContext,
    depth: usize,
    formed: Option<(PackId, UsePackId)>,
    term_only: bool,
    event: Option<usize>,
) -> UseAnswer {
    let builtin = {
        let s = host.borrow();
        match *s.store.term(s.store.unalias(s.uses.get(receiver).term)) {
            Term::PackBuiltin(b) => Some(b),
            _ => None,
        }
    };
    if let Some(builtin) = builtin {
        return super::builtin::apply(context, key, host, builtin, receiver, site, uc, depth).await;
    }
    let concrete = {
        let s = host.borrow();
        match *s.store.term(s.store.unalias(s.uses.get(receiver).term)) {
            Term::Nominal {
                symbol,
                category: Category::Module,
            } => Some((symbol, s.store.empty_environment())),
            Term::Bound {
                symbol,
                environment,
                category: Category::Module,
            } => Some((symbol, environment)),
            _ => None,
        }
    };
    let receiver = if let Some((symbol, environment)) = concrete {
        let output = super::super::source_task::request(
            context,
            key,
            host,
            Source::Signature(symbol, site),
            environment,
            depth + 1,
        )
        .await
        .map_err(|diagnostic| UseFailure {
            diagnostic,
            cause: FailureCause::Ordinary(host.borrow().uses.closed()),
        })?;
        let Output::Signature(signature) = output.as_ref() else {
            unreachable!()
        };
        let signature = signature.clone().map_err(|diagnostic| UseFailure {
            diagnostic,
            cause: FailureCause::Ordinary(host.borrow().uses.closed()),
        })?;
        let mut s = host.borrow_mut();
        let value = s.uses.get(receiver);
        let term = s.store.intern(Term::Family {
            symbol,
            environment,
            signature,
        });
        s.uses.derived(ArgumentUse { term, ..value })
    } else {
        receiver
    };
    let is_family = {
        let s = host.borrow();
        matches!(
            s.store.term(s.store.unalias(s.uses.get(receiver).term)),
            Term::Family { .. } | Term::FamilyView { .. }
        )
    };
    if !is_family {
        let written = super::super::source_registration::written(&host.borrow(), site);
        if written
            .iter()
            .any(|node| host.borrow().core.grammar().is(node, "pack_expansion"))
        {
            return Err(failure(
                &host.borrow(),
                site,
                "E_PACK_EXPANSION_CONTEXT",
                "pack expansion requires a template receiver",
            ));
        }
        if written.is_empty() {
            return Err(failure(
                &host.borrow(),
                site,
                "E_INDEX_EMPTY",
                "indexing requires an index",
            ));
        }
        if formed.is_some()
            || written.len() != 1
            || written
                .iter()
                .any(|n| host.borrow().core.grammar().is(n, "pack_expansion"))
        {
            return Err(failure(
                &host.borrow(),
                site,
                "E_ARITY",
                "indexing expects exactly one unexpanded index",
            ));
        }
        let (at, scope) = host.borrow().syntax_nodes[site as usize];
        let child = host.borrow_mut().source_site(written[0], scope);
        let index = request(
            context,
            key,
            host,
            UseOp::Form(child, None),
            key.environment,
            uc,
            depth + 1,
        )
        .await;
        let mut s = host.borrow_mut();
        let rv = s.uses.get(receiver);
        let index = match index {
            Ok(index) => index,
            Err(error) => {
                let boundary = s.substitution.enter_token(uc.token);
                let result = s.index_failed_use(rv, error, written[0], at, scope);
                s.substitution.leave(boundary);
                return result;
            }
        };
        return s.index_formed_use(rv, index, written[0], at, scope, depth);
    }
    let (_at, _scope, rv, family, primary, outer, signature, contract) = {
        let s = host.borrow();
        let (at, scope) = s.syntax_nodes[site as usize];
        let rv = s.uses.get(receiver);
        let family = s.store.unalias(rv.term);
        let (primary, outer, signature, contract) = match *s.store.term(family) {
            Term::Family {
                symbol,
                environment,
                signature,
            } => (symbol, environment, signature, None),
            Term::FamilyView {
                family,
                formal,
                environment,
                signature,
            } => (formal, environment, signature, Some(family)),
            _ => {
                return Err(failure(
                    &s,
                    site,
                    "E_SCHEDULER_UNSUPPORTED",
                    "causal receiver needs index/builtin support",
                ));
            }
        };
        (at, scope, rv, family, primary, outer, signature, contract)
    };
    let outer_context = UseContext {
        environment: rv.environment,
        ..uc
    };
    let (binding, bc, supplied) = bind(
        context,
        key,
        host,
        signature,
        outer,
        outer_context,
        uc,
        site,
        depth,
        formed,
        false,
        term_only,
    )
    .await?;
    if matches!(binding, Binding::Pending(_)) {
        return complete(
            context, key, host, jobs, receiver, family, primary, outer, binding, bc, supplied,
            site, depth, term_only, event,
        )
        .await;
    }
    if let Some(actual) = contract {
        let mut s = host.borrow_mut();
        let Binding::Bound { arguments, .. } = &binding else {
            unreachable!()
        };
        let mut terms = s.store.pack([]);
        let mut actuals = s.uses.pack([]);
        // Completed slots are bounded by the formal signature. A captured pack
        // is forwarded as a shared value/use view, never enumerated into atoms.
        for i in 0..s.store.len(*arguments) {
            let value = s.store.element(*arguments, i).unwrap();
            let id = s.use_element(supplied, i).unwrap();
            let argument = s.uses.get(id);
            let (part_terms, part_uses) = if let Term::Pack(pack) = *s.store.term(value) {
                (pack, argument.pack.expect("captured pack uses"))
            } else {
                (s.store.pack([value]), s.uses.pack([id]))
            };
            terms = s.store.concat(terms, part_terms);
            actuals = s.uses.concat(actuals, part_uses);
        }
        let rv = s.uses.get(receiver);
        let actual = s.uses.derived(ArgumentUse { term: actual, ..rv });
        drop(s);
        let result = request(
            context,
            key,
            host,
            UseOp::ApplyFormed(actual, terms, actuals, site),
            key.environment,
            uc,
            depth + 1,
        )
        .await?;
        let contract = {
            let mut s = host.borrow_mut();
            let Entity::Formal(view) = &s.core.symbol(primary).entity else {
                unreachable!()
            };
            let syntax = view.constraint.map(|node| (node, view.constraint_scope));
            if let (Some((node, scope)), Binding::Bound { environment, .. }) = (syntax, &binding) {
                let values = s.store.bindings(*environment).to_vec();
                let local = s.store.owned_environment(outer, primary, values);
                Some((s.source_site(node, scope), local))
            } else {
                None
            }
        };
        if let Some((contract, environment)) = contract {
            let expected = term(
                context,
                key,
                host,
                Source::Reference(contract, false),
                environment,
                depth + 1,
            )
            .await
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(host.borrow().uses.get(result).evidence),
            })?;
            let actual = host.borrow().uses.get(result).term;
            let compatible = super::super::source_contract::compatible(
                context,
                key,
                host,
                actual,
                expected,
                site,
                depth + 1,
            )
            .await
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(host.borrow().uses.get(result).evidence),
            })?;
            if !compatible {
                let s = host.borrow();
                return Err(failure(
                    &s,
                    site,
                    "E_FAMILY_RESULT_SURFACE",
                    format!(
                        "selected family result does not satisfy {} contract",
                        s.core.symbol(primary).name
                    ),
                ));
            }
        }
        return Ok(result);
    }
    complete(
        context, key, host, jobs, receiver, family, primary, outer, binding, bc, supplied, site,
        depth, term_only, event,
    )
    .await
}
async fn auto_apply<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    value: UseId,
    slot: &Slot,
    site: u32,
    env: EnvironmentId,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let apply = {
        let s = host.borrow();
        matches!(slot,Slot::Fixed{domain,..}if domain.accepts(Category::Module))
            && matches!(s.store.term(s.store.unalias(s.uses.get(value).term)),Term::Family{signature,..}if s.store.signature_of(*signature).formals.iter().all(|f|matches!(f.slot,Slot::Pack|Slot::Fixed{default:Some(_),..})))
    };
    if apply {
        let (terms, empty) = {
            let mut s = host.borrow_mut();
            (s.store.pack([]), s.uses.pack([]))
        };
        request(
            context,
            key,
            host,
            UseOp::ApplyFormed(value, terms, empty, site),
            env,
            uc,
            depth,
        )
        .await
    } else {
        Ok(value)
    }
}
async fn complete<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    jobs: &Jobs<'a>,
    receiver: UseId,
    family: TermId,
    primary: SymbolId,
    outer: EnvironmentId,
    binding: Binding,
    bc: UseContext,
    supplied: UsePackId,
    site: u32,
    depth: usize,
    term_only: bool,
    event: Option<usize>,
) -> UseAnswer {
    if let Binding::Pending(ArgumentList::Pending(segments)) = &binding {
        let mut s = host.borrow_mut();
        let rv = s.uses.get(receiver);
        let mut evidence = rv.evidence;
        for i in 0..s.uses.len(supplied) {
            let id = s.use_element(supplied, i).unwrap();
            let part = s.uses.get(id).evidence;
            evidence = s.uses.join(evidence, part);
        }
        let term = s.store.intern(Term::PendingApplication {
            family,
            segments: segments.clone(),
        });
        if let Some(event) = event {
            s.report_events.formed(event, term);
        }
        return Ok(s.uses.derived(ArgumentUse {
            term,
            evidence,
            validity_evidence: evidence,
            environment: bc.environment,
            pack: None,
            family: None,
            target: None,
            ..rv
        }));
    }
    let Binding::Bound {
        arguments,
        environment: local,
    } = binding
    else {
        return Err(failure(
            &host.borrow(),
            site,
            "E_SCHEDULER_UNSUPPORTED",
            "pending causal source binding is not migrated",
        ));
    };
    let (at, scope, application, env, kind, rv) = {
        let mut s = host.borrow_mut();
        let (at, scope) = s.syntax_nodes[site as usize];
        let values = s.store.bindings(local).to_vec();
        let env = s.store.owned_environment(outer, primary, values);
        let kind = s.core.symbol(primary).kind();
        let category = super::super::super::resolve::category(kind).unwrap_or(Category::Module);
        let app = s.store.intern(Term::Application {
            family,
            arguments,
            category,
        });
        if let Some(event) = event {
            s.report_events.formed(event, app);
            s.report_events
                .completed_arguments(event, supplied, bc.environment);
            let session = &mut **s;
            let bindings = session
                .store
                .bindings(local)
                .iter()
                .filter_map(|&(formal, _)| {
                    session
                        .uses
                        .binding(bc.environment, formal)
                        .map(|id| (formal, id))
                })
                .collect();
            session.report_events.bound(event, bindings);
        }
        if s.application_environments.insert(app, env).is_none() {
            s.store.counters.retained_constructor_values += 1;
        }
        (at, scope, app, env, kind, s.uses.get(receiver))
    };
    let evidence = {
        let mut s = host.borrow_mut();
        let mut evidence = rv.evidence;
        for i in 0..s.uses.len(supplied) {
            let id = s.use_element(supplied, i).unwrap();
            let a = s.uses.get(id);
            evidence = s.uses.join(evidence, a.evidence);
        }
        evidence
    };
    if host.borrow().store.contains_dependent(application) {
        let mut s = host.borrow_mut();
        let term = s.store.intern(Term::PendingApplication {
            family,
            segments: vec![Segment::Known(arguments)],
        });
        let known = s.registered
            && matches!(
                s.core.symbol(primary).kind(),
                Kind::Module
                    | Kind::World
                    | Kind::Build
                    | Kind::Deployment
                    | Kind::Record
                    | Kind::Signature
                    | Kind::ValueType
                    | Kind::Context
                    | Kind::Enum
            )
            && s.registries
                .get(&primary)
                .is_none_or(|registry| registry.candidates().is_empty());
        s.pending_applications
            .insert(term, (application, primary, env, known));
        return Ok(s.uses.derived(ArgumentUse {
            term,
            environment: bc.environment,
            evidence,
            validity_evidence: evidence,
            member_evidence: evidence,
            shape_evidence: evidence,
            pack: None,
            family: None,
            target: None,
            ..rv
        }));
    }
    if host.borrow().core.symbol(primary).origin.node().is_none() {
        let mut s = host.borrow_mut();
        let site = s.use_site(at, scope);
        let constructor = s.uses.link(receiver);
        return Ok(s.uses.derived(ArgumentUse {
            term: application,
            site,
            evidence,
            kind_evidence: rv.kind_evidence,
            type_evidence: rv.kind_evidence,
            validity_evidence: evidence,
            member_evidence: rv.member_evidence,
            shape_evidence: evidence,
            environment: bc.environment,
            pack: None,
            family: Some(constructor),
            target: None,
        }));
    }
    if !host.borrow().registered {
        return Err(failure(
            &host.borrow(),
            site,
            "E_SCHEDULER_UNSUPPORTED",
            "concrete selection during registration is not migrated",
        ));
    }
    let selection = super::super::source_binding_task::select(
        context,
        key,
        host,
        jobs,
        application,
        primary,
        env,
        at,
        scope,
        depth,
    )
    .await;
    let (selected, bound) = match selection {
        Ok(()) => host.borrow().selected[&application],
        Err(diagnostic) => {
            let mut s = host.borrow_mut();
            return Err(s
                .retained_application_failure_use(
                    family,
                    primary,
                    arguments,
                    env,
                    bc,
                    diagnostic.clone(),
                    at,
                    scope,
                    depth,
                )
                .unwrap_or(UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(s.uses.closed()),
                }));
        }
    };
    if host.borrow().retained_selection_pending(application) {
        // Closed actuals can still have an unresolved requirement or guard.
        // Do not expose the primary body's members as a completed fallback.
        let mut s = host.borrow_mut();
        let term = s.store.intern(Term::PendingApplication {
            family,
            segments: vec![Segment::Known(arguments)],
        });
        return Ok(s.uses.derived(ArgumentUse {
            term,
            environment: bc.environment,
            evidence,
            validity_evidence: evidence,
            member_evidence: evidence,
            shape_evidence: evidence,
            pack: None,
            family: None,
            target: None,
            ..rv
        }));
    }
    let (bc, choice) = host.borrow_mut().retained_context_use(
        application,
        selected,
        bound,
        bc,
        at,
        scope,
        depth,
    )?;
    if let Some(event) = event {
        host.borrow_mut()
            .report_events
            .selected_bindings(event, bc.environment);
    }
    let member = host.borrow_mut().uses.join(rv.member_evidence, choice);
    if kind == Kind::Concept {
        if !term_only {
            host.borrow_mut().store.counters.retained_concept_requests += 1;
        }
        let cached = host
            .borrow()
            .retained_concepts
            .get(&application)
            .filter(|r| r.value.reusable && r.value.execution_complete)
            .map(|r| {
                Rc::new(ValueUse {
                    canonical: r.value.clone(),
                    dependent: [false; 6],
                })
            });
        let value = if let Some(value) = cached {
            value
        } else {
            let output = context
                .request(Key {
                    effects: false,
                    application,
                    environment: env,
                    operation: Operation::Concept,
                })
                .await;
            let Output::Value(value) = output.as_ref() else {
                unreachable!()
            };
            value.clone()
        };
        if let Some(diagnostic) = &value.failure {
            return Err(UseFailure {
                diagnostic: diagnostic.clone(),
                cause: FailureCause::Ordinary(host.borrow().uses.closed()),
            });
        }
        let mut s = host.borrow_mut();
        let closed = s.uses.closed();
        let (_, id) = s.retained_formed_use(&value, bc, env, at, scope, env, closed)?;
        return Ok(id);
    }
    if matches!(kind, Kind::NameAlias | Kind::Type)
        && host.borrow().core.symbol(selected).origin.node().is_some()
    {
        // A receiver environment can contain causal captured bindings even
        // when its aggregate decoration is closed. Consume the canonical alias
        // result through its input projection rather than dropping that context.
        let result = if term_only {
            // This result immediately leaves the use graph as a TermId. Await
            // the same canonical producer without building an unused use view.
            term(
                context,
                key,
                host,
                Source::Alias(selected, site),
                bound,
                depth + 1,
            )
            .await
            .map(|term| {
                let mut s = host.borrow_mut();
                let site = s.use_site(at, scope);
                let closed = s.uses.closed();
                s.fallback_argument(term, site, closed)
            })
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(host.borrow().uses.closed()),
            })
        } else {
            request(
                context,
                key,
                host,
                UseOp::Alias(selected, site),
                bound,
                bc,
                depth + 1,
            )
            .await
        };
        if kind == Kind::NameAlias {
            return result.map(|id| {
                let mut s = host.borrow_mut();
                let id = s.uses.decorate_argument(id, member);
                let value = s.uses.get(id);
                let term = s.store.intern(Term::Alias {
                    reference: application,
                    target: value.term,
                });
                s.uses.derived(ArgumentUse { term, ..value })
            });
        }
        let result = result.map_err(|e| UseFailure {
            cause: FailureCause::Ordinary(host.borrow().uses.closed()),
            ..e
        })?;
        let mut s = host.borrow_mut();
        let target = s.uses.get(result);
        let term = s.declared_type(application, target.term, selected);
        let closed = s.uses.closed();
        let link = s.uses.link(result);
        return Ok(s.uses.derived(ArgumentUse {
            term,
            kind_evidence: rv.kind_evidence,
            type_evidence: rv.kind_evidence,
            validity_evidence: closed,
            member_evidence: member,
            target: Some(link),
            ..target
        }));
    }
    let mut s = host.borrow_mut();
    let site = s.use_site(at, scope);
    let constructor = s.uses.link(receiver);
    let id = s.uses.derived(ArgumentUse {
        term: application,
        site,
        environment: bc.environment,
        member_evidence: member,
        evidence,
        validity_evidence: evidence,
        shape_evidence: evidence,
        kind_evidence: rv.kind_evidence,
        type_evidence: rv.kind_evidence,
        pack: None,
        family: Some(constructor),
        target: None,
        ..rv
    });
    let closed = s.uses.closed();
    if s.uses.closed_projector(receiver)
        && member == closed
        && evidence == closed
        && (0..s.uses.len(supplied)).all(|index| {
            let argument = s.use_element(supplied, index).unwrap();
            s.uses.closed_projector(argument)
        })
    {
        s.uses.certify_closed_projector(id);
    }
    Ok(id)
}

pub(super) async fn expand<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    pattern: &'a Value,
    at: &'a Value,
    scope: ScopeId,
    uc: UseContext,
    depth: usize,
) -> std::result::Result<super::super::super::expansion_uses::ExpansionUse, UseFailure> {
    let plan = host.borrow_mut().expansion_bindings_use(
        vec![pattern],
        key.environment,
        uc,
        at,
        scope,
        depth,
    )?;
    let bare = {
        let s = host.borrow();
        crate::declarations::references::spine(s.core.grammar(), pattern)
            .ok()
            .flatten()
            .is_some_and(|v| v.steps.is_empty() && v.name.is_some())
    };
    if bare && plan.terms.len() == 1 {
        return Ok(super::super::super::expansion_uses::ExpansionUse {
            terms: plan.terms[0].1,
            uses: plan.uses[0].1,
            shape: plan.shape,
        });
    }
    let length = host.borrow().store.len(plan.terms[0].1);
    let site = host.borrow_mut().source_site(pattern, scope);
    let mut elements = Vec::with_capacity(length);
    for index in 0..length {
        let (env, use_env) = {
            let mut s = host.borrow_mut();
            let bindings = plan
                .terms
                .iter()
                .map(|&(symbol, pack)| (symbol, s.store.element(pack, index).unwrap()))
                .collect();
            let env = s.store.extend_environment(key.environment, bindings);
            let bindings = plan
                .uses
                .iter()
                .map(|&(symbol, pack)| (symbol, s.use_element(pack, index).unwrap()))
                .collect();
            let use_env = s.uses.extend_environment(uc.environment, bindings);
            s.store.counters.expansion_elements += 1;
            (env, use_env)
        };
        elements.push(
            request(
                context,
                key,
                host,
                UseOp::Form(site, None),
                env,
                UseContext {
                    environment: use_env,
                    ..uc
                },
                depth + 1,
            )
            .await?,
        );
    }
    let mut s = host.borrow_mut();
    let terms = elements
        .iter()
        .map(|&id| s.uses.get(id).term)
        .collect::<Vec<_>>();
    let terms = s.store.pack(terms);
    let uses = s.uses.pack(elements);
    Ok(super::super::super::expansion_uses::ExpansionUse {
        terms,
        uses,
        shape: plan.shape,
    })
}

pub(in crate::templates::retained_selection) async fn bind<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    signature: SignatureId,
    outer: EnvironmentId,
    outer_context: UseContext,
    uc: UseContext,
    site: u32,
    depth: usize,
    formed: Option<(PackId, UsePackId)>,
    actual_origins: bool,
    term_only: bool,
) -> std::result::Result<(Binding, UseContext, UsePackId), UseFailure> {
    let (at, scope) = host.borrow().syntax_nodes[site as usize];
    let written = if formed.is_some() {
        Vec::new()
    } else {
        super::super::source_registration::written(&host.borrow(), site)
    };
    // Preserve unknown expansions as ordered symbolic segments. Check all
    // known zip lengths first, retaining their causal shape evidence.
    let mut pending_expansions = map();
    for &node in &written {
        if host.borrow().core.grammar().is(node, "pack_expansion") {
            let pattern = crate::cst::nodes(node).next().unwrap();
            let checked = host.borrow_mut().expansion_bindings_partial_use(
                vec![pattern],
                key.environment,
                uc,
                node,
                scope,
            );
            let (plan, pending) = match checked {
                Ok(value) => value,
                Err(mut error) => {
                    check_expansion_siblings(
                        context, key, host, &written, node, None, site, uc, depth, &mut error,
                    )
                    .await?;
                    return Err(error);
                }
            };
            if pending {
                pending_expansions.insert(node as *const Value as usize, plan.shape);
            }
        }
    }
    let mut expanded = map();
    if !pending_expansions.is_empty() {
        let mut result = pending::bind(
            context,
            key,
            host,
            signature,
            outer,
            outer_context,
            uc,
            site,
            depth,
            &written,
            &pending_expansions,
            &mut expanded,
            actual_origins,
            term_only,
        )
        .await;
        if let Err(error) = &mut result {
            check_expansion_siblings(
                context,
                key,
                host,
                &written,
                at,
                Some(&expanded),
                site,
                uc,
                depth,
                error,
            )
            .await?;
        }
        return result;
    }
    for &node in &written {
        if host.borrow().core.grammar().is(node, "pack_expansion") {
            let pattern = crate::cst::nodes(node).next().unwrap();
            let value = match expand(context, key, host, pattern, node, scope, uc, depth + 1).await
            {
                Ok(value) => value,
                Err(mut error) => {
                    check_expansion_siblings(
                        context,
                        key,
                        host,
                        &written,
                        node,
                        Some(&expanded),
                        site,
                        uc,
                        depth,
                        &mut error,
                    )
                    .await?;
                    return Err(error);
                }
            };
            expanded.insert(node as *const Value as usize, value);
        }
    }
    let state = if let Some((terms, pack)) = formed {
        let mut s = host.borrow_mut();
        let shape = s.uses.closed();
        s.source_binding_causal_formed(
            signature,
            super::super::super::expansion_uses::ExpansionUse {
                terms,
                uses: pack,
                shape,
            },
            outer,
            uc,
            outer_context,
            at,
            scope,
            depth,
        )
    } else {
        host.borrow_mut().source_binding_graph(
            signature,
            &written,
            &expanded,
            key.environment,
            outer,
            uc,
            outer_context,
            at,
            scope,
            depth,
            actual_origins,
        )
    };
    let state = drive(context, key, host, site, uc, depth, state, None, term_only).await?;
    finish(context, key, host, uc, depth, state).await
}

/// An unavailable expansion cannot hide an independently malformed argument.
async fn check_expansion_siblings<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    written: &[&'a Value],
    failed: &'a Value,
    completed: Option<&Map<usize, ExpansionUse>>,
    site: u32,
    uc: UseContext,
    depth: usize,
    error: &mut UseFailure,
) -> std::result::Result<(), UseFailure> {
    if !super::scalar::soft(&mut host.borrow_mut(), error, uc, site)? {
        return Ok(());
    }
    let (_, scope) = host.borrow().syntax_nodes[site as usize];
    for &sibling in written {
        if std::ptr::eq(sibling, failed)
            || completed
                .is_some_and(|values| values.contains_key(&(sibling as *const Value as usize)))
        {
            continue;
        }
        let result = if host.borrow().core.grammar().is(sibling, "pack_expansion") {
            let pattern = crate::cst::nodes(sibling).next().unwrap();
            // Shape validation is synchronous; concrete element formation
            // joins the same source producers as the ordinary expansion path.
            let plan = host.borrow_mut().expansion_bindings_partial_use(
                vec![pattern],
                key.environment,
                uc,
                sibling,
                scope,
            );
            match plan {
                Err(error) => Err(error),
                Ok((_, true)) => Ok(()),
                Ok((_, false)) => {
                    expand(context, key, host, pattern, sibling, scope, uc, depth + 1)
                        .await
                        .map(|_| ())
                }
            }
        } else {
            let child = host.borrow_mut().source_site(sibling, scope);
            request(
                context,
                key,
                host,
                UseOp::Form(child, None),
                key.environment,
                uc,
                depth + 1,
            )
            .await
            .map(|_| ())
        };
        if let Err(later) = result {
            if !super::scalar::soft(&mut host.borrow_mut(), &later, uc, site)? {
                return Err(later);
            }
            host.borrow_mut().retain_required_failure(error, &later);
        }
    }
    Ok(())
}

async fn drive<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    site: u32,
    uc: UseContext,
    depth: usize,
    mut state: crate::templates::source_binding::SourceBindingState<'a>,
    stop: Option<usize>,
    term_only: bool,
) -> std::result::Result<crate::templates::source_binding::SourceBindingState<'a>, UseFailure> {
    loop {
        if stop.is_some_and(|n| host.borrow().source_binding_prefix_ready(&state, n)) {
            break;
        }
        let slot = host.borrow().source_binding_slot(&state);
        if let Some((formal, environment)) = slot {
            let slot = super::super::source_signature::slot(
                context,
                Key { environment, ..key },
                host,
                formal,
                site,
                depth + 1,
            )
            .await
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(host.borrow().uses.closed()),
            })?;
            host.borrow_mut()
                .source_binding_supply_slot(&mut state, formal, slot);
        }
        let next = host.borrow().source_binding_request(&mut state);
        let mut pending_pack = false;
        if let Some(next) = next {
            let (node, scope, slot, env, context_use, formal) = match next {
                BindingRequest::Written { node, scope, slot } => {
                    host.borrow_mut().store.counters.retained_argument_values += 1;
                    pending_pack = slot == Slot::Pack;
                    (node, scope, slot, key.environment, uc, None)
                }
                BindingRequest::Default(d) => {
                    host.borrow_mut().store.counters.retained_default_values += 1;
                    (
                        d.node,
                        d.scope,
                        d.slot,
                        d.environment,
                        d.context,
                        Some(d.formal),
                    )
                }
            };
            let node_site = host.borrow_mut().source_site(node, scope);
            let expected = host.borrow_mut().retained_value_slot(&slot).flatten();
            let named_reference = term_only && formal.is_none() && {
                let s = host.borrow();
                crate::declarations::references::spine(s.core.grammar(), node)
                    .ok()
                    .flatten()
                    .is_some_and(|view| view.name.is_some())
            };
            let value = if named_reference {
                term(context, key, host, Source::Reference(node_site, false), env, depth + 1).await
                    .map_err(|diagnostic| UseFailure { diagnostic, cause: FailureCause::Ordinary(host.borrow().uses.closed()) })
                    .and_then(|term| {
                        let mut s = host.borrow_mut();
                        if matches!(&slot, Slot::Fixed { domain, .. } if *domain == Domain::only(Category::Value)) {
                            let actual = s.store.unalias(term);
                            if matches!(s.store.term(actual), Term::Bound { symbol, .. } | Term::Nominal { symbol, .. } if s.core.symbol(*symbol).kind() == Kind::Value) {
                                return Err(failure(&s, node_site, "E_CONSTANT_RUNTIME", "runtime value is not a compile-time constant"));
                            }
                        }
                        let site = s.use_site(node, scope);
                        let closed = s.uses.closed();
                        Ok(s.fallback_argument(term, site, closed))
                    })
            } else {
                request(
                    context,
                    key,
                    host,
                    if matches!(&slot, Slot::Fixed {domain, ..} if *domain != Domain::only(Category::Value)) { UseOp::TypeReference(node_site) } else { UseOp::Form(node_site, expected) },
                    env,
                    context_use,
                    depth + 1,
                )
                .await
            };
            let value = match value {
                Ok(value) => {
                    auto_apply(
                        context,
                        key,
                        host,
                        value,
                        &slot,
                        node_site,
                        env,
                        context_use,
                        depth + 1,
                    )
                    .await
                }
                Err(e) => Err(e),
            };
            let mut s = host.borrow_mut();
            match value {
                Ok(argument) => {
                    let value = s.store.unalias(s.uses.get(argument).term);
                    if let Some(formal) = formal {
                        s.source_binding_supply_default(&mut state, formal, (value, argument));
                    } else {
                        s.source_binding_supply_written(&mut state, node, (value, argument));
                    }
                }
                Err(mut e) => {
                    if pending_pack {
                        e.diagnostic.code = super::super::super::rules::pack_element_error_code(
                            e.diagnostic.code,
                            &e.diagnostic.message,
                        );
                    }
                    s.source_binding_fail(&mut state, node, scope, e);
                    pending_pack = false;
                }
            }
            if pending_pack {
                continue;
            }
        }
        let admission = host.borrow_mut().source_binding_admission(&state);
        if let Some((slot, argument, at, scope)) = admission {
            let pair = {
                let mut s = host.borrow_mut();
                let actual = s.uses.get(argument).term;
                super::super::source_contract::admission_pair(&mut s, &slot, actual)
            };
            if let Some((actual, expected)) = pair {
                let site = host.borrow_mut().source_site(at, scope);
                if let Err(diagnostic) = super::super::source_contract::compatible(
                    context,
                    key,
                    host,
                    actual,
                    expected,
                    site,
                    depth + 1,
                )
                .await
                {
                    let mut s = host.borrow_mut();
                    let value = s.uses.get(argument);
                    let evidence = super::super::super::rules::admission_failure_facet(
                        diagnostic.code,
                        s.admission_context(&slot),
                    )
                    .project(&value);
                    s.source_binding_fail(
                        &mut state,
                        at,
                        scope,
                        UseFailure {
                            diagnostic,
                            cause: FailureCause::Ordinary(evidence),
                        },
                    );
                }
            }
        }
        let boundary = host.borrow_mut().substitution.enter_token(uc.token);
        let done = host.borrow_mut().source_binding_step(&mut state);
        host.borrow_mut().substitution.leave(boundary);
        if done {
            break;
        }
    }
    Ok(state)
}

async fn finish<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    uc: UseContext,
    depth: usize,
    mut state: crate::templates::source_binding::SourceBindingState<'a>,
) -> std::result::Result<(Binding, UseContext, UsePackId), UseFailure> {
    let boundary = host.borrow_mut().substitution.enter_token(uc.token);
    let recovery = host.borrow_mut().source_binding_recovery_requests(&state);
    host.borrow_mut().substitution.leave(boundary);
    let recovery = recovery?;
    for (node, scope, slot) in recovery {
        let site = host.borrow_mut().source_site(node, scope);
        let expected = slot
            .as_ref()
            .and_then(|s| host.borrow_mut().retained_value_slot(s))
            .flatten();
        let result = request(
            context,
            key,
            host,
            UseOp::Form(site, expected),
            key.environment,
            uc,
            depth + 1,
        )
        .await;
        let result = match (result, slot) {
            (Ok(id), Some(slot)) => {
                auto_apply(
                    context,
                    key,
                    host,
                    id,
                    &slot,
                    site,
                    key.environment,
                    uc,
                    depth + 1,
                )
                .await
            }
            (r, _) => r,
        };
        let mut s = host.borrow_mut();
        match result {
            Ok(id) => {
                let term = s.uses.get(id).term;
                s.source_binding_supply_written(&mut state, node, (term, id));
            }
            Err(error) => s.source_binding_recovery_failure(&mut state, node, error),
        }
    }
    let boundary = host.borrow_mut().substitution.enter_token(uc.token);
    let result = host.borrow_mut().source_binding_finish(state);
    host.borrow_mut().substitution.leave(boundary);
    result
}
