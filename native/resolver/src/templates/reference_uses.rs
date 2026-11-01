//! Causal reference uses decorate the same head/member dispatch as ordinary
//! resolution. Evidence belongs to the use, never to a shared semantic term ID.
use super::resolve::{Answer, Memo};
use super::uses::{EvidenceId, Site, Token, UseEnvironmentId, UseId};
use super::*;
use crate::cst::{nodes, position};
use crate::declarations::kinds::Kind;
use crate::declarations::model::{Diagnostic, Entity, ScopeId, SymbolId};
use crate::declarations::references::{Spine, Step, spine};
use crate::intern::{Map, map};
use garns_syntax::Value;
use garns_values::validity::{Description, Leaf, ValidType, ValidityHost};
use garns_values::{Dependence, ErrorCode, EvalError};
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct UseContext {
    pub token: Token,
    pub environment: UseEnvironmentId,
}

#[derive(Clone)]
pub(super) struct UseFailure {
    pub diagnostic: Diagnostic,
    pub evidence: EvidenceId,
}

pub(super) struct UseSource<'r, 'a> {
    pub session: &'r mut Session<'a>,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
    pub token: Token,
    pub context: UseContext,
    pub depth: usize,
    pub failures: Vec<Diagnostic>,
    pub lookup_evidence: Map<usize, Dependence>,
    pub lookup_uses: Map<usize, UseId>,
    pub lookup_failures: Map<usize, EvalError>,
    pub lookup_proof: Map<usize, EvidenceId>,
    pub proof_cache: Map<usize, EvidenceId>,
    pub descriptions: Map<usize, Description>,
    pub dependence_cache: RefCell<Map<usize, Dependence>>,
}

impl<'r, 'a> UseSource<'r, 'a> {
    pub fn new(
        session: &'r mut Session<'a>,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        depth: usize,
    ) -> Self {
        Self {
            session,
            scope,
            environment,
            token: context.token,
            context,
            depth,
            failures: Vec::new(),
            lookup_evidence: map(),
            lookup_uses: map(),
            lookup_failures: map(),
            lookup_proof: map(),
            proof_cache: map(),
            descriptions: map(),
            dependence_cache: RefCell::new(map()),
        }
    }
    pub fn failed(
        &mut self,
        diagnostic: Diagnostic,
        evidence: EvidenceId,
        at: &Value,
    ) -> EvalError {
        let failure = Failure::new(diagnostic.code, diagnostic.message.clone());
        let (diagnostic, dependent) = match self.session.substitution.can_reject(
            &failure,
            evidence,
            &mut self.session.uses,
            &mut self.session.store,
        ) {
            Ok(reject) => (
                diagnostic,
                if reject {
                    [self.token.index()].into_iter().collect()
                } else {
                    Dependence::new()
                },
            ),
            Err(error) => (
                self.session.diagnostic(error, at, self.scope),
                Dependence::new(),
            ),
        };
        let code = if diagnostic.code == "E_CONSTANT_UNSUPPORTED" {
            ErrorCode::Unsupported
        } else {
            ErrorCode::Runtime
        };
        let mut error = EvalError::new(code, diagnostic.message.clone()).with_dependent(dependent);
        error.proof = Some(
            if error.dependent.as_ref().is_none_or(Dependence::is_empty) {
                self.session.uses.closed()
            } else {
                evidence
            }
            .proof(),
        );
        error.cause = Some(self.failures.len() as u32);
        self.failures.push(diagnostic);
        error
    }
    pub(super) fn proof_dependence(
        &mut self,
        proof: EvidenceId,
        at: &'a Value,
    ) -> std::result::Result<Dependence, EvalError> {
        match self
            .session
            .uses
            .contains(proof, self.token, &mut self.session.store)
        {
            Ok(true) => Ok([self.token.index()].into_iter().collect()),
            Ok(false) => Ok(Dependence::new()),
            Err(error) => {
                let diagnostic = self.session.diagnostic(error, at, self.scope);
                Err(self.failed(diagnostic, self.session.uses.closed(), at))
            }
        }
    }
}

