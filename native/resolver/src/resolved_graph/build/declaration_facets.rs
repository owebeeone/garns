//! Publish retained declaration clauses and creation attachments, without new
//! semantic requests or reconstructing a template binding association.
use super::*;
use std::collections::{BTreeMap, BTreeSet};

impl<'a> Builder<'_, 'a> {
    pub(super) fn finalize_declaration_facets(&mut self) -> Result<(), Error> {
        let mut completed = BTreeSet::new();
        loop {
            let mut pending = self
                .checked_declarations
                .iter()
                .map(|(&(symbol, environment), &node)| (node, symbol, environment))
                .filter(|&(node, _, _)| !completed.contains(&node))
                .collect::<Vec<_>>();
            pending.sort_by_key(|&(node, _, _)| node);
            if pending.is_empty() {
                self.finalize_creation_scopes()?;
                if self
                    .checked_declarations
                    .values()
                    .all(|node| completed.contains(node))
                {
                    break;
                }
                continue;
            }
            for (node, symbol, environment) in pending {
                completed.insert(node);
                if self.declaration_requirements.contains_key(&node) {
                    continue;
                }
                let source = self.session.core.symbol(symbol);
                let grammar = self.session.core.grammar();
                let has_clauses = source.origin.node().is_some_and(|at| {
                    grammar.first(at, "template_requires_all_clause").is_some()
                        || grammar.first(at, "template_requires_clause").is_some()
                        || grammar.rule(at) == "specialization_decl"
                });
                let Some(facts) = self.checked_facts.get(&(symbol, environment)).cloned() else {
                    if !has_clauses {
                        self.declaration_requirements.insert(node, Vec::new());
                        continue;
                    }
                    return Err(self.unsupported(
                        symbol,
                        "declaration clauses have no retained checked facts",
                    ));
                };
                let retained_clauses = facts.requirements.get(&(symbol, environment));
                if has_clauses && retained_clauses.is_none() {
                    return Err(self.unsupported(
                        symbol,
                        "declaration requirement has no retained actual frame",
                    ));
                }
                let clauses = retained_clauses.cloned().unwrap_or_default();
                let mut requirements = Vec::new();
                for (ordinal, requirement) in clauses.iter().enumerate() {
                    let source_owner = (requirement.owner, requirement.environment);
                    let previous_owner = self.expression_owners.insert(source_owner, node);
                    let expression = self.publish_expression_facet(
                        requirement.root,
                        &facts,
                        &mut map(),
                        &mut map(),
                        node,
                        SyntaxIdentity::Facet {
                            owner: node,
                            role: if requirement.family {
                                "family_requirement"
                            } else {
                                "local_requirement"
                            },
                            ordinal,
                        },
                    );
                    if let Some(previous) = previous_owner {
                        self.expression_owners.insert(source_owner, previous);
                    } else {
                        self.expression_owners.remove(&source_owner);
                    }
                    let expression = expression?;
                    let index = self.requirements.len();
                    self.requirements.push(RequirementNode {
                        role: if requirement.family {
                            "family"
                        } else {
                            "local"
                        },
                        expression,
                        origin: self
                            .declaration_facet_origin(requirement.syntax, requirement.owner),
                    });
                    requirements.push(index);
                }
                self.declaration_requirements.insert(node, requirements);
            }
        }
        Ok(())
    }

    fn finalize_creation_scopes(&mut self) -> Result<(), Error> {
        let instances = self
            .components
            .iter()
            .map(|(&instance, &node)| (node, instance))
            .collect::<BTreeMap<_, _>>();
        let attachments = self
            .checked_facts
            .values()
            .flat_map(|facts| {
                facts
                    .target_scopes
                    .iter()
                    .map(|(&instance, &fact)| (instance, fact))
            })
            .collect::<BTreeMap<_, _>>();
        let mut index = 0;
        while index < self.nodes.len() {
            let node = index;
            index += 1;
            if self.declaration_target_scopes.contains_key(&node) {
                continue;
            }
            let mut current = Some(node);
            let mut visited = BTreeSet::new();
            let mut instance = None;
            while let Some(owner) = current {
                if !visited.insert(owner) {
                    return Err(error(
                        "E_GRAPH_FORMAT",
                        "cyclic attachment declaration ownership",
                        None,
                    ));
                }
                if let Some(&actual) = instances.get(&owner) {
                    instance = Some(actual);
                    break;
                }
                // Contextual and occurrence views delegate their actual
                // declaration instance rather than borrowing the role owner.
                if let Some(links) = self.v2_state.metadata.reference_links.get(owner) {
                    if let Some(canonical) = links.semantic_reference.or(links.referent) {
                        current = Some(canonical);
                        continue;
                    }
                }
                if let Some(view) = self.v2_state.metadata.namespace_view(owner) {
                    if let Some(underlying) = self.v2_state.metadata.views[view].projection_of {
                        current = Some(self.v2_state.metadata.views[underlying].facade);
                        continue;
                    }
                }
                current = self.nodes[owner].context.identity_owner;
            }
            let mut ancestors = Vec::new();
            let mut visited = BTreeSet::new();
            while let Some(actual) = instance {
                if !visited.insert(actual) {
                    return Err(error(
                        "E_GRAPH_FORMAT",
                        "cyclic creation role-owner ancestry",
                        None,
                    ));
                }
                ancestors.push(actual);
                instance = self.session.store.instance_key(actual).role_owner;
            }
            ancestors.reverse();
            let mut scopes = Vec::new();
            for actual in ancestors {
                let fact = attachments
                    .get(&actual)
                    .copied()
                    .or_else(|| self.session.creation_attachment(actual).copied());
                let Some(fact) = fact else {
                    continue;
                };
                if fact.instance != actual {
                    return Err(self.unsupported(
                        fact.creation,
                        "creation attachment has mismatched actual instance",
                    ));
                }
                let key = self.session.store.instance_key(actual);
                let module = self.v2_target(fact.module, fact.creation, key.environment)?;
                let mut sites = self
                    .session
                    .store
                    .creation_sites(key.creation)
                    .collect::<Vec<_>>();
                sites.reverse();
                scopes.push(Attachment {
                    module,
                    owner_path: sites
                        .into_iter()
                        .map(|site| self.session.core.symbol(site).name.clone())
                        .collect(),
                    origin: self.declaration_facet_origin(fact.clause, fact.creation),
                });
            }
            self.declaration_target_scopes.insert(node, scopes);
        }
        Ok(())
    }

    fn declaration_facet_origin(&self, syntax: &Value, owner: SymbolId) -> Option<Origin> {
        let span = match syntax {
            Value::Tree(tree) => tree.span?,
            Value::Token(token) => token.span,
        };
        Some(Origin {
            file: self
                .session
                .core
                .scope_file(self.session.core.symbol(owner).scope)
                .to_owned(),
            line: span.start.line,
            column: span.start.column,
            end_line: Some(span.end.line),
            end_column: Some(span.end.column),
        })
    }
}
