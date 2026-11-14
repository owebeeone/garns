//! Failed optional publication attempts never become immutable expression roots.
//! Retain every expression reachable from actual published declaration facets.
use super::*;

impl Builder<'_, '_> {
    pub(super) fn prune_unpublished_expressions(&mut self) {
        let mut pending = Vec::new();
        for node in &self.nodes {
            match &node.view {
                View::Callable { body, .. } => pending.extend(body),
                View::CheckedType { requires, .. } => pending.extend(requires),
                View::Concept { condition, .. } => pending.push(*condition),
                View::Relation { query, .. } => pending.extend(query),
                _ => {}
            }
        }
        for roots in self.field_expressions.values() {
            pending.extend(&roots.defaults);
            pending.extend(&roots.policies);
        }
        pending.extend(self.requirements.iter().map(|requirement| requirement.expression));
        let mut reachable = vec![false; self.expressions.len()];
        while let Some(index) = pending.pop() {
            if reachable[index] {
                continue;
            }
            reachable[index] = true;
            pending.extend(&self.expressions[index].children);
            if let ExpressionDetails::Call { arguments, .. } = &self.expressions[index].details {
                pending.extend(arguments.iter().map(|(_, expression)| *expression));
            }
        }
        if reachable.iter().all(|keep| *keep) {
            return;
        }
        let mut remap = vec![0; self.expressions.len()];
        let mut next = 0;
        for (index, keep) in reachable.iter().enumerate() {
            if *keep {
                remap[index] = next;
                next += 1;
            }
        }
        self.expressions = std::mem::take(&mut self.expressions)
            .into_iter()
            .enumerate()
            .filter_map(|(index, mut expression)| {
                if !reachable[index] {
                    return None;
                }
                for child in &mut expression.children {
                    *child = remap[*child];
                }
                if let ExpressionDetails::Call { arguments, .. } = &mut expression.details {
                    for (_, argument) in arguments {
                        *argument = remap[*argument];
                    }
                }
                Some(expression)
            })
            .collect();
        for node in &mut self.nodes {
            match &mut node.view {
                View::Callable {
                    body: Some(body), ..
                } => *body = remap[*body],
                View::CheckedType { requires, .. } => {
                    for root in requires {
                        *root = remap[*root];
                    }
                }
                View::Concept { condition, .. } => *condition = remap[*condition],
                View::Relation { query: Some(query), .. } => *query = remap[*query],
                _ => {}
            }
        }
        for requirement in &mut self.requirements {
            requirement.expression = remap[requirement.expression];
        }
        for roots in self.field_expressions.values_mut() {
            for root in roots.defaults.iter_mut().chain(&mut roots.policies) {
                *root = remap[*root];
            }
        }
    }
}
