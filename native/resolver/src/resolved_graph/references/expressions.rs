use super::*;

pub(super) fn syntax(data: &Data, left: &[usize], right: &[usize]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut pending: Vec<_> = left.iter().copied().zip(right.iter().copied()).collect();
    let mut seen = BTreeSet::new();
    while let Some((a, b)) = pending.pop() {
        if !seen.insert((a, b)) {
            continue;
        }
        let (Some(a), Some(b)) = (data.syntax.get(a), data.syntax.get(b)) else {
            return false;
        };
        if a.kind != b.kind || a.text != b.text || a.children.len() != b.children.len() {
            return false;
        }
        pending.extend(a.children.iter().copied().zip(b.children.iter().copied()));
    }
    true
}
pub(super) fn expressions(data: &Data, left: &[usize], right: &[usize]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut pending: Vec<_> = left.iter().copied().zip(right.iter().copied()).collect();
    let mut seen = BTreeSet::new();
    while let Some((a, b)) = pending.pop() {
        if !seen.insert((a, b)) {
            continue;
        }
        let (Some(a), Some(b)) = (data.expressions.get(a), data.expressions.get(b)) else {
            return false;
        };
        if !optional(data, a.result_type, b.result_type)
            || a.children.len() != b.children.len()
            || !syntax(data, &[a.syntax], &[b.syntax])
        {
            return false;
        }
        match (&a.details, &b.details) {
            (ExpressionDetails::Structural, ExpressionDetails::Structural) => {}
            (ExpressionDetails::Name(a), ExpressionDetails::Name(b))
            | (ExpressionDetails::ValidationInput(a), ExpressionDetails::ValidationInput(b))
                if equivalent(data, *a, *b) => {}
            (ExpressionDetails::Literal(a), ExpressionDetails::Literal(b))
                if values(data, Some(*a), Some(*b)) => {}
            (ExpressionDetails::RuntimeLiteral(a), ExpressionDetails::RuntimeLiteral(b)) if matches!((data.runtime_literals.get(*a), data.runtime_literals.get(*b)), (Some(a), Some(b)) if a == b) =>
                {}
            (
                ExpressionDetails::Call {
                    callee: a,
                    arguments: aa,
                },
                ExpressionDetails::Call {
                    callee: b,
                    arguments: ba,
                },
            ) => {
                if !equivalent(data, *a, *b) || aa.len() != ba.len() {
                    return false;
                }
                for ((al, a), (bl, b)) in aa.iter().zip(ba) {
                    if al != bl {
                        return false;
                    }
                    pending.push((*a, *b));
                }
            }
            (
                ExpressionDetails::ConceptApplication {
                    concept: a,
                    arguments: aa,
                },
                ExpressionDetails::ConceptApplication {
                    concept: b,
                    arguments: ba,
                },
            ) if equivalent(data, *a, *b) && declarations(data, aa, ba) => {}
            _ => return false,
        }
        pending.extend(a.children.iter().copied().zip(b.children.iter().copied()));
    }
    true
}
