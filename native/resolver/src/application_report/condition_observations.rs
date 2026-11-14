//! Project completed condition producers without resolving their syntax again.
use super::expressions::{ExpressionFact, ExpressionResultRole, ExpressionViewRole};
use super::*;
use crate::cst::children;
use crate::templates::{ConceptConditionCheck, ConditionSourceKind};
use std::collections::HashMap;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn observe_condition_check(
        &mut self,
        owner: SymbolId,
        check: &ConceptConditionCheck,
    ) -> Option<usize> {
        // Source observations carry borrowed CST identities, never public IDs.
        // Recover those identities from the same immutable collected documents.
        let mut syntax = HashMap::new();
        let mut pending = self
            .session
            .core
            .declared()
            .iter()
            .filter_map(|symbol| self.session.core.symbol(*symbol).origin.node())
            .collect::<Vec<_>>();
        pending.extend(self.session.core.symbol(owner).origin.node());
        if let Some(candidates) = self.session.registered_specializations() {
            pending
                .extend(candidates.filter_map(|(_, candidate)| {
                    self.session.core.symbol(candidate).origin.node()
                }));
        }
        while let Some(at) = pending.pop() {
            if syntax.insert(at as *const Value as usize, at).is_none() {
                pending.extend(children(at));
            }
        }
        for source in &check.sources {
            let Some(&at) = syntax.get(&source.source) else {
                self.unsupported(
                    owner,
                    "native condition observation has no collected source location",
                );
                return None;
            };
            self.observe_resolution(at, source.scope, Ok(source.reference));
            if matches!(
                source.kind,
                ConditionSourceKind::Type | ConditionSourceKind::DeclaredType
            ) {
                self.usage_type(owner, source.environment, source.reference);
            } else if !matches!(
                source.kind,
                ConditionSourceKind::Probe | ConditionSourceKind::Value
            ) {
                self.usage_edge(owner, source.environment, source.reference, at);
            }
        }
        let mut condition_sources = HashSet::new();
        let mut pending = syntax
            .get(&check.condition_root)
            .copied()
            .into_iter()
            .collect::<Vec<_>>();
        while let Some(at) = pending.pop() {
            if condition_sources.insert(at as *const Value as usize) {
                pending.extend(children(at));
            }
        }
        let mut metadata = HashMap::new();
        for source in &check.sources {
            let at = syntax[&source.source];
            let grammar = self.session.core.grammar();
            let plain_reference = matches!(
                grammar.rule(at),
                "path" | "identifier" | "type_ref" | "callable_path"
            ) && crate::declarations::references::spine(grammar, at)
                .ok()
                .flatten()
                .is_some_and(|spine| {
                    spine.name.is_some()
                        && spine.steps.iter().all(|step| {
                            matches!(step, crate::declarations::references::Step::Member { .. })
                        })
                });
            let reference = if source.kind == ConditionSourceKind::Probe
                || source.kind == ConditionSourceKind::Value && !plain_reference
            {
                None
            } else {
                Some(source.reference)
            };
            metadata.insert(
                (source.source, source.environment),
                (
                    source.scope,
                    reference,
                    source.result_type,
                    source.result_is_reference,
                ),
            );
        }
        for expression in &check.expressions {
            let previous = metadata
                .get(&(expression.source, expression.environment))
                .copied();
            metadata.insert(
                (expression.source, expression.environment),
                (
                    expression.scope,
                    expression.reference.or(previous.and_then(|entry| entry.1)),
                    expression
                        .result_type
                        .or(previous.and_then(|entry| entry.2)),
                    if expression.reference.is_some() {
                        expression.result_is_reference
                    } else {
                        previous.map_or(expression.result_is_reference, |entry| entry.3)
                    },
                ),
            );
        }
        let Some(root_expression) = check
            .expressions
            .iter()
            .find(|expression| expression.id == check.root)
        else {
            self.unsupported(owner, "native condition has no completed root producer");
            return None;
        };
        let root_environment = root_expression.environment;
        let root_scope = root_expression.scope;
        let mut roots = check
            .expressions
            .iter()
            .map(|expression| (expression.source, expression.scope, expression.environment))
            .collect::<Vec<_>>();
        roots.extend(
            check
                .sources
                .iter()
                .filter(|source| condition_sources.contains(&source.source))
                .map(|source| (source.source, source.scope, source.environment)),
        );
        roots.push((check.condition_root, root_scope, root_environment));
        let mut ids = HashMap::new();
        for (source, scope, environment) in roots {
            let Some(&root) = syntax.get(&source) else {
                self.unsupported(
                    owner,
                    "native condition expression has no collected source location",
                );
                return None;
            };
            let mut stack = vec![(root, false)];
            while let Some((at, ready)) = stack.pop() {
                let pointer = at as *const Value as usize;
                let key = (pointer, environment);
                if ids.contains_key(&key) {
                    continue;
                }
                if !ready {
                    stack.push((at, true));
                    stack.extend(crate::cst::nodes(at).map(|child| (child, false)));
                    continue;
                }
                let observed = metadata.get(&key).copied();
                let (scope, reference, result_type, result_is_reference) =
                    observed.unwrap_or((scope, None, None, false));
                let kind = self.session.core.grammar().rule(at);
                let application = self.concept_application_witness(at, environment);
                let application_frame =
                    self.concept_application_frame_for_owner(at, environment, owner);
                let view_role = if application.is_some()
                    && matches!(kind, "path" | "identifier" | "type_ref" | "callable_path")
                {
                    ExpressionViewRole::ConceptApplication
                } else if reference.is_some()
                    && kind == "postfix_part"
                    && crate::cst::has_token(at, "(")
                {
                    ExpressionViewRole::Call
                } else if reference.is_some()
                    && matches!(kind, "path" | "identifier" | "type_ref" | "callable_path")
                {
                    ExpressionViewRole::Name
                } else {
                    ExpressionViewRole::Structural
                };
                let children = crate::cst::nodes(at)
                    .filter_map(|child| {
                        ids.get(&(child as *const Value as usize, environment))
                            .copied()
                    })
                    .collect();
                let id = self.runtime_facts.len();
                self.runtime_facts.push(ExpressionFact {
                    syntax: at,
                    scope,
                    environment,
                    owner,
                    children,
                    reference,
                    application,
                    application_frame,
                    role_owner: None,
                    result_type,
                    result_role: if result_is_reference {
                        ExpressionResultRole::ResolvedReference
                    } else {
                        ExpressionResultRole::DataType
                    },
                    view_role,
                    local: None,
                });
                ids.insert(key, id);
            }
        }
        let (Some(&root), Some(&actual)) = (
            ids.get(&(check.condition_root, root_environment)),
            ids.get(&(root_expression.source, root_environment)),
        ) else {
            self.unsupported(owner, "native condition root has no source projection");
            return None;
        };
        if root != actual {
            // Preserve the authored wrapper while delegating only the completed
            // producer's result metadata; its child syntax is never evaluated.
            let result = &self.runtime_facts[actual];
            let metadata = (result.result_type, result.result_role);
            self.runtime_facts[root].result_type = metadata.0;
            self.runtime_facts[root].result_role = metadata.1;
        }
        Some(root)
    }
}
