//! The resolver/evaluator boundary. Constant identities are interned once; literal
//! spelling, arithmetic, list homogeneity and NFC normalization belong to values.
use super::resolve::Answer;
use super::*;
use crate::declarations::model::{Diagnostic, ScopeId};
use garns_syntax::Value;
use garns_values::{Constant, ConstantType, ErrorCode, EvalError, Host, Scalar};

pub(super) struct ConstantHost<'r, 'a> {
    pub session: &'r mut Session<'a>,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
    pub depth: usize,
    pub failure: Option<Diagnostic>,
}

impl<'a> Host<'a> for ConstantHost<'_, 'a> {
    fn lookup(&mut self, syntax: &'a Value) -> std::result::Result<Constant, EvalError> {
        let mut term =
            match self
                .session
                .resolve_at(syntax, self.scope, self.environment, self.depth + 1)
            {
                Ok(term) => term,
                Err(diagnostic) => {
                    self.failure = Some(diagnostic);
                    return Err(EvalError::new(
                        ErrorCode::Runtime,
                        "reference resolution failed",
                    ));
                }
            };
        term = self.session.store.unalias(term);
        if let Term::Family { symbol, .. } = *self.session.store.term(term)
            && self.session.core.symbol(symbol).kind() == crate::declarations::kinds::Kind::Concept
        {
            term = self
                .session
                .bracket(
                    term,
                    &[],
                    self.environment,
                    syntax,
                    self.scope,
                    self.depth + 1,
                )
                .map_err(|diagnostic| {
                    self.failure = Some(diagnostic);
                    EvalError::new(ErrorCode::Runtime, "concept application failed")
                })?;
        }
        match self.session.store.term(term) {
            Term::Constant { value, .. } => Ok(self.session.constants.get(value.0).clone()),
            Term::Variable { .. }
            | Term::Member { .. }
            | Term::PendingValue { .. }
            | Term::PendingIndex { .. }
            | Term::PendingApplication { .. }
            | Term::PendingReference { .. } => Err(EvalError::new(
                ErrorCode::Dependent,
                "unbound constant parameter",
            )),
            _ => Err(EvalError::new(
                ErrorCode::Runtime,
                "argument is not a compile-time value",
            )),
        }
    }
}

impl<'a> Session<'a> {
    pub fn constant_value(&self, term: TermId) -> Option<&Constant> {
        match self.store.term(self.store.unalias(term)) {
            Term::Constant { value, .. } => Some(self.constants.get(value.0)),
            _ => None,
        }
    }

    pub(super) fn constant(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        expected: Option<ConstantType>,
        depth: usize,
    ) -> Answer<TermId> {
        self.legacy_route("constant", node, scope)?;
        self.budget(depth, node, scope)?;
        let evaluator = self.evaluator.clone();
        let mut host = ConstantHost {
            session: self,
            scope,
            environment,
            depth,
            failure: None,
        };
        let result = evaluator.evaluate(node, &mut host, expected);
        if let Some(failure) = host.failure {
            return Err(failure);
        }
        match result {
            Ok(value) => self.intern_constant(value, node, scope, depth),
            Err(error) if error.code == ErrorCode::Dependent => {
                Ok(self.defer_constant(node, scope, environment))
            }
            Err(error) => {
                let mut diagnostic = self.diagnostic(
                    Failure::new(error.code.diagnostic(), error.message),
                    node,
                    scope,
                );
                if let Some(origin) = error.origin {
                    diagnostic.line = origin.line;
                    diagnostic.column = origin.column;
                }
                Err(diagnostic)
            }
        }
    }

