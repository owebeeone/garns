//! Immediate causal scalar operands feed the existing bounded value operator.
use super::super::super::retained_value_operator::{
    OperatorOperand, OperatorSyntax, combine_operator,
};
use super::super::super::uses::EvidenceId;
use super::*;
use crate::cst::{child_tokens, nodes};
use crate::templates::reference_uses::FailureCause;
use garns_values::validity::{Description, ValidType};
use garns_values::{Constant, Dependence, ErrorCode, EvalError};

fn contains(
    s: &mut Session<'_>,
    evidence: EvidenceId,
    uc: UseContext,
    site: u32,
) -> std::result::Result<bool, UseFailure> {
    s.uses
        .contains(evidence, uc.token, &mut s.store)
        .map_err(|e| failure(s, site, e.code, e.message))
}
pub(super) fn soft(
    s: &mut Session<'_>,
    e: &UseFailure,
    uc: UseContext,
    site: u32,
) -> std::result::Result<bool, UseFailure> {
    if !super::super::super::rules::permits_rejection(e.diagnostic.code) {
        return Ok(false);
    }
    s.failure_can_reject(e.diagnostic.code, e.cause, uc.token)
        .map_err(|error| failure(s, site, error.code, error.message))
}
pub(super) async fn evaluate<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    _jobs: &Jobs<'a>,
    site: u32,
    uc: UseContext,
    expected: Option<ConstantType>,
    depth: usize,
) -> UseAnswer {
    let (at, scope, rule, child) = {
        let s = host.borrow();
        let (at, scope) = s.syntax_nodes[site as usize];
        (
            at,
            scope,
            s.core.grammar().rule(at),
            s.retained_scalar_child(at),
        )
    };
    if rule == "structural_type" || (rule == "object_literal" && nodes(at).next().is_none()) {
        return super::structural::resolve(context, key, host, site, uc, depth).await;
    }
    if rule == "null" {
        return Err(failure(
            &host.borrow(),
            site,
            "E_CONSTANT_UNSUPPORTED",
            "unsupported constant expression null",
        ));
    }
    if matches!(rule, "prefix_optional" | "optional_generic") {
        let operands: Vec<_> = if rule == "optional_generic" {
            host.borrow()
                .core
                .grammar()
                .first(at, "bracket_arguments")
                .map(|arguments| nodes(arguments).collect())
                .unwrap_or_default()
        } else {
            nodes(at).collect()
        };
        let optional = host
            .borrow()
            .core
            .lookup("optional", scope)
            .ok_or_else(|| {
                failure(
                    &host.borrow(),
                    site,
                    "E_INTERNAL",
                    "optional builtin is unavailable",
                )
            })?;
        let receiver = request(
            context,
            key,
            host,
            UseOp::Symbol(optional, site),
            key.environment,
            uc,
            depth + 1,
        )
        .await?;
        let mut arguments = Vec::with_capacity(operands.len());
        for operand in operands {
            let child = host.borrow_mut().source_site(operand, scope);
            arguments.push(
                request(
                    context,
                    key,
                    host,
                    UseOp::Form(child, None),
                    key.environment,
                    uc,
                    depth + 1,
                )
                .await?,
            );
        }
        let (terms, uses) = {
            let mut s = host.borrow_mut();
            let terms: Vec<_> = arguments.iter().map(|&id| s.uses.get(id).term).collect();
            let terms = s.store.pack(terms);
            let uses = s.uses.pack(arguments);
            (terms, uses)
        };
        return request(
            context,
            key,
            host,
            UseOp::ApplyFormed(receiver, terms, uses, site),
            key.environment,
            uc,
            depth + 1,
        )
        .await;
    }
    if let Some(node) = child {
        let child = host.borrow_mut().source_site(node, scope);
        return request(
            context,
            key,
            host,
            UseOp::Form(child, expected),
            key.environment,
            uc,
            depth + 1,
        )
        .await;
    }
    if matches!(
        rule,
        "boolean_sequence" | "argument_boolean" | "plain_and" | "open_and" | "plain_or" | "open_or"
    ) {
        let parts: Vec<_> = nodes(at).collect();
        let mut operands = Vec::new();
        let mut operators = Vec::new();
        if matches!(rule, "boolean_sequence" | "argument_boolean") {
            for (index, &part) in parts.iter().enumerate() {
                if index % 2 == 0 {
                    operands.push(part);
                } else {
                    operators.push(match crate::cst::first_text(part) {
                        Some("and") => {
                            super::super::super::retained_expression_plan::BooleanOp::And
                        }
                        Some("or") => super::super::super::retained_expression_plan::BooleanOp::Or,
                        Some("implies") => {
                            super::super::super::retained_expression_plan::BooleanOp::Implies
                        }
                        _ => {
                            return Err(failure(
                                &host.borrow(),
                                site,
                                "E_CONSTANT_UNSUPPORTED",
                                "unsupported Boolean operator",
                            ));
                        }
                    });
                }
            }
        } else {
            operands = parts;
            let op = if matches!(rule, "plain_and" | "open_and") {
                super::super::super::retained_expression_plan::BooleanOp::And
            } else {
                super::super::super::retained_expression_plan::BooleanOp::Or
            };
            operators.resize(operands.len().saturating_sub(1), op);
        }
        let result = super::super::value_task::source_boolean(
            context, key, host, site, uc, &operands, &operators,
        )
        .await;
        if result.is_ok() && expected.is_some_and(|t| t != ConstantType::BOOLEAN) {
            return Err(failure(
                &host.borrow(),
                site,
                "E_CONSTANT_OPERAND_TYPE",
                "constant has wrong result type",
            ));
        }
        return result;
    }
    if rule == "list_literal" {
        let parts: Vec<_> = nodes(at).collect();
        let mut values = Vec::new();
        let element_expected = expected.and_then(|t| t.element());
        for node in parts {
            let child = host.borrow_mut().source_site(node, scope);
            let v = request(
                context,
                key,
                host,
                UseOp::Form(child, element_expected),
                key.environment,
                uc,
                depth + 1,
            )
            .await;
            if let Err(e) = &v {
                if !soft(&mut host.borrow_mut(), e, uc, site)? {
                    return v;
                }
            }
            values.push(v);
        }
        let result = combine(
            context,
            key,
            host,
            site,
            uc,
            expected,
            OperatorSyntax::List,
            &values,
            depth,
        )
        .await?;
        let mut s = host.borrow_mut();
        let prior = s.uses.get(result);
        let children = values
            .into_iter()
            .filter_map(|r| r.ok())
            .collect::<Vec<_>>();
        let pack = if children.len() == nodes(at).count() {
            Some(s.uses.pack(children))
        } else {
            None
        };
        let closed = s.uses.closed();
        return Ok(s.uses.derived(ArgumentUse {
            pack,
            shape_evidence: closed,
            ..prior
        }));
    }
    if matches!(rule, "negate" | "not_expr") {
        let child = nodes(at).next().unwrap();
        let child_site = host.borrow_mut().source_site(child, scope);
        let value = request(
            context,
            key,
            host,
            UseOp::Form(child_site, None),
            key.environment,
            uc,
            depth + 1,
        )
        .await;
        return combine(
            context,
            key,
            host,
            site,
            uc,
            expected,
            OperatorSyntax::Unary { operand: child },
            &[value],
            depth,
        )
        .await;
    }
    if matches!(rule, "sum" | "product" | "comparison") {
        let parts: Vec<_> = nodes(at).collect();
        let operators: Vec<_> = child_tokens(at).collect();
        let child = host.borrow_mut().source_site(parts[0], scope);
        let mut left = request(
            context,
            key,
            host,
            UseOp::Form(child, None),
            key.environment,
            uc,
            depth + 1,
        )
        .await;
        let mut compared: Option<UseAnswer> = None;
        for (i, token) in operators.iter().enumerate() {
            if let Err(e) = &left {
                if !soft(&mut host.borrow_mut(), e, uc, site)? {
                    return left;
                }
            }
            let child = host.borrow_mut().source_site(parts[i + 1], scope);
            let right = request(
                context,
                key,
                host,
                UseOp::Form(child, None),
                key.environment,
                uc,
                depth + 1,
            )
            .await;
            let result = combine(
                context,
                key,
                host,
                site,
                uc,
                if i + 1 == operators.len() {
                    expected
                } else {
                    None
                },
                OperatorSyntax::Binary {
                    left: parts[i],
                    token,
                    right: parts[i + 1],
                },
                &[left.clone(), right.clone()],
                depth,
            )
            .await;
            if let Err(e) = &result {
                if !soft(&mut host.borrow_mut(), e, uc, site)? {
                    return result;
                }
            }
            if rule == "comparison" {
                compared = Some(match (compared, result) {
                    (None, result) => result,
                    (Some(Err(e)), _) => Err(e),
                    (_, Err(e)) => Err(e),
                    (Some(Ok(a)), Ok(b)) => {
                        let mut s = host.borrow_mut();
                        let av = s.uses.get(a);
                        let bv = s.uses.get(b);
                        let value = match (s.constant_value(av.term), s.constant_value(bv.term)) {
                            (Some(Constant::Boolean(a)), Some(Constant::Boolean(b))) => {
                                Some(*a && *b)
                            }
                            _ => None,
                        };
                        let term = if let Some(v) = value {
                            s.intern_constant(Constant::Boolean(v), at, scope, depth)
                                .map_err(|diagnostic| UseFailure {
                                    diagnostic,
                                    cause: FailureCause::Ordinary(s.uses.closed()),
                                })?
                        } else {
                            s.defer_constant(at, scope, key.environment)
                        };
                        let evidence = s.uses.join(av.evidence, bv.evidence);
                        Ok(s.uses.derived(ArgumentUse {
                            term,
                            evidence,
                            validity_evidence: evidence,
                            ..bv
                        }))
                    }
                });
                left = right;
            } else {
                left = result;
            }
        }
        return compared.unwrap_or(left);
    }
    // Only one source-free literal reaches this bounded service. Unsupported
    // expression shapes cannot delegate recursive evaluation through it.
    if !matches!(rule, "number" | "string" | "true" | "false") {
        return Err(failure(
            &host.borrow(),
            site,
            "E_SCHEDULER_UNSUPPORTED",
            format!("causal scalar form {rule} is not migrated"),
        ));
    }
    let mut s = host.borrow_mut();
    let boundary = s.substitution.enter_token(uc.token);
    let result = s.constant_use(at, scope, key.environment, uc, expected, depth);
    s.substitution.leave(boundary);
    if let Ok(id) = result {
        let a = s.uses.get(id);
        if matches!(
            s.constant_value(a.term),
            Some(Constant::Integer(_) | Constant::Boolean(_) | Constant::Text(_))
        ) && a.environment == s.uses.empty_environment()
            && a.family.is_none()
            && a.target.is_none()
            && a.pack.is_none()
            && super::super::super::rules::ALL_FACETS
                .iter()
                .all(|f| f.project(&a) == s.uses.closed())
        {
            s.uses.certify_closed_projector(id);
        }
    }
    result
}

