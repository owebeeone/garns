//! Contextual cycle diagnostics follow authored dependency order, not scheduling.
//! Each application contributes its first active call in the stalled SCC. The
//! resulting functional graph gives every entry's first repeated application in
//! linear work, sharing the outcome of prefixes that enter the same cycle node.
use super::*;
use crate::intern::{Map, map};
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct Projection {
    diagnostic: Rc<Diagnostic>,
    origin: Arc<()>,
}

impl Plan<'_> {
    pub(super) fn project_cycle(&self, error: &Diagnostic) -> Option<Diagnostic> {
        if !matches!(error.code, "E_ALIAS_CYCLE" | "E_CONCEPT_CYCLE") {
            return None;
        }
        let projection = self.cycle_projection.borrow();
        let projection = projection.as_ref()?;
        if Arc::ptr_eq(&projection.origin, error.cycle_origin.as_ref()?) {
            Some(projection.diagnostic.as_ref().clone())
        } else {
            None
        }
    }
}

type Order = (u8, usize, usize, usize, usize);

pub(super) fn origin<'a>(
    session: &Session<'a>,
    job: &Job<'a>,
    operation: Operation,
    visits: &mut u64,
) -> Option<(&'a Value, ScopeId, Order)> {
    *visits += 1;
    let (source, scope, owner, index) = match operation {
        Operation::Guard(index) => {
            let candidate = &job.plan.candidates[index];
            *visits += candidate.support.as_ref()?.arguments.len() as u64;
            (
                candidate.support.as_ref()?.source,
                candidate.scope,
                EvaluationOwner::Candidate(index),
                0,
            )
        }
        Operation::Call(owner, expression, index) => {
            let expression = session.retained_expression_plans.get(expression);
            let call = match &expression.kind {
                ExpressionKind::Concept(call) | ExpressionKind::Support(call) => call,
                ExpressionKind::Scalar { calls } => &calls[index],
                _ => return None,
            };
            *visits += call.arguments.len() as u64;
            (call.source, expression.scope, owner, index)
        }
        _ => return None,
    };
    let (phase, candidate) = match owner {
        EvaluationOwner::Entry => (0, 0),
        EvaluationOwner::Candidate(index) => (1, index),
        EvaluationOwner::Fallback => (2, 0),
        EvaluationOwner::ConceptEntry => (3, 0),
        EvaluationOwner::Concept => (4, 0),
        EvaluationOwner::Member(name, false) => (5, name as usize),
        EvaluationOwner::Member(name, true) => (7, name as usize),
        EvaluationOwner::Argument(id) => (6, id as usize),
    };
    let (line, column) = crate::cst::position(source);
    let at = crate::declarations::references::spine(session.core.grammar(), source)
        .ok()
        .flatten()
        .and_then(|reference| match reference.steps.last() {
            Some(crate::declarations::references::Step::Bracket { at, .. }) => Some(*at),
            _ => None,
        })
        .unwrap_or(source);
    Some((at, scope, (phase, candidate, line, column, index)))
}

#[derive(Clone, Copy)]
struct Edge<'a> {
    target: usize,
    source: &'a Value,
    scope: ScopeId,
    order: Order,
}

/// None is an adapter invariant fault. Pure module SCCs retain I4's policy.
pub(super) fn prepare<'a>(
    session: &Session<'a>,
    jobs: &Map<TermId, Rc<Job<'a>>>,
    members: &[Key],
    cycle_origin: &Arc<()>,
    visits: &mut u64,
) -> Option<bool> {
    let mut indices = map();
    let mut applications = Vec::new();
    let mut contextual = false;
    for member in members {
        *visits += 1;
        if let std::collections::hash_map::Entry::Vacant(entry) = indices.entry(member.application)
        {
            let job = jobs[&member.application].clone();
            contextual |= session.core.symbol(job.plan.primary).kind() == Kind::Concept;
            entry.insert(applications.len());
            applications.push(job);
        }
    }
    if !contextual {
        return Some(false);
    }
    let mut edges: Vec<Option<Edge<'a>>> = vec![None; applications.len()];
    for member in members {
        *visits += 1;
        let index = indices[&member.application];
        let job = &applications[index];
        let targets = job.call_targets.borrow();
        let Some(&(target, _)) = targets.get(&member.operation) else {
            continue;
        };
        *visits += 1;
        let Some(&target) = indices.get(&target) else {
            continue;
        };
        let (source, scope, order) = origin(session, job, member.operation, visits)?;
        if edges[index].is_none_or(|edge| order < edge.order) {
            edges[index] = Some(Edge {
                target,
                source,
                scope,
                order,
            });
        }
    }
    *visits += edges.len() as u64;
    let edges = edges.into_iter().collect::<Option<Vec<_>>>()?;
    let mut outcomes: Vec<Option<Rc<Diagnostic>>> = vec![None; applications.len()];
    let mut positions = vec![usize::MAX; applications.len()];
    let mut path = Vec::new();
    for root in 0..applications.len() {
        *visits += 1;
        if outcomes[root].is_some() {
            continue;
        }
        path.clear();
        let mut current = root;
        while outcomes[current].is_none() && positions[current] == usize::MAX {
            *visits += 1;
            positions[current] = path.len();
            path.push(current);
            current = edges[current].target;
        }
        let prefix = if outcomes[current].is_none() {
            let start = positions[current];
            for offset in start..path.len() {
                *visits += 1;
                let application = path[offset];
                let preceding = path[if offset == start {
                    path.len() - 1
                } else {
                    offset - 1
                }];
                let edge = edges[preceding];
                let primary = session.core.symbol(applications[application].plan.primary);
                let failure = if primary.kind() == Kind::Concept {
                    Failure::new(
                        "E_CONCEPT_CYCLE",
                        format!("cyclic concept {}", primary.name),
                    )
                } else {
                    Failure::new("E_ALIAS_CYCLE", "cyclic specialization selection")
                };
                let mut diagnostic = session.diagnostic(failure, edge.source, edge.scope);
                diagnostic.cycle_origin = Some(cycle_origin.clone());
                outcomes[application] = Some(Rc::new(diagnostic));
            }
            start
        } else {
            path.len()
        };
        for &application in path[..prefix].iter().rev() {
            *visits += 1;
            outcomes[application] = outcomes[edges[application].target].clone();
        }
        for &application in &path {
            *visits += 1;
            positions[application] = usize::MAX;
        }
    }
    for (job, outcome) in applications.into_iter().zip(outcomes) {
        *visits += 1;
        *job.plan.cycle_projection.borrow_mut() = Some(Projection {
            diagnostic: outcome?,
            origin: cycle_origin.clone(),
        });
    }
    Some(true)
}
