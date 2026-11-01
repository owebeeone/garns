//! Source registration and selected-body environments. Primaries and candidates
//! retain their authored scopes; matching never mutates the syntax or those scopes.

use super::capture_uses::{CandidateDecision, CandidateState, SelectionDecision, SelectionOutcome};
use super::resolve::{Answer, category};
use super::*;
use crate::cst::{child_tokens, children, nodes};
use crate::declarations::kinds::{Kind, Visibility};
use crate::declarations::model::{Entity, FileId, Id, Origin, ScopeId, SymbolId};
use crate::declarations::references::{Step, spine};
use crate::intern::{Map, map};
use garns_syntax::Value;

impl<'a> Session<'a> {
    pub fn register_specializations(&mut self) -> Answer<()> {
        if self.registered {
            return self.registration_failure.clone().map_or(Ok(()), Err);
        }
        // Registration can be called without any document-level expression.
        // The first specialization supplies an authored anchor for the fence.
        if self.source_active {
            if let Some((at, scope, _)) = self.core.specialization_sources().first().copied() {
                return self.fail(
                    "E_SCHEDULER_UNSUPPORTED",
                    "recursive registration is not migrated",
                    at,
                    scope,
                );
            }
        }
        let table = if self.retained_active > 0 {
            &mut self.route_audit.in_task
        } else {
            &mut self.route_audit.root
        };
        *table.entry("registration").or_default() += 1;
        // Complete the pass and retain every declaration error. Public resolution
        // still reports the failure on later calls; a failed declaration never
        // becomes an accepted program merely because registration has run once.
        let mut pending = std::collections::VecDeque::from(self.core.specialization_sources());
        while let Some((node, scope, file)) = pending.pop_front() {
            match self.register_one(node, scope, file) {
                Ok(nested) => {
                    pending.extend(nested);
                }
                Err(diagnostic) => {
                    if self.registration_failure.is_none() {
                        self.registration_failure = Some(diagnostic.clone());
                    }
                    self.registration_diagnostics.push(diagnostic);
                }
            }
        }
        self.registered = true;
        self.registration_failure.clone().map_or(Ok(()), Err)
    }

