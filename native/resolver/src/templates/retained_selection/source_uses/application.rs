//! Causal arguments drive the same resumable binder and selection dependency.
use super::super::super::source_binding::BindingRequest;
use super::super::super::uses::UsePackId;
use super::*;
use crate::intern::map;

pub(super) async fn apply<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    jobs: &Jobs<'a>,
    receiver: UseId,
    site: u32,
    uc: UseContext,
    depth: usize,
    formed: Option<UsePackId>,
) -> UseAnswer {
    let builtin = {
        let s = host.borrow();
        match *s.store.term(s.store.unalias(s.uses.get(receiver).term)) {
            Term::PackBuiltin(b) => Some(b),
            _ => None,
        }
    };
    if let Some(builtin) = builtin {
        let (at, scope) = host.borrow().syntax_nodes[site as usize];
        let written = super::super::source_registration::written(&host.borrow(), site);
        let mut segments = Vec::new();
        for node in written {
            let segment = if host.borrow().core.grammar().is(node, "pack_expansion") {
                let pattern = crate::cst::nodes(node).next().unwrap();
                expand(context, key, host, pattern, node, scope, uc, depth + 1).await?
            } else {
                let child = host.borrow_mut().source_site(node, scope);
                let id = request(
                    context,
                    key,
                    host,
                    UseOp::Form(child, None),
                    key.environment,
                    uc,
                    depth + 1,
                )
                .await?;
                let mut s = host.borrow_mut();
                let term = s.uses.get(id).term;
                let terms = s.store.pack([term]);
                let uses = s.uses.pack([id]);
                super::super::super::expansion_uses::ExpansionUse {
                    terms,
                    uses,
                    shape: s.uses.closed(),
                }
            };
            segments.push(segment);
        }
        return host
            .borrow_mut()
            .pack_builtin_formed_use(builtin, &segments, at, scope, depth);
    }
    let is_family = {
        let s = host.borrow();
        matches!(
            s.store.term(s.store.unalias(s.uses.get(receiver).term)),
            Term::Family { .. } | Term::FamilyView { .. }
        )
    };
    if !is_family {
        let written = super::super::source_registration::written(&host.borrow(), site);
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
        .await?;
        let mut s = host.borrow_mut();
        let rv = s.uses.get(receiver);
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
            } => {
                if matches!(&s.core.symbol(formal).entity,Entity::Formal(view) if view.constraint.is_some())
                {
                    return Err(failure(
                        &s,
                        site,
                        "E_SCHEDULER_UNSUPPORTED",
                        "family result constraints are not migrated",
                    ));
                }
                (formal, environment, signature, Some(family))
            }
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
    )
    .await?;
    if let Some(actual) = contract {
        let mut s = host.borrow_mut();
        let supplied_values: Vec<_> = (0..s.uses.len(supplied))
            .map(|i| s.use_element(supplied, i).unwrap())
            .collect();
        let mut values = Vec::new();
        for id in supplied_values {
            let a = s.uses.get(id);
            if let Some(pack) = a.pack {
                for i in 0..s.uses.len(pack) {
                    values.push(s.use_element(pack, i).unwrap());
                }
            } else {
                values.push(id);
            }
        }
        let actuals = s.uses.pack(values);
        let rv = s.uses.get(receiver);
        let actual = s.uses.derived(ArgumentUse { term: actual, ..rv });
        drop(s);
        return request(
            context,
            key,
            host,
            UseOp::ApplyFormed(actual, actuals, site),
            key.environment,
            uc,
            depth + 1,
        )
        .await;
    }
    complete(
        context, key, host, jobs, receiver, family, primary, outer, binding, bc, supplied, site,
        depth,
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
        let empty = host.borrow_mut().uses.pack([]);
        request(
            context,
            key,
            host,
            UseOp::ApplyFormed(value, empty, site),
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
) -> UseAnswer {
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
        s.application_environments.insert(app, env);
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
                    evidence: s.uses.closed(),
                }));
        }
    };
    let (bc, choice) = host.borrow_mut().retained_context_use(
        application,
        selected,
        bound,
        bc,
        at,
        scope,
        depth,
    )?;
    let member = host.borrow_mut().uses.join(rv.member_evidence, choice);
    if kind == Kind::Concept {
        let output = context
            .request(Key {
                application,
                environment: env,
                operation: Operation::Concept,
            })
            .await;
        let Output::Value(value) = output.as_ref() else {
            unreachable!()
        };
        if let Some(diagnostic) = &value.failure {
            return Err(UseFailure {
                diagnostic: diagnostic.clone(),
                evidence: host.borrow().uses.closed(),
            });
        }
        let mut s = host.borrow_mut();
        let closed = s.uses.closed();
        let (_, id) = s.retained_formed_use(value, bc, env, at, scope, env, closed)?;
        return Ok(id);
    }
    if matches!(kind, Kind::NameAlias | Kind::Type)
        && host.borrow().core.symbol(selected).origin.node().is_some()
    {
        let result = request(
            context,
            key,
            host,
            UseOp::Alias(selected, site),
            bound,
            bc,
            depth + 1,
        )
        .await;
        if kind == Kind::NameAlias {
            return result.map(|id| host.borrow_mut().uses.decorate_argument(id, member));
        }
        let result = result.map_err(|e| UseFailure {
            evidence: host.borrow().uses.closed(),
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
    Ok(s.uses.derived(ArgumentUse {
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
    }))
}

async fn expand<'run, 'a: 'run>(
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
    formed: Option<UsePackId>,
) -> std::result::Result<(Binding, UseContext, UsePackId), UseFailure> {
    let (at, scope) = host.borrow().syntax_nodes[site as usize];
    let written = if formed.is_some() {
        Vec::new()
    } else {
        super::super::source_registration::written(&host.borrow(), site)
    };
    let mut expanded = map();
    for &node in &written {
        if host.borrow().core.grammar().is(node, "pack_expansion") {
            let pattern = crate::cst::nodes(node).next().unwrap();
            let value = expand(context, key, host, pattern, node, scope, uc, depth + 1).await?;
            expanded.insert(node as *const Value as usize, value);
        }
    }
    let mut state = if let Some(pack) = formed {
        let mut s = host.borrow_mut();
        let values: Vec<_> = (0..s.uses.len(pack))
            .map(|i| {
                let id = s.use_element(pack, i).unwrap();
                s.uses.get(id).term
            })
            .collect();
        let terms = s.store.pack(values);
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
        )
    };
    loop {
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
                evidence: host.borrow().uses.closed(),
            })?;
            host.borrow_mut()
                .source_binding_supply_slot(&mut state, formal, slot);
        }
        let next = host.borrow().source_binding_request(&mut state);
        let mut pending_pack = false;
        if let Some(next) = next {
            let (node, scope, slot, env, context_use, formal) = match next {
                BindingRequest::Written { node, scope, slot } => {
                    pending_pack = slot == Slot::Pack;
                    (node, scope, slot, key.environment, uc, None)
                }
                BindingRequest::Default(d) => (
                    d.node,
                    d.scope,
                    d.slot,
                    d.environment,
                    d.context,
                    Some(d.formal),
                ),
            };
            let node_site = host.borrow_mut().source_site(node, scope);
            let expected = host.borrow_mut().retained_value_slot(&slot).flatten();
            let value = request(
                context,
                key,
                host,
                UseOp::Form(node_site, expected),
                env,
                context_use,
                depth + 1,
            )
            .await;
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
                Err(e) => {
                    s.source_binding_fail(&mut state, node, scope, e);
                    pending_pack = false;
                }
            }
            if pending_pack {
                continue;
            }
        }
        let boundary = host.borrow_mut().substitution.enter_token(uc.token);
        let done = host.borrow_mut().source_binding_step(&mut state);
        host.borrow_mut().substitution.leave(boundary);
        if done {
            break;
        }
    }
    let recovery = host.borrow_mut().source_binding_recovery_requests(&state)?;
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