/// Form declared operand types as graph dependencies before calling the
/// bounded operator. Runtime fields still have statically known types.
async fn combine<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    site: u32,
    uc: UseContext,
    expected: Option<ConstantType>,
    syntax: OperatorSyntax<'a>,
    inputs: &[UseAnswer],
    depth: usize,
) -> UseAnswer {
    let mut inputs = inputs.to_vec();
    let mut types = Vec::with_capacity(inputs.len());
    for input in &mut inputs {
        let Ok(id) = input else {
            types.push(ValidType::UNKNOWN);
            continue;
        };
        let description =
            super::description::describe_use(context, key, host, *id, site, uc, depth + 1).await?;
        types.push(description.ty);
        let mut s = host.borrow_mut();
        let value = s.uses.get(*id);
        let type_evidence = description
            .type_proof
            .map(EvidenceId::from_proof)
            .unwrap_or(s.uses.closed());
        *id = s.uses.derived(ArgumentUse {
            type_evidence,
            ..value
        });
    }
    combine_known(
        &mut host.borrow_mut(),
        site,
        key.environment,
        uc,
        expected,
        syntax,
        &inputs,
        &types,
    )
}

fn combine_known<'a>(
    s: &mut Session<'a>,
    site: u32,
    environment: EnvironmentId,
    uc: UseContext,
    expected: Option<ConstantType>,
    syntax: OperatorSyntax<'_>,
    inputs: &[UseAnswer],
    types: &[ValidType],
) -> UseAnswer {
    let (at, scope) = s.syntax_nodes[site as usize];
    let closed = s.uses.closed();
    let mut operands = Vec::new();
    for (index, input) in inputs.iter().enumerate() {
        let operand = match input {
            Ok(id) => {
                let a = s.uses.get(*id);
                let value = s.constant_value(a.term).cloned();
                let pending = s.store.contains_dependent(a.term);
                let dep = if contains(s, a.evidence, uc, site)? {
                    [uc.token.index()].into_iter().collect()
                } else {
                    Dependence::new()
                };
                let ty = types[index];
                OperatorOperand {
                    value: value.ok_or_else(|| {
                        EvalError::new(
                            if pending {
                                ErrorCode::Dependent
                            } else {
                                ErrorCode::Runtime
                            },
                            "argument is not a compile-time value",
                        )
                        .with_dependent(dep.clone())
                    }),
                    description: Ok(Description {
                        ty,
                        dependent: if contains(s, a.type_evidence, uc, site)? {
                            [uc.token.index()].into_iter().collect()
                        } else {
                            Dependence::new()
                        },
                        pending,
                        type_proof: Some(a.type_evidence.proof()),
                        validity_proof: Some(a.validity_evidence.proof()),
                    }),
                    dependent: dep,
                    value_proof: Some(a.evidence.proof()),
                }
            }
            Err(e) => {
                let reject = soft(s, e, uc, site)?;
                let dep = if reject {
                    [uc.token.index()].into_iter().collect()
                } else {
                    Dependence::new()
                };
                let mut error = EvalError::new(
                    if e.diagnostic.code.contains("UNSUPPORTED") {
                        ErrorCode::Unsupported
                    } else {
                        ErrorCode::Runtime
                    },
                    e.diagnostic.message.clone(),
                )
                .with_dependent(dep.clone());
                error.cause = Some(index as u32);
                let certificate = s
                    .failure_evidence(e.cause, uc.token)
                    .map_err(|error| failure(s, site, error.code, error.message))?;
                error.proof = Some(if reject { certificate } else { closed }.proof());
                OperatorOperand {
                    value: Err(error.clone()),
                    description: Err(error),
                    dependent: dep,
                    value_proof: Some(certificate.proof()),
                }
            }
        };
        operands.push(operand);
    }
    let mut uses = std::mem::take(&mut s.uses);
    let result = combine_operator(
        s.core.parser(),
        at,
        syntax,
        &operands,
        expected,
        |d| d.contains(uc.token.index()),
        |a, b| match (a, b) {
            (Some(a), Some(b)) => Some(
                uses.join(EvidenceId::from_proof(a), EvidenceId::from_proof(b))
                    .proof(),
            ),
            (a, b) => a.or(b),
        },
    );
    s.uses = uses;
    let mut result = result.map_err(|e| UseFailure {
        diagnostic: s.diagnostic(Failure::new(e.code.diagnostic(), e.message), at, scope),
        cause: FailureCause::Ordinary(closed),
    })?;
    s.store.counters.retained_scalar_operators += 1;
    s.store.counters.causal_value_nodes += result.work.computations;
    s.store.counters.validity_nodes += result.work.validity_nodes;
    s.store.counters.retained_operator_nodes += result.work.view_nodes + result.work.view_tokens;
    s.store.counters.retained_operator_lookups += result.work.lookups + result.work.descriptions;
    if let Some(Err(e)) = &result.description {
        if e.code == ErrorCode::Unsupported
            || e.dependent
                .as_ref()
                .is_none_or(|d| !d.contains(uc.token.index()))
        {
            result.value = Err(e.clone());
        }
    }
    let type_evidence = result
        .description
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .and_then(|d| d.type_proof)
        .map(EvidenceId::from_proof)
        .unwrap_or(closed);
    let validity = result
        .description
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .and_then(|d| d.validity_proof)
        .map(EvidenceId::from_proof)
        .unwrap_or(closed);
    let evidence = result
        .value
        .as_ref()
        .err()
        .and_then(|e| e.proof)
        .or(result.value_proof)
        .map(EvidenceId::from_proof)
        .unwrap_or(closed);
    let term = match result.value {
        Ok(value) => s
            .intern_constant(value, at, scope, 0)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(closed),
            })?,
        Err(e) if e.code == ErrorCode::Dependent => s.defer_constant(at, scope, environment),
        Err(e) => {
            if let Some(i) = e.cause {
                if let Err(original) = &inputs[i as usize] {
                    let mut error = original.clone();
                    for input in inputs {
                        if let Err(later) = input {
                            s.retain_required_failure(&mut error, later);
                        }
                    }
                    return Err(error);
                }
            }
            let mut diagnostic =
                s.diagnostic(Failure::new(e.code.diagnostic(), e.message), at, scope);
            if let Some(origin) = e.origin {
                diagnostic.line = origin.line;
                diagnostic.column = origin.column;
            }
            return Err(UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(evidence),
            });
        }
    };
    let use_site = s.use_site(at, scope);
    let id = s.uses.argument(term, use_site, evidence);
    let previous = s.uses.get(id);
    Ok(s.uses.derived(ArgumentUse {
        kind_evidence: closed,
        type_evidence,
        validity_evidence: validity,
        member_evidence: type_evidence,
        shape_evidence: evidence,
        ..previous
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn membership_budget_failure_stays_closed_and_does_not_poison_reuse() {
        crate::stack::run(8192, || {
            let parser = garns_syntax::Parser::embedded().unwrap();
            let (root, _) = parser
                .parse("module Test {public alias Good=Integer}")
                .unwrap_or_else(|_| panic!("synthetic program must parse"));
            let docs = vec![("/p/test.garns".into(), root)];
            let mut core = crate::declarations::Core::new(&parser, &docs).unwrap();
            core.link_all();
            let file = core.file_scopes().next().unwrap().1;
            let owner = core.lookup("Test", file).unwrap();
            let at = core.symbol(owner).origin.node().unwrap();
            let mut s = Session::new(core, 4096).unwrap();
            let site = s.source_site(at, file);
            let token = s.substitution.fresh_token();
            let mut proof = s.uses.token(token);
            for _ in 0..32 {
                let next = s.substitution.fresh_token();
                let next = s.uses.token(next);
                proof = s.uses.join(proof, next);
            }
            let context = UseContext {
                token,
                environment: s.uses.empty_environment(),
            };
            let mut e = failure(&s, site, "E_MEMBER", "synthetic dependent failure");
            e.cause = FailureCause::Ordinary(proof);
            s.store.max_depth = 4;
            let error = soft(&mut s, &e, context, site).unwrap_err();
            assert_eq!(error.diagnostic.code, "E_ALIAS_LIMIT");
            assert_eq!(error.cause, FailureCause::Ordinary(s.uses.closed()));
            s.store.max_depth = 4096;
            assert!(
                soft(&mut s, &e, context, site).unwrap_or_else(|e| panic!("{:?}", e.diagnostic))
            );
            let scope = s.core.symbol(owner).members().unwrap();
            let symbol = s.core.lookup("Good", scope).unwrap();
            let view = s.core.symbol(symbol);
            let rhs = crate::cst::after_token(view.origin.node().unwrap(), "=").unwrap();
            let local = view.members().unwrap();
            s.resolve_scheduled(rhs, local, s.store.empty_environment())
                .unwrap();
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        })
        .unwrap();
    }
}