    fn register_one(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        file: FileId,
    ) -> Answer<Vec<(&'a Value, ScopeId, FileId)>> {
        let g = self.core.grammar();
        let header = g.first(node, "type_ref").ok_or_else(|| {
            self.diagnostic(
                Failure::new("E_INTERNAL", "specialization without a header"),
                node,
                scope,
            )
        })?;
        let Some(mut view) = spine(g, header)
            .map_err(|e| self.diagnostic(Failure::new("E_INTERNAL", e.message), e.at, scope))?
        else {
            return self.fail(
                "E_SPECIALIZATION_FAMILY",
                "specialization header requires an applied family",
                header,
                scope,
            );
        };
        let Some(Step::Bracket { arguments, .. }) = view.steps.pop() else {
            return self.fail(
                "E_SPECIALIZATION_FAMILY",
                "specialization header requires an applied family",
                header,
                scope,
            );
        };
        let empty = self.store.empty_environment();
        let mut family = if let Some(name) = view.name {
            let symbol = self.core.lookup(name, scope).ok_or_else(|| {
                self.diagnostic(
                    Failure::new("E_NAME", format!("unresolved identifier {name}")),
                    header,
                    scope,
                )
            })?;
            self.symbol_term(symbol, empty, view.root, scope, 0)?
        } else {
            self.resolve_at(view.root, scope, empty, 0)?
        };
        for step in view.steps {
            match step {
                Step::Member { at, name } => {
                    family = self.member(family, name, empty, at, scope, 0)?;
                }
                _ => {
                    return self.fail(
                        "E_SPECIALIZATION_FAMILY",
                        "specialization owner must be an unapplied family",
                        header,
                        scope,
                    );
                }
            }
        }
        let family = self.store.unalias(family);
        let Term::Family {
            symbol, signature, ..
        } = *self.store.term(family)
        else {
            return self.fail(
                "E_SPECIALIZATION_FAMILY",
                "specialization needs a matching template family definition",
                header,
                scope,
            );
        };
        let (candidate, nested) = self.prepare_specialization(node, scope, file, symbol)?;
        let members = self.core.symbol(candidate).members().unwrap();
        let pattern_arguments = self.pattern_arguments(signature, &arguments, members, node, 0)?;
        self.finish_specialization(node, symbol, candidate, pattern_arguments)?;
        Ok(nested)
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

    fn pattern_arguments(
        &mut self,
        signature: SignatureId,
        arguments: &[&'a Value],
        scope: ScopeId,
        at: &'a Value,
        depth: usize,
    ) -> Answer<PackId> {
        self.budget(depth, at, scope)?;
        let signature = self.store.signature_of(signature).clone();
        let fixed = signature.fixed_len();
        if arguments.len() < fixed || (!signature.has_pack() && arguments.len() != fixed) {
            return self.fail(
                "E_SPECIALIZATION_ARITY",
                "specialization pattern must name every family parameter",
                at,
                scope,
            );
        }
        let mut result = Vec::with_capacity(signature.formals.len());
        let mut context = map();
        for (i, formal) in signature.formals.iter().enumerate() {
            if formal.slot == Slot::Pack {
                let mut prefix = Vec::new();
                let mut tail = None;
                for (offset, &node) in arguments[i..].iter().enumerate() {
                    if self.core.grammar().is(node, "pack_expansion") {
                        if tail.is_some() || offset + i + 1 != arguments.len() {
                            return self.fail(
                                "E_PACK_PATTERN",
                                "a sequence pattern has at most one trailing pack",
                                node,
                                scope,
                            );
                        }
                        let child = nodes(node).next().ok_or_else(|| {
                            self.diagnostic(
                                Failure::new("E_INTERNAL", "empty expansion"),
                                node,
                                scope,
                            )
                        })?;
                        let pack = self.pattern(child, scope, depth + 1)?;
                        if !matches!(self.store.term(pack), Term::DependentPack(_)) {
                            return self.fail(
                                "E_PACK_PATTERN",
                                "a sequence tail must be a bare pack formal",
                                node,
                                scope,
                            );
                        }
                        tail = Some(pack);
                    } else {
                        prefix.push(self.pattern(node, scope, depth + 1)?);
                    }
                }
                let fixed = self.store.pack(prefix);
                result.push(self.store.intern(Term::Sequence { fixed, tail }));
            } else {
                let mut slot = formal.slot.clone();
                if let Slot::Fixed {
                    constraint: Some(ty),
                    ..
                } = &mut slot
                {
                    *ty = self
                        .store
                        .substitute(*ty, &context)
                        .map_err(|e| self.diagnostic(e, arguments[i], scope))?;
                }
                let expected = match &slot {
                    Slot::Fixed {
                        domain,
                        constraint: Some(ty),
                        ..
                    } if *domain == Domain::only(Category::Value) => self.constant_type(*ty),
                    _ => None,
                };
                let reference = spine(self.core.grammar(), arguments[i])
                    .map_err(|e| {
                        self.diagnostic(Failure::new("E_INTERNAL", e.message), e.at, scope)
                    })?
                    .is_some();
                let formed = if expected.is_some() && !reference {
                    self.constant(
                        arguments[i],
                        scope,
                        self.store.empty_environment(),
                        expected,
                        depth + 1,
                    )
                } else {
                    self.pattern(arguments[i], scope, depth + 1)
                };
                let term = match formed {
                    Err(error)
                        if rules::untyped_empty_list(error.code, &error.message)
                            && matches!(&slot, Slot::Fixed { constraint: Some(ty), .. } if self.store.contains_dependent(*ty)) =>
                    {
                        self.defer_constant(arguments[i], scope, self.store.empty_environment())
                    }
                    other => other?,
                };
                let term = self.store.unalias(term);
                self.store.admit(&slot, term).map_err(|failure| {
                    let failure = rules::specialization_pattern_failure(failure);
                    self.diagnostic(failure, arguments[i], scope)
                })?;
                context.insert(formal.symbol, term);
                result.push(term);
            }
        }
        Ok(self.store.pack(result))
    }

    fn pattern(&mut self, node: &'a Value, scope: ScopeId, depth: usize) -> Answer<TermId> {
        self.budget(depth, node, scope)?;
        let g = self.core.grammar();
        let Some(view) = spine(g, node)
            .map_err(|e| self.diagnostic(Failure::new("E_INTERNAL", e.message), e.at, scope))?
        else {
            return self.constant(node, scope, self.store.empty_environment(), None, depth);
        };
        let empty = self.store.empty_environment();
        let mut term = if let Some(name) = view.name {
            let symbol = self.core.lookup(name, scope).ok_or_else(|| {
                self.diagnostic(
                    Failure::new("E_NAME", format!("unresolved identifier {name}")),
                    node,
                    scope,
                )
            })?;
            self.symbol_term(symbol, empty, view.root, scope, depth)?
        } else {
            self.pattern(view.root, scope, depth + 1)?
        };
        term = self.store.unalias(term);
        for (step_index, step) in view.steps.into_iter().enumerate() {
            match step {
                Step::Member { at, name } => {
                    term = self.member(term, name, empty, at, scope, depth + 1)?;
                }
                Step::Bracket { at, arguments } => {
                    if let Term::FamilyVariable { signature, .. } = *self.store.term(term) {
                        let arguments =
                            self.pattern_arguments(signature, &arguments, scope, at, depth + 1)?;
                        term = self.store.intern(Term::Application {
                            family: term,
                            arguments,
                            category: Category::Module,
                        });
                        continue;
                    }
                    let Term::Family {
                        symbol,
                        signature,
                        environment: outer,
                    } = *self.store.term(term)
                    else {
                        return self.fail(
                            "E_SPECIALIZATION_PATTERN",
                            "nested pattern requires a family receiver",
                            at,
                            scope,
                        );
                    };
                    let arguments =
                        self.pattern_arguments(signature, &arguments, scope, at, depth + 1)?;
                    let category =
                        category(self.core.symbol(symbol).kind()).unwrap_or(Category::Module);
                    term = self.store.intern(Term::Application {
                        family: term,
                        arguments,
                        category,
                    });
                    match self.core.symbol(symbol).kind() {
                        Kind::Type if !self.store.contains_dependent(term) => {
                            term = self.pattern_prefix(
                                node,
                                scope,
                                self.store.empty_environment(),
                                step_index + 1,
                                depth + 1,
                            )?;
                        }
                        Kind::NameAlias => {
                            let resolved = self.pattern_prefix(
                                node,
                                scope,
                                self.store.empty_environment(),
                                step_index + 1,
                                depth + 1,
                            )?;
                            let resolved = self.store.unalias(resolved);
                            if !self.store.requires_replay(resolved) {
                                term = resolved;
                                continue;
                            }
                            let pointer = node as *const Value as usize;
                            let syntax = *self.syntax_index.entry(pointer).or_insert_with(|| {
                                let id = self.syntax_nodes.len() as u32;
                                self.syntax_nodes.push((node, scope));
                                id
                            });
                            term = self.store.intern(Term::PendingReference {
                                syntax,
                                steps: (step_index + 1) as u32,
                                template: term,
                            });
                        }
                        Kind::Type if self.registries.contains_key(&symbol) => {
                            let pointer = node as *const Value as usize;
                            let syntax = *self.syntax_index.entry(pointer).or_insert_with(|| {
                                let id = self.syntax_nodes.len() as u32;
                                self.syntax_nodes.push((node, scope));
                                id
                            });
                            term = self.store.intern(Term::PendingReference {
                                syntax,
                                steps: (step_index + 1) as u32,
                                template: term,
                            });
                        }
                        Kind::Type => {
                            let bindings = self
                                .store
                                .signature_of(signature)
                                .formals
                                .iter()
                                .zip(self.store.elements(arguments))
                                .map(|(formal, term)| (formal.symbol, term))
                                .collect();
                            let local = self.store.owned_environment(outer, symbol, bindings);
                            let target = self.alias(symbol, local, at, scope, depth + 1)?;
                            term = self.declared_type(term, target, symbol);
                        }
                        _ => {}
                    }
                }
                _ => {
                    return self.fail(
                        "E_SPECIALIZATION_PATTERN",
                        "unsupported deduction context",
                        node,
                        scope,
                    );
                }
            }
            term = self.store.unalias(term);
        }
        Ok(term)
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

    pub(super) fn select_body(
        &mut self,
        term: TermId,
        primary: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<(SymbolId, EnvironmentId)> {
        if let Some(&selected) = self.selected.get(&term) {
            return Ok(selected);
        }
        if let Some(failure) = self.retained_failure(term, at, scope) {
            return Err(failure);
        }
        if self.selecting.contains_key(&term) {
            return self.fail(
                "E_ALIAS_CYCLE",
                "cyclic specialization selection",
                at,
                scope,
            );
        }
        self.enter(at, scope)?;
        self.selecting.insert(term, ());
        let mut decision = SelectionDecision {
            primary,
            outcome: SelectionOutcome::Pending,
            candidates: Vec::new(),
        };
        let result =
            self.select_body_uncached(term, primary, environment, at, scope, &mut decision);
        if let Err(diagnostic) = &result {
            self.retain_selection_failure(term, diagnostic, at);
            if !matches!(
                decision.outcome,
                SelectionOutcome::Ambiguous(_) | SelectionOutcome::NoImplementation
            ) {
                decision.outcome = SelectionOutcome::HardFailure(diagnostic.code);
            }
        }
        self.store.counters.selection_records += 1;
        self.selection_decisions
            .insert(term, std::rc::Rc::new(decision));
        self.selecting.remove(&term);
        self.leave();
        if let Ok(selected) = &result {
            self.selected.insert(term, *selected);
        }
        result
    }

    fn select_body_uncached(
        &mut self,
        term: TermId,
        primary: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        decision: &mut SelectionDecision,
    ) -> Answer<(SymbolId, EnvironmentId)> {
        // A later binding can change which candidate is viable or most specific.
        // Keep the primary application open until its arguments are concrete.
        if self.store.contains_dependent(term) {
            return Ok((primary, environment));
        }
        if self.retained_selection_eligible(primary, term, environment)? {
            return self.select_body_retained(term, primary, environment, at, scope, decision);
        }
        self.route_selections.entry(primary).or_default().1 += 1;
        self.legacy_route("selection", at, scope)?;
        self.require_clause(primary, environment, true, at, scope)?;
        let Some(registry) = self.registries.get(&primary) else {
            if self
                .core
                .symbol(primary)
                .declaration()
                .is_some_and(|d| d.declaration_only)
            {
                decision.outcome = SelectionOutcome::NoImplementation;
                return self.fail(
                    "E_NO_SPECIALIZATION",
                    format!(
                        "no matching implementation for {}",
                        self.core.symbol(primary).name
                    ),
                    at,
                    scope,
                );
            }
            self.require_clause(primary, environment, false, at, scope)?;
            decision.outcome = SelectionOutcome::Primary;
            return Ok((primary, environment));
        };
        let candidates = registry.candidates().to_vec();
        let Term::Application { arguments, .. } = *self.store.term(term) else {
            return Ok((primary, environment));
        };
        let actual = self.store.intern(Term::Pack(arguments));
        let mut viable = Vec::new();
        let roots = self.core.symbol(primary).formals.clone();
        for &candidate in &candidates {
            let paths_before = self.guard_proofs.paths.len();
            let attempt = self.store.deduce_recorded(
                candidate.pattern,
                actual,
                &roots,
                &mut self.guard_proofs.paths,
            );
            let (deduction, matching, failure) = match attempt {
                Ok((deduction, matching)) => (deduction, matching, None),
                Err((failure, matching)) => (None, matching, Some(failure)),
            };
            self.store.counters.selection_candidates += 1;
            self.store.counters.selection_causes += matching.causes.len() as u64;
            self.store.counters.selection_paths +=
                (self.guard_proofs.paths.len() - paths_before) as u64;
            let candidate_record = decision.candidates.len();
            decision.candidates.push(CandidateDecision {
                candidate: SymbolId::from_index(candidate.id as usize),
                matching,
                state: CandidateState::PatternRejected,
                needed_for_choice: true,
                failure: failure.as_ref().map(|failure| failure.code),
            });
            if let Some(failure) = failure {
                return Err(self.diagnostic(failure, at, scope));
            }
            let Some(mut deduction) = deduction else {
                continue;
            };
            decision.candidates[candidate_record].state = CandidateState::AdmissionRejected;
            let mut valid = true;
            let captured_environment = self
                .bind_captures(
                    SymbolId::from_index(candidate.id as usize),
                    &mut deduction.captures,
                    environment,
                    at,
                    scope,
                )
                .map_err(|diagnostic| {
                    decision.candidates[candidate_record].failure = Some(diagnostic.code);
                    diagnostic
                })?;
            self.candidate_environments.insert(
                (term, SymbolId::from_index(candidate.id as usize)),
                captured_environment,
            );
            let Some(captured_environment) = captured_environment else {
                continue;
            };
            decision.candidates[candidate_record].state = CandidateState::ReplayRejected;
            for (pattern, actual) in deduction.checks {
                let substituted = self
                    .store
                    .substitute(pattern, &deduction.captures)
                    .map_err(|e| {
                        decision.candidates[candidate_record].failure = Some(e.code);
                        self.diagnostic(e, at, scope)
                    })?;
                let expected =
                    if let Term::PendingValue { syntax, .. } = *self.store.term(substituted) {
                        let (node, scope) = self.syntax_nodes[syntax as usize];
                        let expected = self
                            .constant_value(actual)
                            .map(|value| value.type_identity());
                        self.constant(node, scope, captured_environment, expected, 0)
                    } else {
                        self.replay_term(substituted, captured_environment, at, scope, 0)
                    }
                    .map_err(|diagnostic| {
                        decision.candidates[candidate_record].failure = Some(diagnostic.code);
                        diagnostic
                    })?;
                if !self.store.equivalent(expected, actual) {
                    valid = false;
                }
            }
            if !valid {
                continue;
            }
            decision.candidates[candidate_record].state = CandidateState::GuardRejected;
            if self
                .clauses(
                    SymbolId::from_index(candidate.id as usize),
                    captured_environment,
                    false,
                )
                .map_err(|diagnostic| {
                    decision.candidates[candidate_record].failure = Some(diagnostic.code);
                    diagnostic
                })?
                == Some(false)
            {
                continue;
            }
            decision.candidates[candidate_record].state = CandidateState::Viable;
            viable.push((candidate, deduction.captures));
        }
        let selection = self
            .store
            .rank(viable)
            .map_err(|e| self.diagnostic(e, at, scope))?;
        let selected = match selection {
            Selection::Unique {
                candidate,
                captures,
            } => {
                let symbol = SymbolId::from_index(candidate as usize);
                let selected_pattern = candidates
                    .iter()
                    .find(|c| c.id == candidate)
                    .expect("ranking returns a registered candidate")
                    .pattern;
                for (other, record) in candidates.iter().zip(&mut decision.candidates) {
                    if other.id == candidate {
                        continue;
                    }
                    // Ranking already established that each other viable candidate loses.
                    // A rejected candidate also cannot affect the winner if its declared
                    // pattern is strictly less specific. Compare declarations, never actuals.
                    let dominated = if record.state == CandidateState::Viable {
                        true
                    } else if record.state == CandidateState::PatternRejected {
                        // A pattern more general than the matching winner would also
                        // have matched these actuals. Keep this rejection witness.
                        false
                    } else {
                        self.store.counters.ordering_pairs += 1;
                        let general = self
                            .store
                            .subsumes(other.pattern, selected_pattern)
                            .map_err(|e| self.diagnostic(e, at, scope))?;
                        let specific = self
                            .store
                            .subsumes(selected_pattern, other.pattern)
                            .map_err(|e| self.diagnostic(e, at, scope))?;
                        general && !specific
                    };
                    record.needed_for_choice = !dominated;
                }
                let environment = self.store.owned_environment(
                    environment,
                    symbol,
                    captures.into_iter().collect(),
                );
                let members = self.core.symbol(symbol).members().unwrap();
                for &formal in &self.core.symbol(primary).formals {
                    let view = self.core.symbol(formal);
                    if view.visibility == Visibility::Public
                        && self.core.names(members).contains(&view.name)
                    {
                        return self.fail(
                            "E_DUPLICATE",
                            format!(
                                "duplicate member {} from the primary public formal",
                                view.name
                            ),
                            at,
                            scope,
                        );
                    }
                }
                decision.outcome = SelectionOutcome::Selected(symbol);
                (symbol, environment)
            }
            Selection::Ambiguous(candidates) => {
                decision.outcome = SelectionOutcome::Ambiguous(candidates);
                return self.fail(
                    "E_SPECIALIZATION_AMBIGUOUS",
                    format!(
                        "no unique most-specific specialization for {}",
                        self.core.symbol(primary).name
                    ),
                    at,
                    scope,
                );
            }
            Selection::None => {
                if self
                    .core
                    .symbol(primary)
                    .declaration()
                    .is_some_and(|d| d.declaration_only)
                {
                    decision.outcome = SelectionOutcome::NoImplementation;
                    return self.fail(
                        "E_NO_SPECIALIZATION",
                        format!(
                            "no matching implementation for {}",
                            self.core.symbol(primary).name
                        ),
                        at,
                        scope,
                    );
                }
                self.require_clause(primary, environment, false, at, scope)?;
                decision.outcome = SelectionOutcome::Primary;
                (primary, environment)
            }
        };
        Ok(selected)
    }

    /// Deduced elements share scalar admission but never scalar formation. Only
    /// missing defaults are formed, in declaration order after captures exist.
    fn bind_captures(
        &mut self,
        candidate: SymbolId,
        captures: &mut Captures,
        parent: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<Option<EnvironmentId>> {
        let mut environment = self.store.owned_environment(
            parent,
            candidate,
            captures.iter().map(|(&s, &t)| (s, t)).collect(),
        );
        for formal in self.core.symbol(candidate).formals.clone() {
            let slot = self.slot_for(formal, environment, at, scope, 0)?;
            let captured = captures.get(&formal).copied();
            let actual = if let Some(value) = captured {
                value
            } else {
                let Entity::Formal(view) = &self.core.symbol(formal).entity else {
                    unreachable!()
                };
                let (Some(default), prefix) = (view.default, view.constraint_scope) else {
                    return self.fail(
                        "E_UNBOUND_SPECIALIZATION_PARAMETER",
                        "specialization parameter was not deduced",
                        at,
                        scope,
                    );
                };
                let actual = self.form_actual(default, Some(&slot), prefix, environment, 0)?;
                captures.insert(formal, actual);
                environment = self
                    .store
                    .extend_environment(environment, vec![(formal, actual)]);
                actual
            };
            if let Err(error) = self.admit_source(&slot, actual, at, scope) {
                if captured.is_some() && rules::captured_admission_rejects(error.code) {
                    return Ok(None);
                }
                return Err(error);
            }
        }
        Ok(Some(environment))
    }

    fn replay_term(
        &mut self,
        term: TermId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        self.budget(depth, at, scope)?;
        match self.store.term(term).clone() {
            Term::PendingReference { syntax, steps, .. } => {
                let (node, scope) = self.syntax_nodes[syntax as usize];
                self.pattern_prefix(node, scope, environment, steps as usize, depth + 1)
            }
            Term::PendingValue { syntax, .. } | Term::PendingPackIndex { syntax, .. } => {
                let (node, scope) = self.syntax_nodes[syntax as usize];
                self.resolve_at(node, scope, environment, depth + 1)
            }
            Term::Member { receiver, name } => {
                let receiver = self.replay_term(receiver, environment, at, scope, depth + 1)?;
                self.member(receiver, &name, environment, at, scope, depth + 1)
            }
            _ => Ok(term),
        }
    }

    fn pattern_prefix(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        steps: usize,
        depth: usize,
    ) -> Answer<TermId> {
        let Some(mut view) = spine(self.core.grammar(), node).map_err(|error| {
            self.diagnostic(Failure::new("E_INTERNAL", error.message), error.at, scope)
        })?
        else {
            return self.fail(
                "E_INTERNAL",
                "reference recipe has no reference view",
                node,
                scope,
            );
        };
        view.steps.truncate(steps);
        self.resolve_view(view, node, scope, environment, depth)
    }
}