    pub(super) fn defer_constant(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> TermId {
        let pointer = node as *const Value as usize;
        let syntax = *self.syntax_index.entry(pointer).or_insert_with(|| {
            let id = self.syntax_nodes.len() as u32;
            self.syntax_nodes.push((node, scope));
            id
        });
        self.store.intern(Term::PendingValue {
            syntax,
            environment,
        })
    }

    pub(super) fn intern_constant(
        &mut self,
        value: Constant,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        let identity = value.type_identity();
        let name = match identity.scalar {
            Scalar::Integer => "Integer",
            Scalar::Boolean => "Boolean",
            Scalar::Text => "Text",
        };
        let symbol = self.core.intrinsic(name).expect("core scalar intrinsic");
        let mut ty = self.store.intern(Term::Nominal {
            symbol,
            category: Category::Type,
        });
        if identity.lists != 0 {
            let symbol = self.core.intrinsic("list").expect("core list intrinsic");
            let environment = self.store.empty_environment();
            let family = self.symbol_term(symbol, environment, at, scope, depth)?;
            for _ in 0..identity.lists {
                let arguments = self.store.pack([ty]);
                ty = self.store.intern(Term::Application {
                    family,
                    arguments,
                    category: Category::Type,
                });
            }
        }
        let value = ConstantId(self.constants.intern(value).0);
        Ok(self.store.intern(Term::Constant { value, ty }))
    }

    pub(super) fn constant_type(&self, mut ty: TermId) -> Option<ConstantType> {
        let mut lists = 0;
        loop {
            ty = self.store.unalias(ty);
            match self.store.term(ty) {
                Term::Declared {
                    target,
                    transparent: true,
                    ..
                } => {
                    ty = *target;
                }
                Term::Nominal { symbol, .. } => {
                    let name = &self.core.symbol(*symbol).name;
                    let scalar = match name.as_str() {
                        "Integer" => Scalar::Integer,
                        "Boolean" => Scalar::Boolean,
                        "Text" => Scalar::Text,
                        _ => {
                            return None;
                        }
                    };
                    if self.core.intrinsic(name) != Some(*symbol) {
                        return None;
                    }
                    return Some(ConstantType { lists, scalar });
                }
                Term::Application {
                    family, arguments, ..
                } if self.store.len(*arguments) == 1 => {
                    let Term::Family { symbol, .. } = self.store.term(*family) else {
                        return None;
                    };
                    if self.core.intrinsic("list") != Some(*symbol) {
                        return None;
                    }
                    lists += 1;
                    ty = self.store.element(*arguments, 0)?;
                }
                _ => {
                    return None;
                }
            }
        }
    }

    pub(super) fn constant_index(
        &mut self,
        receiver: TermId,
        arguments: &[&'a Value],
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        if arguments
            .iter()
            .any(|arg| self.core.grammar().is(arg, "pack_expansion"))
        {
            return self.fail(
                "E_PACK_EXPANSION_CONTEXT",
                "pack expansion requires a template receiver",
                at,
                scope,
            );
        }
        if arguments.is_empty() {
            return self.fail("E_INDEX_EMPTY", "indexing requires an index", at, scope);
        }
        if arguments.len() != 1 {
            return self.fail("E_ARITY", "indexing expects exactly one index", at, scope);
        }
        let index = self.resolve_at(arguments[0], scope, environment, depth + 1)?;
        self.constant_index_terms(receiver, index, arguments[0], at, scope, depth)
    }

    pub(super) fn constant_index_terms(
        &mut self,
        receiver: TermId,
        index: TermId,
        index_at: &'a Value,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        let index_value = self.constant_value(index);
        let index_number = match index_value {
            Some(Constant::Integer(value)) => Some(value),
            Some(_) => {
                return self.fail("E_INDEX_TYPE", "index must be an Integer", index_at, scope);
            }
            None => None,
        };
        let receiver_value = self.constant_value(receiver);
        let list = match receiver_value {
            Some(Constant::List(list)) => Some(list),
            Some(_) => {
                return self.fail(
                    "E_CONSTANT_OPERAND_TYPE",
                    "indexing requires a list",
                    at,
                    scope,
                );
            }
            None => None,
        };
        // Deferral must not hide errors already proved by either operand.
        if index_number.is_some_and(|value| value < &0.into()) {
            return self.fail(
                "E_CONSTANT_INVALID_VALUE",
                "constant list index out of range",
                at,
                scope,
            );
        }
        let (Some(index_number), Some(list)) = (index_number, list) else {
            return Ok(self.store.intern(Term::PendingIndex { receiver, index }));
        };
        let index_number = usize::try_from(index_number).ok();
        let value = index_number
            .and_then(|i| list.items().get(i))
            .cloned()
            .ok_or_else(|| {
                self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_INVALID_VALUE",
                        "constant list index out of range",
                    ),
                    at,
                    scope,
                )
            })?;
        self.intern_constant(value, at, scope, depth)
    }
}
