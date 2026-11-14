//! Join admission proves a complete unconditional right key from equality paths.
use super::relations::plain_path;
use super::*;
use crate::cst::{child_tokens, first_text, has_token};
use std::collections::HashMap;

type Columns = HashSet<(String, Vec<String>)>;

impl<'r, 's, 'a> RuntimeChecker<'r, 's, 'a> {
    pub(super) fn relation_unique_keys(
        &mut self,
        relation: &RelationFact,
        alias: &str,
    ) -> Vec<Columns> {
        let mut paths = vec![relation.key.clone()];
        if let Some((symbol, env)) = self.state.context(relation.relation) {
            if self.state.session.core.symbol(symbol).kind() == Kind::Target {
                paths.clear();
                let own = self
                    .state
                    .session
                    .core
                    .symbol(symbol)
                    .members()
                    .map(|scope| (scope, env));
                let row = self
                    .state
                    .context(self.state.canonical_type(relation.row))
                    .and_then(|(record, _)| self.state.session.core.symbol(record).members())
                    .map(|scope| (scope, relation.row_environment));
                let g = self.state.session.core.grammar();
                if let Some(at) = self.state.session.core.symbol(symbol).origin.node() {
                    if let Some(extent) = g.first(at, "resource_extent") {
                        if let Some(body) = g.first(extent, "resource_body").or_else(|| {
                            g.first(extent, "conformed_resource_extent")
                                .and_then(|e| g.first(e, "resource_body"))
                        }) {
                            for unique in nodes(body).filter(|node| {
                                matches!(g.rule(node), "unique_clause" | "identity_clause")
                                    && !has_token(node, "when")
                            }) {
                                if let Some(list) = g.first(unique, "path_list") {
                                    let mut key = Vec::new();
                                    let mut total = true;
                                    for path in nodes(list) {
                                        let typed = self
                                            .state
                                            .resource_path(symbol, env, path, own, row, false);
                                        if !typed.is_some_and(|(ty, present)| {
                                            present && self.state.stable_resource_key(ty)
                                        }) {
                                            total = false;
                                        }
                                        if let Some(path) = plain_path(self.state, path) {
                                            key.push(path);
                                        } else {
                                            total = false;
                                        }
                                    }
                                    if total {
                                        paths.push(key);
                                    }
                                } else if g.rule(unique) == "identity_clause"
                                    && own.is_some_and(|(scope, _)| {
                                        self.state
                                            .session
                                            .core
                                            .names(scope)
                                            .iter()
                                            .any(|(name, _)| name == "key")
                                    })
                                {
                                    paths.push(vec![vec!["key".into()]]);
                                }
                            }
                        }
                    }
                }
                paths.push(vec![vec!["@identity".into()]]);
            }
        }
        paths
            .into_iter()
            .filter(|key| !key.is_empty())
            .map(|key| {
                key.into_iter()
                    .map(|path| (alias.to_owned(), path))
                    .collect()
            })
            .collect()
    }

