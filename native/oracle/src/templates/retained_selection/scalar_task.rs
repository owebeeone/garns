//! Ordered scalar continuations. Boxed source recursion is bounded by the
//! parser's MAX_CST_DEPTH (128); concept jobs recurse only through the driver.
use super::super::retained_value_eval::may_continue;
use super::super::retained_value_operator::OperatorSyntax;
use super::super::retained_values::ValueUse;
use super::*;
use crate::cst::{child_tokens, nodes};
use crate::intern::{Map, map};
use garns_values::{Constant, ConstantType, validity::ValidType};

struct Sources {
    calls: Map<usize, usize>,
    contains_call: Map<usize, bool>,
}

impl Sources {
    fn new(session: &mut Session<'_>, expression: ExprId) -> Self {
        let plan = session.retained_expression_plans.shared(expression);
        let ExpressionKind::Scalar { calls } = &plan.kind else {
            unreachable!()
        };
        let mut result = Self {
            calls: map(),
            contains_call: map(),
        };
        if calls.is_empty() {
            session.store.counters.retained_scalar_source_visits += 1;
            result
                .contains_call
                .insert(plan.source as *const Value as usize, false);
            return result;
        }
        for (index, call) in calls.iter().enumerate() {
            session.store.counters.retained_scalar_source_visits += 1;
            result
                .calls
                .insert(call.source as *const Value as usize, index);
        }
        let mut pending = vec![(plan.source, false)];
        while let Some((node, ready)) = pending.pop() {
            session.store.counters.retained_scalar_source_visits += 1;
            let pointer = node as *const Value as usize;
            if result.calls.contains_key(&pointer) {
                result.contains_call.insert(pointer, true);
            } else if !ready {
                pending.push((node, true));
                pending.extend(nodes(node).map(|child| (child, false)));
            } else {
                let found = nodes(node)
                    .any(|child| result.contains_call[&(child as *const Value as usize)]);
                result.contains_call.insert(pointer, found);
            }
        }
        result
    }
}

#[derive(Default)]
struct Metadata {
    nonreusable: bool,
    incomplete: bool,
    obligations: Vec<super::super::retained_candidate::RetainedObligation>,
}

impl Metadata {
    fn observe(&mut self, session: &mut Session<'_>, value: &ValueUse) {
        self.nonreusable |= !value.reusable;
        self.incomplete |= !value.execution_complete;
        session.store.counters.retained_scalar_source_visits += value.obligations.len() as u64;
        self.obligations.extend(value.obligations.iter().cloned());
    }
    fn finish(self, value: &ValueUse) -> Rc<ValueUse> {
        Rc::new(ValueUse {
            canonical: Rc::new(RetainedValue {
                value: value.value.clone(),
                ty: value.ty,
                facets: value.facets,
                failure: value.failure.clone(),
                zip_failure: value.zip_failure,
                reusable: value.reusable && !self.nonreusable,
                execution_complete: value.execution_complete && !self.incomplete,
                obligations: self.obligations,
            }),
            dependent: value.dependent,
        })
    }
}

pub(super) async fn run<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    _jobs: Jobs<'a>,
    _job: Rc<Job<'a>>,
    owner: EvaluationOwner,
    expression: ExprId,
    frame: Rc<EvaluationFrame<'a>>,
) -> Rc<ValueUse> {
    let sources = Rc::new(Sources::new(&mut host.borrow_mut(), expression));
    let source = host
        .borrow()
        .retained_expression_plans
        .get(expression)
        .source;
    let expected = frame.expected;
    evaluate(
        context, key, host, owner, expression, frame, sources, source, expected,
    )
    .await
}

