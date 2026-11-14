//! Query row binding, projection contracts and key lineage.
use super::relations::plain_path;
use super::*;
use crate::cst::{first_text, has_token};
use std::collections::HashMap;

impl<'r, 's, 'a> RuntimeChecker<'r, 's, 'a> {
    pub(in crate::application_report) fn relation_query(
        &mut self,
        at: &'a Value,
        output: Option<TermId>,
        output_key: &[Vec<String>],
    ) -> Option<(TermId, usize)> {
        let g = self.state.session.core.grammar();
        if g.rule(at) == "query_block" {
            let parts = nodes(at).collect::<Vec<_>>();
            if parts.len() != 1 {
                self.fail(
                    at,
                    "E_COLLECTION_QUERY",
                    "query requires one relation selection",
                );
                return None;
            }
            return self.relation_query(parts[0], output, output_key);
        }
        if !matches!(g.rule(at), "query_clauses" | "query_selection") {
            self.fail(
                at,
                "E_COLLECTION_QUERY",
                "query requires a relation selection or from clause",
            );
            return None;
        }
        let joined = nodes(at).any(|node| g.rule(node) == "join_clause");
        let typed_collection = output.is_some() || joined;
        let before = self.state.diagnostics.attempted_epoch();
        let pending = self.state.defer_epoch;
        let source = nodes(at).next()?;
        let relation = self.state.resolve(source, self.scope, self.environment)?;
        let input = self
            .state
            .relation_fact_for(self.owner, self.environment, relation, source)?;
        self.state
            .usage_edge(self.owner, self.environment, relation, source);
        let (_, source_root) = self.fact(source, input.row, vec![], Some(relation), None);
        let mut children = vec![source_root];
        let mut query_joins = Vec::new();
        let mut filters = Vec::new();
        let mut projection = Vec::new();
        let mut key_preservation = Vec::new();
        let alias = g
            .first(at, "name")
            .and_then(first_text)
            .unwrap_or("row")
            .to_owned();
        let mut bindings = HashMap::from([(alias.clone(), input.clone())]);
        let mut safe_keys = self.relation_unique_keys(&input, &alias);
        let saved = self.locals.clone();
        let saved_relations = self.relation_locals.clone();
        let input_row = self
            .state
            .resource_shape_type(input.row, input.row_environment);
        let binding = if typed_collection {
            relation
        } else {
            input_row
        };
        self.bind_relation(alias.clone(), at, binding, input_row);
        if let Some((record, row_env)) = self.state.context(input_row) {
            if let Some(scope) = self.state.session.core.symbol(record).members() {
                let mut fields = self
                    .state
                    .session
                    .core
                    .names(scope)
                    .iter()
                    .map(|(name, symbol)| (name.to_owned(), symbol))
                    .collect::<Vec<_>>();
                if let Some((target, _)) = self.state.context(relation) {
                    if self.state.session.core.symbol(target).kind() == Kind::Target {
                        if let Some(own) = self.state.session.core.symbol(target).members() {
                            for (name, symbol) in self.state.session.core.names(own).iter() {
                                if self.state.session.core.symbol(symbol).kind() == Kind::Field {
                                    if let Some(existing) =
                                        fields.iter_mut().find(|(key, _)| key == name)
                                    {
                                        existing.1 = symbol;
                                    } else {
                                        fields.push((name.to_owned(), symbol));
                                    }
                                }
                            }
                        }
                    }
                }
                let env = if row_env == self.state.session.store.empty_environment() {
                    input.row_environment
                } else {
                    row_env
                };
                for (name, field) in fields {
                    if self.locals.contains_key(&name) {
                        continue;
                    }
                    let view = self.state.session.core.symbol(field);
                    if view.kind() != Kind::Field {
                        continue;
                    }
                    let optional = view
                        .origin
                        .node()
                        .is_some_and(|node| self.state.field_optional(node));
                    let field_scope = view.scope;
                    let typed = view.declaration().and_then(|d| d.declared_type);
                    if let Some(typed) = typed {
                        if let (Some(ty), Some(reference)) =
                            (self.state.resolve_type(typed, field_scope, env), {
                                let answer = self.state.session.resolve_member_scheduled(
                                    binding,
                                    &name,
                                    at,
                                    self.scope,
                                    self.environment,
                                );
                                self.state.observe_resolution(at, self.scope, answer)
                            })
                        {
                            let ty = if optional { self.optional_type(ty) } else { ty };
                            self.bind_relation(name, at, reference, ty);
                        }
                    }
                }
            }
        }
        for clause in nodes(at).skip(1) {
            match g.rule(clause) {
                "name" | "projections" => {}
                "join_clause" => {
                    if let Some(root) =
                        self.relation_join(clause, &mut bindings, &alias, &mut safe_keys)
                    {
                        if let Some(join) = self.state.join_facts.get(&root).cloned() {
                            query_joins.push(join);
                        }
                        children.push(root);
                    }
                }
                "ordering" | "paging" => self.fail(
                    clause,
                    "E_COLLECTION_QUERY",
                    "collection ordering and paging contracts are not yet checked",
                ),
                _ => {
                    let result = if typed_collection {
                        self.collection_boolean(clause)
                    } else {
                        self.expression(clause)
                    };
                    if let Some((_, root)) = result {
                        filters.push(root);
                        children.push(root);
                    }
                }
            }
        }
        if output.is_some() && has_token(at, "bounded") {
            self.fail(
                at,
                "E_COLLECTION_QUERY",
                "view bounds are outside the admitted subset",
            );
        }
        if self.state.session.core.symbol(self.owner).kind() == Kind::Question {
            let words = descendant_tokens(at)
                .map(|token| token.text.as_str())
                .collect::<Vec<_>>();
            let bound = words
                .windows(2)
                .find(|pair| pair[0] == "bounded")
                .and_then(|pair| pair[1].parse::<usize>().ok());
            if !bound.is_some_and(|bound| bound > 0) {
                self.fail(
                    at,
                    "E_COLLECTION_LIVE_BOUND",
                    "live collection reads require a positive bounded limit",
                );
            }
        }
        let projections = g.first(at, "projections");
        let mut mapped = HashMap::new();
        let result = if let Some(output) = output {
            let output = self.state.resource_shape_type(output, self.environment);
            let (record, selected_env) = self.state.context(output)?;
            let row_env = if selected_env == self.state.session.store.empty_environment() {
                self.environment
            } else {
                selected_env
            };
            let scope = self.state.session.core.symbol(record).members()?;
            let fields = self
                .state
                .session
                .core
                .names(scope)
                .iter()
                .filter(|(_, symbol)| self.state.session.core.symbol(*symbol).kind() == Kind::Field)
                .map(|(name, symbol)| (name.to_owned(), symbol))
                .collect::<HashMap<_, _>>();
            if let Some(projections) = projections {
                for item in g.named(projections, "projection_item") {
                    let parts = nodes(item).collect::<Vec<_>>();
                    let Some(label) = parts.first().and_then(|path| plain_path(self.state, path))
                    else {
                        self.fail(
                            item,
                            "E_COLLECTION_PROJECTION",
                            "projection labels need plain field names",
                        );
                        continue;
                    };
                    if label.len() != 1 || mapped.contains_key(&label[0]) {
                        self.fail(
                            item,
                            "E_COLLECTION_PROJECTION",
                            "projection labels must be distinct output fields",
                        );
                        continue;
                    }
                    let name = label[0].clone();
                    let rhs = *parts.last()?;
                    mapped.insert(name.clone(), rhs);
                    let Some(field) = fields.get(&name).copied() else {
                        self.fail(
                            item,
                            "E_COLLECTION_PROJECTION",
                            "projection contains an undeclared output field",
                        );
                        continue;
                    };
                    let view = self.state.session.core.symbol(field);
                    let optional = view
                        .origin
                        .node()
                        .is_some_and(|node| self.state.field_optional(node));
                    let Some(typed) = view.declaration().and_then(|d| d.declared_type) else {
                        continue;
                    };
                    let Some(expected) = self.state.resolve_type(typed, view.scope, row_env) else {
                        continue;
                    };
                    let expected = if optional {
                        self.optional_type(expected)
                    } else {
                        expected
                    };
                    if let Some((actual, root)) = self.collection_value(rhs, expected) {
                        if !self
                            .state
                            .collection_assignable(actual, expected, rhs, row_env)
                        {
                            self.fail(
                                rhs,
                                "E_COLLECTION_PROJECTION_TYPE",
                                "projection field has a different declared type",
                            );
                        }
                        self.collection_expression(root);
                        let selected = self.state.session.resolve_member_scheduled(
                            output,
                            &name,
                            item,
                            self.scope,
                            self.environment,
                        );
                        let declaration = self.state.observe_resolution(item, self.scope, selected);
                        projection.push(ProjectionFact {
                            field: name,
                            expression: root,
                            value_type: expected,
                            declaration,
                        });
                        children.push(root);
                    }
                }
                if mapped.len() != fields.len()
                    || fields.keys().any(|name| !mapped.contains_key(name))
                {
                    self.fail(
                        projections,
                        "E_COLLECTION_PROJECTION",
                        "projection must provide every output field exactly once",
                    );
                }
                let mut origins = HashSet::new();
                for path in output_key {
                    if let Some(rhs) = path.first().and_then(|name| mapped.get(name)).copied() {
                        if let Some(mut origin) = plain_path(self.state, rhs) {
                            let source_alias = if origin
                                .first()
                                .is_some_and(|name| bindings.contains_key(name))
                            {
                                origin.remove(0)
                            } else {
                                alias.clone()
                            };
                            if origin.is_empty()
                                && bindings.get(&source_alias).is_some_and(|binding| {
                                    self.state.context(binding.relation).is_some_and(
                                        |(symbol, _)| {
                                            self.state.session.core.symbol(symbol).kind()
                                                == Kind::Target
                                        },
                                    )
                                })
                            {
                                origin.push("@identity".into());
                            }
                            origin.extend(path.iter().skip(1).cloned());
                            origins.insert((source_alias, origin));
                        }
                    }
                }
                if let Some(proof) = safe_keys
                    .iter()
                    .find(|key| !key.is_empty() && key.is_subset(&origins))
                {
                    key_preservation = proof.iter().cloned().collect();
                    key_preservation.sort();
                } else {
                    self.fail(
                        projections,
                        "E_COLLECTION_KEY_PRESERVATION",
                        "output key does not preserve a proven input key",
                    );
                }
            } else {
                self.fail(
                    at,
                    "E_COLLECTION_PROJECTION",
                    "view requires an explicit show projection",
                );
            }
            output
        } else if let Some(projected) = projections {
            if joined
                || g.named(projected, "projection_item")
                    .any(|item| has_token(item, "="))
            {
                let (row, fields) =
                    self.inferred_query_projection(at, relation, projected, joined, &mut children)?;
                projection = fields;
                row
            } else {
                for item in g.named(projected, "projection_item") {
                    if let Some(rhs) = nodes(item).last() {
                        if let Some((_, root)) = self.expression(rhs) {
                            children.push(root);
                        }
                    }
                }
                input.row
            }
        } else {
            input.row
        };
        let mut local_slots = self
            .locals
            .iter()
            .filter(|(name, slot)| {
                !saved
                    .get(*name)
                    .is_some_and(|old| std::ptr::eq(old.syntax, slot.syntax))
            })
            .map(|(name, slot)| {
                (
                    name.clone(),
                    slot.clone(),
                    self.relation_locals.get(name).map(|(binding, _)| *binding),
                )
            })
            .collect::<Vec<_>>();
        local_slots.sort_by(|(left_name, left, _), (right_name, right, _)| {
            position(left.syntax)
                .cmp(&position(right.syntax))
                .then_with(|| left_name.cmp(right_name))
        });
        self.locals = saved;
        self.relation_locals = saved_relations;
        if self.state.diagnostics.attempted_epoch() != before || self.state.defer_epoch != pending {
            return None;
        }
        let result = self.fact(at, result, children.clone(), Some(relation), None);
        let mut locals = Vec::new();
        for (name, slot, binding) in local_slots {
            let binder_root = children
                .iter()
                .copied()
                .find(|root| {
                    self.state
                        .runtime_facts
                        .get(*root)
                        .is_some_and(|fact| std::ptr::eq(fact.syntax, slot.syntax))
                })
                .unwrap_or(result.1);
            if let Some(local) = self.state.retain_query_local(
                self.owner,
                self.scope,
                self.environment,
                slot.syntax,
                &name,
                slot.ty,
                binding,
                binder_root,
            ) {
                locals.push(local);
            }
        }
        self.state.query_facts.insert(
            result.1,
            QueryFact {
                result_row: result.0,
                locals,
                from_relation: relation,
                alias,
                joins: query_joins,
                filters,
                projection,
                key_preservation,
            },
        );
        Some(result)
    }
}
