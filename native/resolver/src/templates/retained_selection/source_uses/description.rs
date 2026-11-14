//! Noncomputing validity is a graph operation distinct from value formation.
//! Only immediate operand descriptions enter the shared values policy.
use super::super::super::retained_value_operator::{
    OperatorOperand, OperatorSyntax, validate_operator,
};
use super::*;
use crate::cst::{child_tokens, nodes};
use crate::templates::reference_uses::FailureCause;
use garns_values::validity::{Description, Leaf, ValidType};
use garns_values::{Dependence, ErrorCode, EvalError};

pub(super) type Answer = std::result::Result<Description, UseFailure>;

pub(super) async fn request_description<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> Answer {
    let output = super::super::source_task::request(
        context,
        key,
        host,
        Source::Causal(Demand {
            operation: UseOp::Describe(site),
            context: uc,
        }),
        key.environment,
        depth,
    )
    .await
    .map_err(|diagnostic| UseFailure {
        diagnostic,
        cause: FailureCause::Ordinary(host.borrow().uses.closed()),
    })?;
    let Output::Description(result) = output.as_ref() else {
        unreachable!()
    };
    result.clone()
}

pub(in crate::templates::retained_selection) async fn run<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> Answer {
    let (at, scope, rule, child, reference) = {
        let s = host.borrow();
        let (at, scope) = s.syntax_nodes[site as usize];
        (
            at,
            scope,
            s.core.grammar().rule(at),
            s.retained_scalar_child(at),
            spine(s.core.grammar(), at).ok().flatten().is_some(),
        )
    };
    if let Some(child) = child {
        let site = host.borrow_mut().source_site(child, scope);
        return request_description(context, key, host, site, uc, depth + 1).await;
    }
    if reference
        || matches!(
            rule,
            "number" | "string" | "true" | "false" | "prefix_optional" | "optional_generic"
        )
    {
        let operation = if reference {
            UseOp::Reference(site)
        } else {
            UseOp::Form(site, None)
        };
        let id = request(
            context,
            key,
            host,
            operation,
            key.environment,
            uc,
            depth + 1,
        )
        .await?;
        return describe_use(context, key, host, id, site, uc, depth + 1).await;
    }
    let mut parts: Vec<_> = nodes(at).collect();
    let boolean = matches!(
        rule,
        "boolean_sequence" | "argument_boolean" | "plain_and" | "open_and" | "plain_or" | "open_or"
    );
    if matches!(rule, "boolean_sequence" | "argument_boolean") {
        parts = parts.into_iter().step_by(2).collect();
    }

    let mut operands = Vec::new();
    for &part in &parts {
        let child = host.borrow_mut().source_site(part, scope);
        let result = request_description(context, key, host, child, uc, depth + 1).await;
        if let Err(error) = &result {
            if !super::scalar::soft(&mut host.borrow_mut(), error, uc, site)? {
                return result;
            }
        }
        operands.push(result);
    }
    if boolean {
        return combine(
            &mut host.borrow_mut(),
            site,
            uc,
            OperatorSyntax::Boolean { operands: &parts },
            &operands,
        );
    }
    if rule == "list_literal" {
        return combine(
            &mut host.borrow_mut(),
            site,
            uc,
            OperatorSyntax::List,
            &operands,
        );
    }
    if matches!(rule, "negate" | "not_expr") && parts.len() == 1 {
        return combine(
            &mut host.borrow_mut(),
            site,
            uc,
            OperatorSyntax::Unary { operand: parts[0] },
            &operands,
        );
    }
    if matches!(rule, "sum" | "product" | "comparison") && parts.len() >= 2 {
        let mut left = operands[0].clone();
        let mut comparison = None;
        for (index, token) in child_tokens(at).enumerate() {
            let result = combine(
                &mut host.borrow_mut(),
                site,
                uc,
                OperatorSyntax::Binary {
                    left: parts[index],
                    token,
                    right: parts[index + 1],
                },
                &[left, operands[index + 1].clone()],
            );
            if rule == "comparison" {
                comparison = Some(match (comparison, result) {
                    (Some(Err(error)), _) | (_, Err(error)) => Err(error),
                    (_, Ok(value)) => Ok(value),
                });
                left = operands[index + 1].clone();
            } else {
                left = result;
            }
        }
        return comparison.unwrap_or(left);
    }
    Err(failure(
        &host.borrow(),
        site,
        "E_SCHEDULER_UNSUPPORTED",
        format!("source validity form {rule} is not migrated"),
    ))
}