impl<'a> ValidityHost<'a> for UseSource<'_, 'a> {
    fn join_proof(&mut self, left: Option<u32>, right: Option<u32>) -> Option<u32> {
        let closed = self.session.uses.closed();
        let proof = self.session.uses.join(
            left.map(EvidenceId::from_proof).unwrap_or(closed),
            right.map(EvidenceId::from_proof).unwrap_or(closed),
        );
        Some(proof.proof())
    }
    fn described(&mut self, node: &'a Value, description: &Description) {
        self.descriptions
            .insert(node as *const Value as usize, description.clone());
    }
    fn describe(&mut self, node: &'a Value) -> std::result::Result<Description, EvalError> {
        let key = node as *const Value as usize;
        if let Some(error) = self.lookup_failures.get(&key) {
            return Err(error.clone());
        }
        let argument = if let Some(&argument) = self.lookup_uses.get(&key) {
            argument
        } else {
            let argument = self
                .session
                .reference_use(node, self.scope, self.environment, self.context, self.depth)
                .map_err(|error| self.failed(error.diagnostic, error.evidence, node))?;
            self.lookup_uses.insert(key, argument);
            argument
        };
        let mut argument = self.session.uses.get(argument);
        let term = argument.term;
        let mut pending = self.session.store.contains_dependent(term);
        let ty = if let Some(value) = self.session.constant_value(term) {
            ValidType::constant(value.type_identity())
        } else if pending {
            ValidType::UNKNOWN
        } else {
            let context = self
                .session
                .application_context(term, node, self.scope)
                .map_err(|diagnostic| self.failed(diagnostic, self.session.uses.closed(), node))?;
            if let Some((symbol, environment)) = context
                && self.session.core.symbol(symbol).kind() == Kind::Field
            {
                let view = self.session.core.symbol(symbol);
                if let Some(syntax) = view.declaration().and_then(|view| view.declared_type) {
                    let local = view.members().unwrap_or(self.scope);
                    let boundary = self.session.substitution.body();
                    let result = self.session.reference_use(
                        syntax,
                        local,
                        environment,
                        UseContext {
                            environment: argument.environment,
                            ..self.context
                        },
                        self.depth + 1,
                    );
                    self.session.substitution.leave(boundary);
                    let ty = result.map_err(|error| {
                        self.failed(error.diagnostic, self.session.uses.closed(), syntax)
                    })?;
                    argument.type_evidence = self
                        .session
                        .uses
                        .join(argument.kind_evidence, self.session.uses.get(ty).evidence);
                }
                let ty = self
                    .session
                    .member_type(symbol, environment, node, self.scope, self.depth + 1)
                    .map_err(|diagnostic| {
                        self.failed(diagnostic, self.session.uses.closed(), node)
                    })?;
                if let Some(ty) = ty {
                    pending |= self.session.store.contains_dependent(ty);
                    if pending {
                        ValidType::UNKNOWN
                    } else {
                        self.session.constant_type(ty).map_or(
                            ValidType {
                                lists: 0,
                                leaf: Some(Leaf::Entity(ty.0)),
                            },
                            ValidType::constant,
                        )
                    }
                } else {
                    ValidType::UNKNOWN
                }
            } else {
                argument.type_evidence = argument.kind_evidence;
                ValidType {
                    lists: 0,
                    leaf: Some(Leaf::Entity(term.0)),
                }
            }
        };
        let dependent = self.proof_dependence(argument.type_evidence, node)?;
        Ok(Description {
            ty,
            dependent,
            pending,
            type_proof: Some(argument.type_evidence.proof()),
            validity_proof: Some(argument.validity_evidence.proof()),
        })
    }
}

impl<'a> Session<'a> {
    pub(super) fn use_site(&mut self, node: &Value, scope: ScopeId) -> uses::SiteId {
        let (line, column) = position(node);
        self.uses.site(Site {
            file: self.core.scope_file(scope).to_owned(),
            line,
            column,
        })
    }