    pub(super) fn relation_join(
        &mut self,
        at: &'a Value,
        bindings: &mut HashMap<String, RelationFact>,
        default: &str,
        safe_keys: &mut Vec<Columns>,
    ) -> Option<usize> {
        let g = self.state.session.core.grammar();
        let path = g.first(at, "path")?;
        let relation = self.state.resolve(path, self.scope, self.environment)?;
        let right = self
            .state
            .relation_fact_for(self.owner, self.environment, relation, path)?;
        self.state
            .usage_edge(self.owner, self.environment, relation, path);
        let alias = g.first(at, "name").and_then(first_text)?.to_owned();
        if bindings.contains_key(&alias) {
            self.fail(at, "E_COLLECTION_ALIAS", "duplicate relation alias");
            return None;
        }
        let row = self
            .state
            .resource_shape_type(right.row, right.row_environment);
        self.bind_relation(alias.clone(), at, relation, row);
        let previous = bindings.keys().cloned().collect::<HashSet<_>>();
        bindings.insert(alias.clone(), right.clone());
        let predicate = nodes(at).last()?;
        let pairs = self.join_equations(predicate)?;
        let mut right_columns = Columns::new();
        let mut left_columns = Columns::new();
        let (_, source_root) = self.fact(path, right.row, vec![], Some(relation), None);
        let mut children = vec![source_root];
        let mut equalities = Vec::new();
        for (mut left, mut right) in pairs {
            let mut left_origin = Self::join_origin(self.state, left, bindings, default);
            let mut right_origin = Self::join_origin(self.state, right, bindings, default);
            if left_origin.as_ref().is_some_and(|(name, _)| name == &alias) {
                std::mem::swap(&mut left, &mut right);
                std::mem::swap(&mut left_origin, &mut right_origin);
            }
            let (Some(left_origin), Some(right_origin)) = (left_origin, right_origin) else {
                self.fail(
                    predicate,
                    "E_COLLECTION_JOIN",
                    "join equality must pair left and right row fields",
                );
                return None;
            };
            if !previous.contains(&left_origin.0)
                || right_origin.0 != alias
                || left_origin.1.is_empty()
                || right_origin.1.is_empty()
            {
                self.fail(
                    predicate,
                    "E_COLLECTION_JOIN",
                    "join equality must pair left and right row fields",
                );
                return None;
            }
            let (left_type, left_root) = self.expression(left)?;
            let (right_type, right_root) = self.expression(right)?;
            let value_type = left_type;
            let left_type = self
                .state
                .collection_nominal_type(left_type, self.environment);
            let right_type = self
                .state
                .collection_nominal_type(right_type, self.environment);
            if !self.state.session.store.equivalent(left_type, right_type) {
                self.fail(
                    predicate,
                    "E_COLLECTION_JOIN_TYPE",
                    "join keys have different nominal types or resources",
                );
                return None;
            }
            children.extend([left_root, right_root]);
            equalities.push(JoinEquality {
                left: left_origin.clone(),
                right: right_origin.clone(),
                value_type,
            });
            left_columns.insert(left_origin);
            right_columns.insert(right_origin);
        }
        let right_keys = self.relation_unique_keys(&right, &alias);
        let Some(proof) = right_keys.iter().find(|key| key.is_subset(&right_columns)) else {
            self.fail(
                predicate,
                "E_COLLECTION_JOIN_UNIQUE",
                "join must cover a complete unconditional right key",
            );
            return None;
        };
        let mut right_unique_key = proof
            .iter()
            .map(|(_, path)| path.clone())
            .collect::<Vec<_>>();
        right_unique_key.sort();
        let left_unique = safe_keys.iter().any(|key| key.is_subset(&left_columns));
        if left_unique {
            safe_keys.extend(right_keys);
        }
        let boolean = self.builtin("Boolean");
        let root = self.fact(at, boolean, children, Some(relation), None).1;
        self.state.join_facts.insert(
            root,
            JoinFact {
                relation,
                alias,
                equalities,
                right_unique_key,
                left_unique,
            },
        );
        Some(root)
    }

    fn join_origin(
        state: &mut State<'_, 'a>,
        at: &'a Value,
        bindings: &HashMap<String, RelationFact>,
        default: &str,
    ) -> Option<(String, Vec<String>)> {
        let mut path = plain_path(state, at)?;
        let alias = if path.first().is_some_and(|name| bindings.contains_key(name)) {
            path.remove(0)
        } else {
            default.to_owned()
        };
        if path.is_empty()
            && bindings.get(&alias).is_some_and(|binding| {
                state.context(binding.relation).is_some_and(|(symbol, _)| {
                    state.session.core.symbol(symbol).kind() == Kind::Target
                })
            })
        {
            path.push("@identity".into());
        }
        Some((alias, path))
    }

    fn join_equations(&mut self, at: &'a Value) -> Option<Vec<(&'a Value, &'a Value)>> {
        let g = self.state.session.core.grammar();
        let parts = nodes(at).collect::<Vec<_>>();
        if g.rule(at) == "comparison"
            && parts.len() == 2
            && child_tokens(at)
                .map(|t| t.text.as_str())
                .collect::<Vec<_>>()
                == vec!["=="]
        {
            return Some(vec![(parts[0], parts[1])]);
        }
        if matches!(g.rule(at), "boolean_sequence" | "grouped") {
            if parts
                .iter()
                .any(|part| g.rule(part) == "boolean_operator" && first_text(part) != Some("and"))
            {
                self.fail(
                    at,
                    "E_COLLECTION_JOIN",
                    "join needs conjunctions of field equality predicates",
                );
                return None;
            }
            let mut equations = Vec::new();
            for part in parts
                .into_iter()
                .filter(|part| g.rule(part) != "boolean_operator")
            {
                equations.extend(self.join_equations(part)?);
            }
            return Some(equations);
        }
        self.fail(
            at,
            "E_COLLECTION_JOIN",
            "join needs conjunctions of field equality predicates",
        );
        None
    }
}
