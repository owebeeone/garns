//! Source registration and selected-body environments. Primaries and candidates
//! retain their authored scopes; matching never mutates the syntax or those scopes.

use super::resolve::Answer;
use super::*;
use crate::cst::{child_tokens, children, nodes};
use crate::declarations::kinds::Kind;
use crate::declarations::model::{Entity, FileId, Id, Origin, ScopeId, SymbolId};
use crate::intern::{Map, map};
use garns_syntax::Value;

impl<'a> Session<'a> {
    pub fn register_specializations(&mut self) -> Answer<()> {
        if self.registered {
            return self.registration_failure.clone().map_or(Ok(()), Err);
        }
        let Some((at, scope, _)) = self.core.specialization_sources().first().copied() else {
            self.registered = true;
            return Ok(());
        };
        if self.source_active {
            return self.fail(
                "E_INTERNAL",
                "registration must be requested from the current scheduler",
                at,
                scope,
            );
        }
        let site = self.source_site(at, scope);
        let environment = self.store.empty_environment();
        self.run_source(
            super::retained_selection::source_task::Source::Registration(site),
            environment,
        )
        .map(|_| ())
    }

    /// Declaration collection and validation only; family and pattern evaluation
    /// are dependencies of the caller, not hidden recursive evaluation here.
    pub(super) fn prepare_specialization(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        file: FileId,
        symbol: SymbolId,
    ) -> Answer<(SymbolId, Vec<(&'a Value, ScopeId, FileId)>)> {
        let header = self.core.grammar().first(node, "type_ref").unwrap_or(node);
        let primary = self.core.symbol(symbol);
        let written_kind = child_tokens(node).find_map(|t| match t.text.as_str() {
            "module" => Some(Kind::Module),
            "world" => Some(Kind::World),
            "type" => Some(Kind::Type),
            "intent" => Some(Kind::Intent),
            "record" => Some(Kind::Record),
            "trait" => Some(Kind::Trait),
            "value" => Some(Kind::ValueType),
            "alias" => Some(Kind::NameAlias),
            "build" => Some(Kind::Build),
            "deployment" => Some(Kind::Deployment),
            "recipe" => Some(Kind::Recipe),
            "profile" => Some(Kind::Profile),
            "concept" => Some(Kind::Concept),
            _ => None,
        });
        if written_kind != Some(primary.kind()) || primary.formals.is_empty() {
            return self.fail(
                "E_SPECIALIZATION_FAMILY",
                "specialization needs a matching template family definition",
                header,
                scope,
            );
        }
        if !matches!(primary.origin, Origin::Node { file: owner, .. } if owner == file) {
            return self.fail("E_SPECIALIZATION_OWNER", "this implementation requires candidates in the family owning package; imported aliases preserve ownership", node, scope);
        }
        let (candidate, nested) = self
            .core
            .collect_specialization(node, scope, file, symbol)
            .map_err(|e| self.diagnostic(Failure::new("E_INTERNAL", e.what), node, scope))?;
        if self.guard_expression(candidate, true)?.is_some() {
            return self.fail(
                "E_TEMPLATE_REQUIREMENT",
                "requires all is permitted only on a primary declaration",
                node,
                scope,
            );
        }
        self.guard_expression(candidate, false)?;
        Ok((candidate, nested))
    }

    pub(super) fn finish_specialization(
        &mut self,
        node: &'a Value,
        symbol: SymbolId,
        candidate: SymbolId,
        pattern_arguments: PackId,
    ) -> Answer<()> {
        let g = self.core.grammar();
        let members = self.core.symbol(candidate).members().unwrap();
        let pattern = self.store.intern(Term::Pack(pattern_arguments));
        let used = self.deduced_variables(pattern);
        let free = self.core.symbol(candidate).formals.clone();
        let unused: Vec<_> = free.iter().filter(|&&formal| {
            matches!(&self.core.symbol(formal).entity, Entity::Formal(view) if view.default.is_none()) && !used.contains_key(&formal)
        }).map(|&formal| self.core.symbol(formal).name.clone()).collect();
        if !unused.is_empty() {
            return self.fail(
                "E_UNBOUND_SPECIALIZATION_PARAMETER",
                format!(
                    "free parameters not deducible from pattern: {}",
                    unused.join(", ")
                ),
                node,
                members,
            );
        }
        let guards: Vec<_> = nodes(node)
            .filter(|n| {
                matches!(
                    g.rule(n),
                    "template_requires_clause" | "template_requires_all_clause"
                )
            })
            .collect();
        let (pattern_key, variables) = self
            .store
            .pattern_key_with_variables(pattern)
            .map_err(|failure| self.diagnostic(failure, node, members))?;
        // Admission constraints distinguish otherwise alpha-equivalent value
        // patterns. Normalize their formal references with the same numbering
        // as the pattern and explicit guards.
        let mut variables = variables;
        for &formal in &free {
            let next = variables.len() as u32;
            variables.entry(formal).or_insert(next);
        }
        let mut guard_key = self.guard_key(&guards, &free, variables.clone());
        let mut constraints: Vec<_> = free
            .iter()
            .filter_map(|&formal| {
                let Entity::Formal(view) = &self.core.symbol(formal).entity else {
                    return None;
                };
                view.constraint
                    .map(|constraint| (variables[&formal], constraint))
            })
            .collect();
        constraints.sort_unstable_by_key(|&(ordinal, _)| ordinal);
        for (ordinal, constraint) in constraints {
            guard_key.push((usize::MAX, format!("<constraint:{ordinal}>")));
            guard_key.extend(self.guard_key(&[constraint], &free, variables.clone()));
        }
        let duplicate = self
            .registries
            .entry(symbol)
            .or_default()
            .register_normalized(
                Candidate {
                    id: candidate.index() as u32,
                    pattern,
                },
                pattern_key,
                guard_key,
            );
        if let Some(first) = duplicate {
            let mut diagnostic = self.diagnostic(
                Failure::new(
                    "E_DUPLICATE_SPECIALIZATION",
                    format!(
                        "equivalent specialization patterns for {}",
                        self.core.symbol(symbol).name
                    ),
                ),
                node,
                members,
            );
            diagnostic.related = vec![
                self.core.note(SymbolId::from_index(first as usize)),
                self.core.note(symbol),
            ];
            return Err(diagnostic);
        }
        Ok(())
    }

    fn deduced_variables(&self, term: TermId) -> Map<SymbolId, ()> {
        let mut used = map();
        let mut visited = map();
        let mut pending = vec![term];
        while let Some(term) = pending.pop() {
            if visited.insert(term, ()).is_some() {
                continue;
            }
            match self.store.term(term) {
                Term::Declared {
                    reference,
                    target,
                    transparent,
                } => pending.push(if *transparent { *target } else { *reference }),
                Term::Variable { symbol, .. }
                | Term::FamilyVariable { symbol, .. }
                | Term::DependentPack(symbol) => {
                    used.insert(*symbol, ());
                }
                Term::Application {
                    family, arguments, ..
                } => {
                    pending.push(*family);
                    pending.extend(self.store.elements(*arguments));
                }
                Term::Pack(elements) => pending.extend(self.store.elements(*elements)),
                Term::Sequence { fixed, tail } => {
                    pending.extend(self.store.elements(*fixed));
                    pending.extend(tail.iter().copied());
                }
                // Member paths are non-deduced; P0-1 rule 4 is a declaration error.
                Term::Member { .. } => {}
                _ => {}
            }
        }
        used
    }

    fn guard_key(
        &self,
        guards: &[&Value],
        formals: &[SymbolId],
        mut variables: Map<SymbolId, u32>,
    ) -> Vec<(usize, String)> {
        let names: Map<&str, usize> = formals
            .iter()
            .map(|&symbol| {
                let next = variables.len() as u32;
                let index = *variables.entry(symbol).or_insert(next);
                (self.core.symbol(symbol).name.as_str(), index as usize)
            })
            .collect();
        let g = self.core.grammar();
        let mut result = Vec::new();
        let mut pending: Vec<(&Value, bool)> =
            guards.iter().rev().map(|&node| (node, false)).collect();
        while let Some((node, root)) = pending.pop() {
            match node {
                Value::Token(token) => {
                    let text = if root {
                        names
                            .get(token.text.as_str())
                            .map(|i| format!("<formal:{i}>"))
                            .unwrap_or_else(|| token.text.clone())
                    } else {
                        token.text.clone()
                    };
                    result.push((token.kind, text));
                }
                Value::Tree(_) => {
                    let reference = matches!(g.rule(node), "path" | "identifier");
                    for (i, child) in children(node).iter().enumerate().rev() {
                        pending.push((child, root || (reference && i == 0)));
                    }
                }
            }
        }
        result
    }
}
