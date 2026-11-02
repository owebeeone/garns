//! The resolver/evaluator boundary. Constant identities are interned once; literal
//! spelling, arithmetic, list homogeneity and NFC normalization belong to values.
use super::resolve::Answer;
use super::*;
use crate::declarations::model::ScopeId;
use garns_syntax::Value;
use garns_values::{Constant, ConstantType, Scalar};

impl<'a> Session<'a> {
    pub fn constant_value(&self, term: TermId) -> Option<&Constant> {
        match self.store.term(self.store.unalias(term)) {
            Term::Constant { value, .. } => Some(self.constants.get(value.0)),
            _ => None,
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
        _at: &'a Value,
        _scope: ScopeId,
        _depth: usize,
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
            let formals = self
                .core
                .symbol(symbol)
                .formals
                .clone()
                .into_iter()
                .map(|formal| {
                    let crate::declarations::model::Entity::Formal(view) =
                        &self.core.symbol(formal).entity
                    else {
                        unreachable!()
                    };
                    Formal {
                        symbol: formal,
                        slot: Slot::Fixed {
                            domain: super::resolve::domain(view.role),
                            constraint: None,
                            default: None,
                            family: None,
                        },
                        constraint_spelling: None,
                    }
                })
                .collect();
            let signature = self.store.signature(Signature { formals });
            let family = self.store.intern(Term::Family {
                symbol,
                environment,
                signature,
            });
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
