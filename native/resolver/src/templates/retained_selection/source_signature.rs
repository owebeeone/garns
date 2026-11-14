//! Signature and slot dependencies for source nodes. Only structural signature
//! assembly stays synchronous; constraints/defaults/family contracts are graph
//! requests. The signature cache is shared with existing consumers.
use super::source_task::{Source, request, term};
use super::*;
use crate::cst::descendant_tokens;
use crate::declarations::kinds::ParameterKind;
use crate::declarations::model::{Entity, FormalRole};

pub(super) async fn signature<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    symbol: SymbolId,
    site: u32,
    depth: usize,
) -> Answer<SignatureId> {
    // Session memoization is safe only for successfully completed signatures;
    // the scheduler owns in-flight dependency and cycle state.
    if let Some(value) = host.borrow().signatures.get(&(symbol, key.environment)) {
        return Ok(*value);
    }
    let (at, scope, formals) = {
        let session = host.borrow();
        let (at, scope) = session.syntax_nodes[site as usize];
        (at, scope, session.core.symbol(symbol).formals.clone())
    };
    let mut result = Vec::with_capacity(formals.len());
    for formal in formals {
        let slot = slot_impl(context, key, host, formal, site, depth + 1, true).await?;
        let (default, prefix, role, constraint) = {
            let session = host.borrow();
            let Entity::Formal(view) = &session.core.symbol(formal).entity else {
                unreachable!()
            };
            (
                view.default,
                view.constraint_scope,
                view.role,
                view.constraint,
            )
        };
        let spelling = constraint.map(|node| {
            host.borrow_mut().store.constraint_spelling(
                descendant_tokens(node)
                    .map(|token| (token.kind, token.text.clone()))
                    .collect(),
            )
        });
        let slot = match slot {
            Slot::Fixed {
                domain,
                constraint,
                family,
                ..
            } => {
                let default = if let Some(node) = default {
                    // Preserve canonical module-default validation (including
                    // signature cycles). Unavailable reference defaults
                    // defer to the binder, which owns the caller's effect mode.
                    let module_default = if role == FormalRole::Module {
                        let site = host.borrow_mut().source_site(node, prefix);
                        match term(
                            context,
                            key,
                            host,
                            Source::Reference(site, false),
                            key.environment,
                            depth + 1,
                        )
                        .await
                        {
                            Ok(value) => Some(value),
                            Err(error) if error.code == "E_SCHEDULER_UNSUPPORTED" => None,
                            Err(error) => {
                                return Err(error);
                            }
                        }
                    } else {
                        None
                    };
                    Some(if role == FormalRole::Tagged(ParameterKind::Value) {
                        host.borrow_mut()
                            .defer_constant(node, prefix, key.environment)
                    } else if role == FormalRole::Tagged(ParameterKind::Component)
                        || role == FormalRole::Module && module_default.is_none()
                    {
                        // A signature records that a default exists; only the
                        // binder may demand its value in the caller's effect mode.
                        let mut s = host.borrow_mut();
                        let Some(reference) =
                            crate::declarations::references::spine(s.core.grammar(), node)
                                .ok()
                                .flatten()
                        else {
                            return Err(s.diagnostic(
                                Failure::new(
                                    "E_SCHEDULER_UNSUPPORTED",
                                    "module or component default must be an authored reference",
                                ),
                                node,
                                prefix,
                            ));
                        };
                        let steps = reference.steps.len() as u32;
                        let template = s.store.intern(Term::Variable {
                            symbol: formal,
                            domain,
                        });
                        let syntax = s.source_site(node, prefix);
                        s.store.intern(Term::PendingReference {
                            syntax,
                            steps,
                            template,
                        })
                    } else if let Some(value) = module_default {
                        value
                    } else {
                        let site = host.borrow_mut().source_site(node, prefix);
                        term(
                            context,
                            key,
                            host,
                            Source::TypeReference(site),
                            key.environment,
                            depth + 1,
                        )
                        .await?
                    })
                } else {
                    None
                };
                Slot::Fixed {
                    domain,
                    constraint,
                    default,
                    family,
                }
            }
            Slot::Pack => Slot::Pack,
        };
        result.push(Formal {
            symbol: formal,
            slot,
            constraint_spelling: spelling,
        });
    }
    let mut session = host.borrow_mut();
    let signature = Signature { formals: result };
    signature
        .validate()
        .map_err(|error| session.diagnostic(error, at, scope))?;
    let signature = session.store.signature(signature);
    session
        .signatures
        .insert((symbol, key.environment), signature);
    session.store.counters.retained_signature_nodes += 1;
    Ok(signature)
}

pub(super) async fn slot<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    formal: SymbolId,
    site: u32,
    depth: usize,
) -> Answer<Slot> {
    slot_impl(context, key, host, formal, site, depth, false).await
}

async fn slot_impl<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    formal: SymbolId,
    site: u32,
    depth: usize,
    defer_effects: bool,
) -> Answer<Slot> {
    let (role, constraint, scope) = {
        let session = host.borrow();
        let Entity::Formal(view) = &session.core.symbol(formal).entity else {
            unreachable!()
        };
        (view.role, view.constraint, view.constraint_scope)
    };
    if role == FormalRole::Pack {
        return Ok(Slot::Pack);
    }
    let constraint = if let Some(node) = constraint {
        let site = host.borrow_mut().source_site(node, scope);
        let value = term(context, key, host, Source::TypeReference(site), key.environment, depth + 1).await;
        Some(match value {
            Ok(term) => term,
            Err(error) if defer_effects && error.code == "E_SCHEDULER_UNSUPPORTED" => {
                let mut s = host.borrow_mut();
                let Some(reference) = crate::declarations::references::spine(s.core.grammar(), node).ok().flatten() else { return Err(error); };
                let steps = reference.steps.len() as u32;
                let template = s.store.intern(Term::Variable {symbol: formal, domain: super::super::resolve::domain(role)});
                s.store.intern(Term::PendingReference {syntax: site, steps, template})
            }
            Err(error) => return Err(error),
        })
    } else { None };
    let family = if matches!(role, FormalRole::Family { .. }) {
        let output = request(
            context,
            key,
            host,
            Source::Signature(formal, site),
            key.environment,
            depth + 1,
        )
        .await?;
        let Output::Signature(result) = output.as_ref() else {
            unreachable!()
        };
        Some(result.clone()?)
    } else {
        None
    };
    Ok(Slot::Fixed {
        domain: super::super::resolve::domain(role),
        constraint,
        default: None,
        family,
    })
}
