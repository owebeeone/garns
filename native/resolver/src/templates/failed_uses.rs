//! Independent written operands remain checked after a dependent receiver fails.
//! Query-use memoization shares their formation with ordinary argument consumption.
use super::reference_uses::{UseContext, UseFailure};
use super::*;
use crate::cst::nodes;
use crate::declarations::model::ScopeId;
use crate::declarations::references::Step;
use garns_syntax::Value;
use garns_values::Constant;

impl<'a> Session<'a> {
    pub(super) fn expansion_planning_error(
        &mut self,
        original: UseFailure,
        arguments: &[&'a Value],
        environment: EnvironmentId,
        context: UseContext,
        scope: ScopeId,
        depth: usize,
    ) -> UseFailure {
        if let Some(error) = self.independent_failure(original.clone()) {
            return error;
        }
        for &argument in arguments {
            if self.core.grammar().is(argument, "pack_expansion") {
                continue;
            }
            if let Err(error) =
                self.form_actual_use(argument, None, scope, environment, context, depth + 1)
            {
                if error.diagnostic.code == "E_CONSTANT_INVALID_VALUE"
                    && error.diagnostic.message == "empty list requires expected element type"
                {
                    continue;
                }
                if let Some(error) = self.independent_failure(error) {
                    return error;
                }
            }
        }
        original
    }

    fn independent_failure(&mut self, error: UseFailure) -> Option<UseFailure> {
        let failure = Failure::new(error.diagnostic.code, error.diagnostic.message.clone());
        match self.substitution.can_reject(
            &failure,
            error.evidence,
            &mut self.uses,
            &mut self.store,
        ) {
            Ok(true) => None,
            Ok(false) => Some(error),
            Err(failure) => {
                let mut diagnostic = error.diagnostic;
                diagnostic.code = failure.code;
                diagnostic.message = failure.message;
                Some(UseFailure {
                    diagnostic,
                    evidence: self.uses.closed(),
                })
            }
        }
    }

    pub(super) fn literal_list(&self, mut node: &'a Value) -> Option<Vec<&'a Value>> {
        loop {
            let rule = self.core.grammar().rule(node);
            if rule == "list_literal" {
                return Some(nodes(node).collect());
            }
            if !matches!(
                rule,
                "argument"
                    | "boolean_sequence"
                    | "argument_boolean"
                    | "grouped"
                    | "type_expr"
                    | "argument_type_expr"
            ) {
                return None;
            }
            let mut children = nodes(node);
            let (Some(child), None) = (children.next(), children.next()) else {
                return None;
            };
            node = child;
        }
    }

    pub(super) fn later_reference_error(
        &mut self,
        original: UseFailure,
        steps: &[Step<'a>],
        mut literal: Option<&'a Value>,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        depth: usize,
    ) -> UseFailure {
        if let Some(error) = self.independent_failure(original.clone()) {
            return error;
        }
        let closed = self.uses.closed();
        for step in steps {
            let Step::Bracket { at, arguments } = step else {
                literal = None;
                continue;
            };
            let list = literal.and_then(|node| self.literal_list(node));
            if list.is_some() && arguments.len() != 1 {
                let failure = if arguments.is_empty() {
                    Failure::new("E_INDEX_EMPTY", "indexing requires an index")
                } else {
                    Failure::new("E_ARITY", "indexing expects exactly one index")
                };
                return UseFailure {
                    diagnostic: self.diagnostic(failure, at, scope),
                    evidence: closed,
                };
            }
            let mut index = None;
            for &argument in arguments {
                let formed = if self.core.grammar().is(argument, "pack_expansion") {
                    self.expand_syntax_use(
                        nodes(argument).next().expect("expansion pattern"),
                        environment,
                        context,
                        argument,
                        scope,
                        depth + 1,
                    )
                    .map(|_| None)
                } else {
                    self.form_actual_use(argument, None, scope, environment, context, depth + 1)
                        .map(Some)
                };
                match formed {
                    Ok(argument) => {
                        index = argument;
                    }
                    Err(error) => {
                        let empty_hint = error.diagnostic.code == "E_CONSTANT_INVALID_VALUE"
                            && error.diagnostic.message
                                == "empty list requires expected element type";
                        if list.is_some()
                            && self.literal_list(argument).is_some()
                            && (empty_hint || self.independent_failure(error.clone()).is_none())
                        {
                            return UseFailure {
                                diagnostic: self.diagnostic(
                                    Failure::new("E_INDEX_TYPE", "index must be an Integer"),
                                    argument,
                                    scope,
                                ),
                                evidence: closed,
                            };
                        }
                        // An unreached template may supply an empty list's type.
                        if list.is_none()
                            && error.diagnostic.code == "E_CONSTANT_INVALID_VALUE"
                            && error.diagnostic.message
                                == "empty list requires expected element type"
                        {
                            continue;
                        }
                        if let Some(error) = self.independent_failure(error) {
                            return error;
                        }
                    }
                }
            }
            literal = None;
            if let (Some(children), Some(index)) = (list, index) {
                let index = self.uses.get(index);
                if let Some(value) = self.constant_value(index.term) {
                    let (position, failure, evidence) = if let Constant::Integer(value) = value {
                        let position = usize::try_from(value)
                            .ok()
                            .filter(|&position| position < children.len());
                        (
                            position,
                            Failure::new(
                                "E_CONSTANT_INVALID_VALUE",
                                "constant list index out of range",
                            ),
                            index.evidence,
                        )
                    } else {
                        (
                            None,
                            Failure::new("E_INDEX_TYPE", "index must be an Integer"),
                            index.type_evidence,
                        )
                    };
                    if let Some(position) = position {
                        literal = Some(children[position]);
                    } else {
                        let error = UseFailure {
                            diagnostic: self.diagnostic(failure, at, scope),
                            evidence,
                        };
                        if let Some(error) = self.independent_failure(error) {
                            return error;
                        }
                    }
                }
            }
        }
        original
    }
}