fn evaluate<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    owner: EvaluationOwner,
    expression: ExprId,
    frame: Rc<EvaluationFrame<'a>>,
    sources: Rc<Sources>,
    node: &'a Value,
    expected: Option<ConstantType>,
) -> LocalFuture<'run, Rc<ValueUse>> {
    Box::pin(async move {
        host.borrow_mut()
            .store
            .counters
            .retained_scalar_source_visits += 1;
        let pointer = node as *const Value as usize;
        if let Some(&index) = sources.calls.get(&pointer) {
            let result = context
                .request(Key {
                    operation: Operation::Call(owner, expression, index),
                    ..key
                })
                .await;
            let Output::Value(value) = &*result else {
                unreachable!()
            };
            return value.clone();
        }
        if !sources.contains_call[&pointer] {
            return Rc::new(
                host.borrow_mut()
                    .retained_value_leaf(&frame, node, expected),
            );
        }
        let child = host.borrow().retained_scalar_child(node);
        if let Some(child) = child {
            return evaluate(
                context, key, host, owner, expression, frame, sources, child, expected,
            )
            .await;
        }
        let rule = host.borrow().core.grammar().rule(node);
        if rule == "negate" {
            let child = nodes(node)
                .next()
                .expect("certified unary source has an operand");
            let operand = evaluate(
                context,
                key,
                host.clone(),
                owner,
                expression,
                frame.clone(),
                sources,
                child,
                None,
            )
            .await;
            if !may_continue(&operand) {
                return operand;
            }
            let mut session = host.borrow_mut();
            let mut metadata = Metadata::default();
            metadata.observe(&mut session, &operand);
            let value = session.retained_value_operator(
                &frame,
                node,
                OperatorSyntax::Unary { operand: child },
                &[&operand],
                expected,
            );
            return metadata.finish(&value);
        }
        if !matches!(rule, "sum" | "product" | "comparison") {
            let session = host.borrow();
            return Rc::new(ValueUse::closed(RetainedValue::failed(
                session.guard_proofs.closed_recipe(),
                session.diagnostic(
                    Failure::new(
                        "E_INTERNAL",
                        "certified scalar call has no retained operator route",
                    ),
                    node,
                    frame.scope,
                ),
            )));
        }
        let parts: Vec<_> = nodes(node).collect();
        let operators: Vec<_> = child_tokens(node).collect();
        if parts.is_empty() || operators.len() + 1 != parts.len() {
            let session = host.borrow();
            return Rc::new(ValueUse::closed(RetainedValue::failed(
                session.guard_proofs.closed_recipe(),
                session.diagnostic(
                    Failure::new("E_INTERNAL", "malformed certified scalar operation"),
                    node,
                    frame.scope,
                ),
            )));
        }
        let mut left = evaluate(
            context.clone(),
            key,
            host.clone(),
            owner,
            expression,
            frame.clone(),
            sources.clone(),
            parts[0],
            None,
        )
        .await;
        let mut metadata = Metadata::default();
        metadata.observe(&mut host.borrow_mut(), &left);
        if !may_continue(&left) {
            return metadata.finish(&left);
        }
        let comparison = rule == "comparison";
        let mut accumulated: Option<Rc<ValueUse>> = None;
        for (index, token) in operators.iter().enumerate() {
            let right = evaluate(
                context.clone(),
                key,
                host.clone(),
                owner,
                expression,
                frame.clone(),
                sources.clone(),
                parts[index + 1],
                None,
            )
            .await;
            metadata.observe(&mut host.borrow_mut(), &right);
            let last = index + 1 == operators.len();
            // A comparison chain compares adjacent original values. Its earlier
            // unknown comparison prevents a concrete expected-value check here.
            let apply_expected = last
                && (!comparison
                    || accumulated
                        .as_ref()
                        .is_none_or(|value| value.value.is_some() && value.failure.is_none()));
            let next = {
                let mut session = host.borrow_mut();
                session.retained_value_operator(
                    &frame,
                    node,
                    OperatorSyntax::Binary {
                        left: parts[index],
                        token,
                        right: parts[index + 1],
                    },
                    &[&left, &right],
                    if apply_expected { expected } else { None },
                )
            };
            if !may_continue(&next) {
                return metadata.finish(&next);
            }
            if comparison {
                let combined = if let Some(previous) = accumulated.take() {
                    merge_comparisons(&mut host.borrow_mut(), &previous, next)
                } else {
                    next
                };
                accumulated = Some(Rc::new(combined));
                left = right;
            } else {
                left = Rc::new(next);
            }
        }
        metadata.finish(accumulated.as_deref().unwrap_or(&left))
    })
}

fn merge_comparisons(session: &mut Session<'_>, previous: &ValueUse, next: ValueUse) -> ValueUse {
    // Comparison evaluation does not short-circuit on false. A previously
    // deferred failure remains first unless a later independently hard error won.
    if previous.failure.is_some() || previous.value.is_none() {
        return ValueUse {
            canonical: previous.canonical.clone(),
            dependent: previous.dependent,
        };
    }
    if next.failure.is_some() {
        return next;
    }
    let value = match (&previous.value, &next.value) {
        (Some(Constant::Boolean(left)), Some(Constant::Boolean(right))) => {
            Some(Constant::Boolean(*left && *right))
        }
        _ => None,
    };
    let closed = session.guard_proofs.closed_recipe();
    let mut result = RetainedValue::pending(closed, ValidType::BOOLEAN);
    result.value = value;
    let mut dependent = [false; 6];
    for index in [0, 3, 4] {
        result.facets[index] = session
            .guard_proofs
            .join(previous.facets[index], next.facets[index]);
        dependent[index] = previous.dependent[index] || next.dependent[index];
    }
    session.sync_retained_set_metrics();
    ValueUse {
        canonical: Rc::new(result),
        dependent,
    }
}