pub(super) async fn describe_use<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    id: UseId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> Answer {
    let value = host.borrow().uses.get(id);
    let synthetic = host.borrow_mut().synthetic_reference_type(value.term);
    let (known, mut pending, declared) = {
        let mut s = host.borrow_mut();
        let (at, scope) = s.syntax_nodes[site as usize];
        let known = s
            .constant_value(value.term)
            .map(|v| ValidType::constant(v.type_identity()))
            .or_else(|| {
                let Term::PendingValue { syntax, .. } = *s.store.term(value.term) else {
                    return None;
                };
                let (node, scope) = s.syntax_nodes[syntax as usize];
                let reference = spine(s.core.grammar(), node).ok().flatten()?;
                let symbol = s.core.lookup(reference.name?, scope)?;
                (s.core.intrinsic("pack_length") == Some(symbol)).then_some(ValidType::INTEGER)
            });
        let pending = s.store.contains_dependent(value.term);
        let declared = if known.is_none() && !pending {
            s.application_context(value.term, at, scope)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(s.uses.closed()),
                })?
                .and_then(|(symbol, environment)| {
                    let v = s.core.symbol(symbol);
                    (matches!(v.kind(), Kind::Field | Kind::Value))
                        .then(|| {
                            v.declaration()
                                .and_then(|d| d.declared_type)
                                .map(|node| (node, v.members().unwrap_or(scope), environment))
                        })
                        .flatten()
                })
        } else {
            None
        };
        (known, pending, declared)
    };
    let mut type_evidence = value.type_evidence;
    let ty = if let Some(known) = known {
        known
    } else if let Some(term) = synthetic {
        let mut s = host.borrow_mut();
        pending = s.store.contains_dependent(term);
        s.observe_condition_source(
            super::super::definition_condition::ConditionSourceKind::DeclaredType,
            site,
            key.environment,
            value.term,
            Some(term),
        );
        if pending {
            ValidType::UNKNOWN
        } else {
            s.constant_type(term).map_or(
                ValidType {
                    lists: 0,
                    leaf: Some(Leaf::Entity(term.0)),
                },
                ValidType::constant,
            )
        }
    } else if pending {
        ValidType::UNKNOWN
    } else if let Some((node, scope, environment)) = declared {
        let reference_site = site;
        let site = host.borrow_mut().source_site(node, scope);
        let ty = request(
            context,
            key,
            host,
            UseOp::TypeReference(site),
            environment,
            UseContext {
                environment: value.environment,
                ..uc
            },
            depth + 1,
        )
        .await
        .map_err(|error| UseFailure {
            cause: FailureCause::Ordinary(host.borrow().uses.closed()),
            ..error
        })?;
        let mut s = host.borrow_mut();
        let ty = s.uses.get(ty);
        s.observe_condition_source(
            super::super::definition_condition::ConditionSourceKind::DeclaredType,
            reference_site,
            key.environment,
            value.term,
            Some(ty.term),
        );
        pending = s.store.contains_dependent(ty.term);
        type_evidence = s.uses.join(value.kind_evidence, ty.evidence);
        if pending {
            ValidType::UNKNOWN
        } else {
            s.constant_type(ty.term).map_or(
                ValidType {
                    lists: 0,
                    leaf: Some(Leaf::Entity(ty.term.0)),
                },
                ValidType::constant,
            )
        }
    } else {
        type_evidence = value.kind_evidence;
        ValidType {
            lists: 0,
            leaf: Some(Leaf::Entity(value.term.0)),
        }
    };
    let mut s = host.borrow_mut();
    let s = &mut **s;
    let dependent = if s
        .uses
        .contains(type_evidence, uc.token, &mut s.store)
        .map_err(|error| failure(&s, site, error.code, error.message))?
    {
        [uc.token.index()].into_iter().collect()
    } else {
        Dependence::new()
    };
    Ok(Description {
        ty,
        dependent,
        pending,
        type_proof: Some(type_evidence.proof()),
        validity_proof: Some(value.validity_evidence.proof()),
    })
}

fn combine(
    s: &mut Session<'_>,
    site: u32,
    uc: UseContext,
    syntax: OperatorSyntax<'_>,
    inputs: &[Answer],
) -> Answer {
    let (at, scope) = s.syntax_nodes[site as usize];
    let mut operands = Vec::new();
    for (index, input) in inputs.iter().enumerate() {
        let description = match input {
            Ok(value) => Ok(value.clone()),
            Err(error) => {
                let soft = super::scalar::soft(s, error, uc, site)?;
                let mut value = EvalError::new(
                    if error.diagnostic.code.contains("UNSUPPORTED") {
                        ErrorCode::Unsupported
                    } else {
                        ErrorCode::Runtime
                    },
                    error.diagnostic.message.clone(),
                );
                value.cause = Some(index as u32);
                value.proof = Some(
                    s.failure_evidence(error.cause, uc.token)
                        .map_err(|e| failure(s, site, e.code, e.message))?
                        .proof(),
                );
                value.dependent = Some(if soft {
                    [uc.token.index()].into_iter().collect()
                } else {
                    Dependence::new()
                });
                Err(value)
            }
        };
        operands.push(OperatorOperand {
            value: Err(EvalError::new(
                ErrorCode::Runtime,
                "validity does not compute",
            )),
            description,
            dependent: Dependence::new(),
            value_proof: None,
        });
    }
    let mut uses = std::mem::take(&mut s.uses);
    let result = validate_operator(s.core.parser(), at, syntax, &operands, |a, b| {
        match (a, b) {
            (Some(a), Some(b)) => Some(
                uses.join(
                    super::super::super::uses::EvidenceId::from_proof(a),
                    super::super::super::uses::EvidenceId::from_proof(b),
                )
                .proof(),
            ),
            (a, b) => a.or(b),
        }
    });
    s.uses = uses;
    let (result, work) =
        result.map_err(|error| failure(s, site, error.code.diagnostic(), error.message))?;
    s.store.counters.validity_nodes += work.validity_nodes;
    result.map_err(|error| {
        if let Some(index) = error.cause
            && let Err(original) = &inputs[index as usize]
        {
            let mut retained = original.clone();
            for input in inputs {
                if let Err(later) = input {
                    s.retain_required_failure(&mut retained, later);
                }
            }
            return retained;
        }
        let evidence = error
            .proof
            .map(super::super::super::uses::EvidenceId::from_proof)
            .unwrap_or(s.uses.closed());
        let mut diagnostic = s.diagnostic(
            Failure::new(error.code.diagnostic(), error.message),
            at,
            scope,
        );
        if let Some(origin) = error.origin {
            diagnostic.line = origin.line;
            diagnostic.column = origin.column;
        }
        UseFailure {
            diagnostic,
            cause: FailureCause::Ordinary(evidence),
        }
    })
}