    pub(super) fn reference_use(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        if self.source_active {
            let closed = self.uses.closed();
            let view = spine(self.core.grammar(), node).ok().flatten();
            if let Some(view) = view
                && view.steps.is_empty()
                && let Some(symbol) = view.name.and_then(|name| self.core.lookup(name, scope))
                && (matches!(
                    self.core.symbol(symbol).entity,
                    Entity::Builtin(Kind::BuiltinType)
                ) || (matches!(self.core.symbol(symbol).entity, Entity::Formal(_))
                    && self
                        .store
                        .binding(environment, symbol)
                        .is_some_and(|term| self.retained_atomic_term(term))))
            {
                self.bounded_helper("bound-reference");
                return self.reference_segment_use(
                    &view,
                    &[],
                    None,
                    scope,
                    environment,
                    context,
                    depth,
                );
            }
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_SCHEDULER_UNSUPPORTED",
                        "causal reference dependency is not migrated",
                    ),
                    node,
                    scope,
                ),
                evidence: closed,
            });
        }
        let key = (
            node as *const Value as usize,
            scope,
            environment,
            context.token,
            context.environment,
        );
        match self.use_queries.get(&key) {
            Some(Memo::Done(result)) => return result.clone(),
            Some(Memo::Busy) => {
                return Err(UseFailure {
                    diagnostic: self.diagnostic(
                        Failure::new("E_ALIAS_CYCLE", "cyclic causal reference expansion"),
                        node,
                        scope,
                    ),
                    evidence: self.uses.closed(),
                });
            }
            None => {}
        }
        self.use_queries.insert(key, Memo::Busy);
        let result = self.reference_use_uncached(node, scope, environment, context, depth);
        self.use_queries.insert(key, Memo::Done(result.clone()));
        result
    }

    fn reference_use_uncached(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        self.legacy_route("use-reference", node, scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: self.uses.closed(),
            })?;
        let closed = self.uses.closed();
        let view = spine(self.core.grammar(), node).map_err(|error| UseFailure {
            diagnostic: self.diagnostic(Failure::new("E_INTERNAL", error.message), error.at, scope),
            evidence: closed,
        })?;
        let Some(view) = view else {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "expression probes need causal operand uses",
                    ),
                    node,
                    scope,
                ),
                evidence: closed,
            });
        };
        if view
            .steps
            .iter()
            .any(|step| matches!(step, Step::PackIndex { .. }))
        {
            return self.indexed_reference_use(&view, scope, environment, context, depth + 1);
        }
        self.reference_segment_use(&view, &view.steps, None, scope, environment, context, depth)
    }

    pub(super) fn reference_segment_use(
        &mut self,
        view: &Spine<'a>,
        steps: &[Step<'a>],
        base: Option<UseId>,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let closed = self.uses.closed();
        if view
            .steps
            .iter()
            .any(|step| matches!(step, Step::Runtime { .. }))
        {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "runtime calls require semantic expression resolution",
                    ),
                    view.root,
                    scope,
                ),
                evidence: closed,
            });
        }
        let symbol = base
            .is_none()
            .then(|| view.name.and_then(|name| self.core.lookup(name, scope)))
            .flatten();
        let initial = (|| {
            Ok(if let Some(base) = base {
                base
            } else if view.name.is_none() {
                self.form_actual_use(view.root, None, scope, environment, context, depth + 1)
                    .map_err(|error| {
                        self.later_reference_error(
                            error,
                            steps,
                            Some(view.root),
                            scope,
                            environment,
                            context,
                            depth + 1,
                        )
                    })?
            } else if let Some(symbol) =
                symbol.filter(|&symbol| self.core.symbol(symbol).kind() == Kind::NameAlias)
            {
                if self.core.symbol(symbol).formals.is_empty() {
                    self.alias_use(symbol, environment, context, view.root, scope, depth)?
                } else {
                    let term =
                        self.head(&view, scope, environment, depth)
                            .map_err(|diagnostic| UseFailure {
                                diagnostic,
                                evidence: closed,
                            })?;
                    let site = self.use_site(view.root, scope);
                    self.uses.argument(term, site, closed)
                }
            } else {
                let term = self
                    .head(&view, scope, environment, depth)
                    .map_err(|diagnostic| UseFailure {
                        diagnostic,
                        evidence: closed,
                    })?;
                let formal = symbol.filter(|&symbol| {
                    matches!(self.core.symbol(symbol).entity, Entity::Formal(_))
                        && self.store.binding(environment, symbol).is_some()
                });
                let previous =
                    formal.and_then(|symbol| self.use_binding(context.environment, symbol));
                let evidence = if let Some(argument) = previous {
                    self.uses.get(argument).evidence
                } else if formal.is_some() {
                    let seed = self.uses.token(context.token);
                    self.uses
                        .join(seed, self.uses.environment_evidence(context.environment))
                } else {
                    closed
                };
                let site = self.use_site(view.root, scope);
                let pack_formal = formal.is_some_and(|symbol| matches!(&self.core.symbol(symbol).entity, Entity::Formal(formal) if formal.role == crate::declarations::model::FormalRole::Pack));
                let type_evidence = if let Some(symbol) = formal {
                    let Entity::Formal(formal) = &self.core.symbol(symbol).entity else {
                        unreachable!()
                    };
                    let (role, constraint, prefix) =
                        (formal.role, formal.constraint, formal.constraint_scope);
                    if role
                        == crate::declarations::model::FormalRole::Tagged(
                            crate::declarations::kinds::ParameterKind::Value,
                        )
                    {
                        if let Some(constraint) = constraint {
                            let constraint = self.reference_use(
                                constraint,
                                prefix,
                                environment,
                                context,
                                depth + 1,
                            )?;
                            self.uses.get(constraint).evidence
                        } else {
                            evidence
                        }
                    } else if role == crate::declarations::model::FormalRole::Pack {
                        previous.map_or(evidence, |argument| self.uses.get(argument).type_evidence)
                    } else {
                        closed
                    }
                } else {
                    previous.map_or(evidence, |argument| self.uses.get(argument).type_evidence)
                };
                let value_formal = formal.is_some_and(|symbol| matches!(&self.core.symbol(symbol).entity, Entity::Formal(formal) if formal.role == crate::declarations::model::FormalRole::Tagged(crate::declarations::kinds::ParameterKind::Value)));
                let member_evidence = if value_formal {
                    type_evidence
                } else {
                    previous.map_or(evidence, |argument| self.uses.get(argument).member_evidence)
                };
                if let Some(argument) = previous {
                    let source = argument;
                    let previous = self.uses.get(argument);
                    let copy = self.uses.derived(uses::ArgumentUse {
                        term,
                        site,
                        type_evidence,
                        validity_evidence: type_evidence,
                        member_evidence,
                        kind_evidence: if pack_formal {
                            previous.kind_evidence
                        } else {
                            closed
                        },
                        ..previous
                    });
                    // Structural fields (environment, pack, links) are the
                    // binding's own, so structural children project as its do.
                    self.uses.record_base(copy, source);
                    copy
                } else {
                    let argument = self.uses.argument(term, site, evidence);
                    if formal.is_some() {
                        let argument = self.uses.get(argument);
                        self.uses.derived(uses::ArgumentUse {
                            kind_evidence: closed,
                            type_evidence,
                            validity_evidence: type_evidence,
                            member_evidence,
                            ..argument
                        })
                    } else {
                        argument
                    }
                }
            })
        })();
        let mut argument = initial.map_err(|error| {
            self.later_reference_error(error, steps, None, scope, environment, context, depth + 1)
        })?;
        if matches!(self.store.term(self.uses.get(argument).term), Term::Family { environment, .. } | Term::Bound { environment, .. } if *environment != self.store.empty_environment())
        {
            let value = self.uses.get(argument);
            argument = self.uses.derived(uses::ArgumentUse {
                environment: context.environment,
                ..value
            });
        }
        if let Some(symbol) = symbol.filter(|&symbol| self.core.symbol(symbol).kind() == Kind::Type)
            && matches!(
                self.store.term(self.uses.get(argument).term),
                Term::Declared { .. }
            )
        {
            argument = self.declared_type_use(
                self.uses.get(argument),
                symbol,
                context,
                view.root,
                scope,
                depth + 1,
            )?;
        }
        if symbol.is_some_and(|symbol| matches!(&self.core.symbol(symbol).entity, Entity::Formal(formal) if matches!(formal.role, crate::declarations::model::FormalRole::Family { .. }))) {
            let value = self.uses.get(argument);
            argument = self.uses.derived(uses::ArgumentUse { environment: context.environment, ..value });
        }
        for (step_index, step) in steps.iter().enumerate() {
            if let Step::Bracket { at, arguments } = step {
                argument = self
                    .bracket_use(
                        argument,
                        arguments,
                        environment,
                        context,
                        at,
                        scope,
                        depth + 1,
                    )
                    .map_err(|error| {
                        self.later_reference_error(
                            error,
                            &steps[step_index + 1..],
                            None,
                            scope,
                            environment,
                            context,
                            depth + 1,
                        )
                    })?;
                continue;
            }
            let Step::Member { at, name } = step else {
                unreachable!()
            };
            let receiver = self.uses.get(argument);
            if let Some((owner, owner_environment)) = self
                .application_context(receiver.term, at, scope)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    evidence: closed,
                })?
                && let Some(alias) = self
                    .core
                    .symbol(owner)
                    .members()
                    .and_then(|members| self.core.names(members).get(name))
                    .filter(|&symbol| {
                        self.core.symbol(symbol).kind() == Kind::NameAlias
                            && self.core.symbol(symbol).formals.is_empty()
                    })
            {
                // The ordinary dispatch checks access before expanding the alias.
                // Re-evaluate its transparent target with use evidence if needed.
                if let Err(diagnostic) =
                    self.reference_step(receiver.term, step, scope, environment, depth)
                    && (diagnostic.source_node == Some(*at as *const Value as usize)
                        || rules::always_hard(diagnostic.code))
                {
                    let evidence = if diagnostic.source_node == Some(*at as *const Value as usize) {
                        receiver.member_evidence
                    } else {
                        closed
                    };
                    return Err(self.later_reference_error(
                        UseFailure {
                            diagnostic,
                            evidence,
                        },
                        &steps[step_index + 1..],
                        None,
                        scope,
                        environment,
                        context,
                        depth + 1,
                    ));
                }
                let target = self
                    .alias_use(
                        alias,
                        owner_environment,
                        UseContext {
                            environment: receiver.environment,
                            ..context
                        },
                        at,
                        scope,
                        depth + 1,
                    )
                    .map_err(|error| {
                        self.later_reference_error(
                            error,
                            &steps[step_index + 1..],
                            None,
                            scope,
                            environment,
                            context,
                            depth + 1,
                        )
                    })?;
                let target = self.uses.get(target);
                let evidence = self.uses.join(receiver.member_evidence, target.evidence);
                let site = self.use_site(at, scope);
                let kind_evidence = self
                    .uses
                    .join(receiver.member_evidence, target.kind_evidence);
                let shape_evidence = self
                    .uses
                    .join(receiver.member_evidence, target.shape_evidence);
                let type_evidence = self
                    .uses
                    .join(receiver.member_evidence, target.type_evidence);
                let validity_evidence = self
                    .uses
                    .join(receiver.member_evidence, target.validity_evidence);
                let member_evidence = self
                    .uses
                    .join(receiver.member_evidence, target.member_evidence);
                argument = self.uses.derived(uses::ArgumentUse {
                    site,
                    evidence,
                    kind_evidence,
                    shape_evidence,
                    type_evidence,
                    validity_evidence,
                    member_evidence,
                    ..target
                });
                continue;
            }
            let term = self
                .reference_step(receiver.term, step, scope, environment, depth)
                .map_err(|diagnostic| {
                    // A lookup failure at this step depends on its receiver. An error
                    // from forming a reached definition's body has its own source.
                    let evidence = if diagnostic.source_node == Some(*at as *const Value as usize) {
                        receiver.member_evidence
                    } else {
                        closed
                    };
                    self.later_reference_error(
                        UseFailure {
                            diagnostic,
                            evidence,
                        },
                        &steps[step_index + 1..],
                        None,
                        scope,
                        environment,
                        context,
                        depth + 1,
                    )
                })?;
            let site = self.use_site(at, scope);
            argument = self.uses.derived(uses::ArgumentUse {
                term,
                site,
                kind_evidence: receiver.member_evidence,
                shape_evidence: receiver.evidence,
                type_evidence: receiver.evidence,
                validity_evidence: receiver.member_evidence,
                member_evidence: receiver.evidence,
                family: None,
                target: None,
                ..receiver
            });
            if matches!(self.store.term(term), Term::Declared { .. })
                && let Some((owner, _)) = self
                    .application_context(receiver.term, at, scope)
                    .map_err(|diagnostic| UseFailure {
                        diagnostic,
                        evidence: closed,
                    })?
                && let Some(found) = self
                    .core
                    .symbol(owner)
                    .members()
                    .and_then(|members| self.core.names(members).get(name))
                && self.core.symbol(found).kind() == Kind::Type
            {
                let value = self.uses.get(argument);
                argument = self.uses.derived(uses::ArgumentUse {
                    member_evidence: value.kind_evidence,
                    ..value
                });
                argument = self.declared_type_use(
                    self.uses.get(argument),
                    found,
                    UseContext {
                        environment: receiver.environment,
                        ..context
                    },
                    at,
                    scope,
                    depth + 1,
                )?;
            }
        }
        Ok(argument)
    }

    pub(super) fn alias_use(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        if self.source_active {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_SCHEDULER_UNSUPPORTED",
                        "recursive causal alias is not migrated",
                    ),
                    at,
                    scope,
                ),
                evidence: self.uses.closed(),
            });
        }

        let closed = self.uses.closed();
        self.budget(depth, at, scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: closed,
            })?;
        let environment = if self.core.symbol(symbol).formals.is_empty() {
            self.declaration_environment(symbol, environment)
        } else {
            environment
        };
        let key = (symbol, environment, context.token, context.environment);
        match self.alias_uses.get(&key) {
            Some(Memo::Done(argument)) => {
                let argument = self.uses.get(*argument);
                let site = self.use_site(at, scope);
                return Ok(self.uses.derived(uses::ArgumentUse { site, ..argument }));
            }
            Some(Memo::Busy) => {
                return Err(UseFailure {
                    diagnostic: self.diagnostic(
                        Failure::new("E_ALIAS_CYCLE", "cyclic alias expansion"),
                        at,
                        scope,
                    ),
                    evidence: closed,
                });
            }
            None => {}
        }
        if self.active_alias_uses.contains_key(&(symbol, environment)) {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new("E_ALIAS_CYCLE", "cyclic alias expansion"),
                    at,
                    scope,
                ),
                evidence: closed,
            });
        }
        let (rhs, local) =
            self.alias_target(symbol, at, scope)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    evidence: closed,
                })?;
        self.enter(at, scope).map_err(|diagnostic| UseFailure {
            diagnostic,
            evidence: closed,
        })?;
        self.alias_uses.insert(key, Memo::Busy);
        self.legacy_route("use-alias", at, scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: self.uses.closed(),
            })?;
        self.active_alias_uses.insert((symbol, environment), ());
        let result = (|| {
            let reference = spine(self.core.grammar(), rhs).map_err(|error| UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new("E_INTERNAL", error.message),
                    error.at,
                    local,
                ),
                evidence: closed,
            })?;
            if reference.as_ref().is_some_and(|view| {
                view.name.is_some()
                    || view
                        .steps
                        .iter()
                        .any(|step| !matches!(step, Step::Bracket { .. }))
            }) {
                return self.reference_use(rhs, local, environment, context, depth + 1);
            }
            if self.alias_expression_needs_value_uses(rhs, local) {
                return self.constant_use(rhs, local, environment, context, None, depth + 1);
            }
            let term = self
                .constant(rhs, local, environment, None, depth + 1)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    evidence: closed,
                })?;
            let site = self.use_site(rhs, local);
            Ok(self.uses.argument(term, site, closed))
        })();
        self.leave();
        self.active_alias_uses.remove(&(symbol, environment));
        match result {
            Ok(argument) => {
                self.alias_uses.insert(key, Memo::Done(argument));
                let argument = self.uses.get(argument);
                let site = self.use_site(at, scope);
                Ok(self.uses.derived(uses::ArgumentUse { site, ..argument }))
            }
            Err(error) => {
                self.alias_uses.remove(&key);
                Err(error)
            }
        }
    }

    fn alias_expression_needs_value_uses(&self, rhs: &'a Value, scope: ScopeId) -> bool {
        let g = self.core.grammar();
        let mut pending = vec![rhs];
        while let Some(node) = pending.pop() {
            if matches!(
                g.rule(node),
                "identifier" | "path" | "callable_path" | "type_ref"
            ) && let Ok(Some(view)) = spine(g, node)
                && let Some(symbol) = view.name.and_then(|name| self.core.lookup(name, scope))
                && (matches!(self.core.symbol(symbol).entity, Entity::Formal(_))
                    || self.core.symbol(symbol).kind() == Kind::NameAlias)
            {
                return true;
            }
            pending.extend(nodes(node));
        }
        false
    }

    pub(super) fn probe_expression(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<Option<bool>> {
        self.probe_expression_use(
            node,
            scope,
            environment,
            self.uses.empty_environment(),
            depth,
        )
        .map(|(value, _)| value)
        .map_err(|error| error.diagnostic)
    }

    pub(super) fn probe_expression_use(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        outer: UseEnvironmentId,
        depth: usize,
    ) -> std::result::Result<(Option<bool>, EvidenceId), UseFailure> {
        let (boundary, token) = self.substitution.interface();
        let validity = self.validity.clone();
        let evidence = self.uses.token(token);
        let use_environment = self.uses.decorate_environment(outer, evidence);
        let context = UseContext {
            token,
            environment: use_environment,
        };
        let mut host = UseSource::new(self, scope, environment, context, depth);
        let (result, nodes) = validity.probe_measured(node, &mut host);
        let failures = std::mem::take(&mut host.failures);
        self.store.counters.validity_nodes += nodes;
        let answer = match result {
            Ok(description) => Ok((
                if description.pending {
                    None
                } else {
                    Some(true)
                },
                description
                    .validity_proof
                    .map(EvidenceId::from_proof)
                    .unwrap_or(self.uses.closed()),
            )),
            Err(error) => {
                if error.code == ErrorCode::Dependent {
                    Ok((
                        None,
                        error
                            .proof
                            .map(EvidenceId::from_proof)
                            .unwrap_or(self.uses.closed()),
                    ))
                } else if error.code != ErrorCode::Unsupported
                    && error
                        .dependent
                        .as_ref()
                        .is_some_and(|evidence| evidence.contains(token.index()))
                {
                    Ok((
                        Some(false),
                        error
                            .proof
                            .map(EvidenceId::from_proof)
                            .unwrap_or(self.uses.closed()),
                    ))
                } else if let Some(cause) = error.cause {
                    Err(UseFailure {
                        diagnostic: failures[cause as usize].clone(),
                        evidence: self.uses.closed(),
                    })
                } else {
                    let mut diagnostic = self.diagnostic(
                        Failure::new(error.code.diagnostic(), error.message),
                        node,
                        scope,
                    );
                    if let Some(origin) = error.origin {
                        diagnostic.line = origin.line;
                        diagnostic.column = origin.column;
                    }
                    Err(UseFailure {
                        diagnostic,
                        evidence: self.uses.closed(),
                    })
                }
            }
        };
        self.substitution.leave(boundary);
        answer
    }
}
