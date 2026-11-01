//! M4b: binder inputs a graph driver forms beyond M4's fixed value slots.
//!
//! - A written value element of a pack slot (`2`, `K + 1`, a value formal `K`)
//!   is a graph value, like a fixed value argument.
//! - A written constructor argument of a guard's support call (`Tuple[K, 2]` in
//!   `supports(Len[Tuple[K, 2]])`) is bound through the one resumable binder
//!   schedule: its signature is a graph signature node and its value inputs are
//!   graph values. Only the application completion that follows binding
//!   (`complete_application_use`, M5b) stays on the existing route and visible.
//!
//! Begin and finish mirror `reference_segment_use` (a non-formal head name)
//! followed by `bracket_use` and `form_actual_use`, so the formed term, its use
//! and every diagnostic anchor are the ones the binder's own formation produces.
use super::reference_uses::{UseContext, UseFailure};
use super::source_binding::SourceBindingState;
use super::uses::{ArgumentUse, UseId};
use super::*;
use crate::declarations::kinds::{Kind, ParameterKind};
use crate::declarations::model::{Entity, FormalRole, ScopeId, SymbolId};
use crate::declarations::references::{Step, spine};
use garns_syntax::Value;

/// A written constructor whose signature the graph is about to request.
pub(super) struct ConstructorHead<'a> {
    receiver: UseId,
    pub symbol: SymbolId,
    /// The family environment: the signature node's key and the binding's outer.
    pub environment: EnvironmentId,
    arguments: Vec<&'a Value>,
    at: &'a Value,
}

impl<'a> Session<'a> {
    fn unwrap_argument(&self, mut node: &'a Value) -> &'a Value {
        while let Some(child) = self.retained_scalar_child(node) {
            node = child;
        }
        node
    }

    /// Whether a written pack element is a value expression the graph forms:
    /// a literal or an operator expression whose names are all value formals,
    /// or a value formal itself. Types, modules, applications and indexed or
    /// member references keep the binder's own formation.
    pub(super) fn retained_pack_value_element(&self, node: &'a Value, scope: ScopeId) -> bool {
        let grammar = self.core.grammar();
        let mut pending = vec![self.unwrap_argument(node)];
        while let Some(node) = pending.pop() {
            if matches!(
                grammar.rule(node),
                "list_literal" | "set_literal" | "object_literal" | "supports_expr" | "evaluate_expr"
            ) || crate::cst::child_tokens(node).any(|token| token.text == "...")
            {
                return false;
            }
            if let Ok(Some(reference)) = spine(grammar, node) {
                if !reference.steps.is_empty() {
                    return false;
                }
                let Some(symbol) = reference.name.and_then(|name| self.core.lookup(name, scope)) else {
                    return false;
                };
                if !matches!(&self.core.symbol(symbol).entity,
                    Entity::Formal(formal) if formal.role == FormalRole::Tagged(ParameterKind::Value))
                {
                    return false;
                }
                continue;
            }
            pending.extend(crate::cst::nodes(node));
        }
        true
    }

    /// The written constructor at `node`, when it is the preflight's admitted
    /// shape (`retained_plain_constructor`): its head use and family. `None`
    /// leaves the argument to the binder's own formation.
    pub(super) fn written_constructor_head(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        depth: usize,
    ) -> Option<std::result::Result<ConstructorHead<'a>, UseFailure>> {
        let node = self.unwrap_argument(node);
        let view = spine(self.core.grammar(), node).ok()??;
        let [Step::Bracket { at, arguments }] = view.steps.as_slice() else {
            return None;
        };
        let family = view.name.and_then(|name| self.core.lookup(name, scope))?;
        if !self.retained_plain_constructor(family) {
            return None;
        }
        let (at, arguments) = (*at, arguments.clone());
        let closed = self.uses.closed();
        // `bracket_use`'s budget check, one level below the head.
        if let Err(diagnostic) = self.budget(depth + 1, at, scope) {
            return Some(Err(UseFailure {
                diagnostic,
                evidence: closed,
            }));
        }
        // `reference_segment_use`: a non-formal head name has a closed use.
        let term = match self.head(&view, scope, environment, depth) {
            Ok(term) => term,
            Err(diagnostic) => {
                return Some(Err(UseFailure {
                    diagnostic,
                    evidence: closed,
                }));
            }
        };
        let site = self.use_site(view.root, scope);
        let mut receiver = self.uses.argument(term, site, closed);
        if matches!(self.store.term(term), Term::Family { environment, .. } | Term::Bound { environment, .. } if *environment != self.store.empty_environment())
        {
            let value = self.uses.get(receiver);
            receiver = self.uses.derived(ArgumentUse {
                environment: context.environment,
                ..value
            });
        }
        // `bracket_use`: the family and environment its signature is read in.
        let family_term = self.store.unalias(self.uses.get(receiver).term);
        let (symbol, environment) = match *self.store.term(family_term) {
            // Already a formed family: `bracket_use` binds with its signature,
            // which the graph signature node at its environment returns (memo).
            Term::Family {
                symbol,
                environment,
                ..
            } => (symbol, environment),
            Term::Nominal { symbol, category }
                if category != Category::Value && category != Category::Component =>
            {
                (symbol, environment)
            }
            Term::Bound {
                symbol,
                environment: outer,
                category,
            } if category != Category::Value && category != Category::Component => (symbol, outer),
            _ => return None,
        };
        if symbol != family {
            return None;
        }
        Some(Ok(ConstructorHead {
            receiver,
            symbol,
            environment,
            arguments,
            at,
        }))
    }

    /// Begin binding a constructor's arguments with its (graph) signature, as
    /// `bracket_use` does with `bind_source_use`.
    pub(super) fn written_constructor_start(
        &mut self,
        head: &ConstructorHead<'a>,
        signature: SignatureId,
        caller: EnvironmentId,
        context: UseContext,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<SourceBindingState<'a>, UseFailure> {
        let outer_context = UseContext {
            environment: self.uses.get(head.receiver).environment,
            ..context
        };
        self.source_binding_start(
            signature,
            &head.arguments,
            caller,
            head.environment,
            context,
            outer_context,
            head.at,
            scope,
            depth,
            false,
            crate::intern::Map::default(),
        )
    }

    /// Finish the binding and complete the application, then derive the
    /// argument use exactly as `form_actual_use` does for a written reference.
    pub(super) fn written_constructor_finish(
        &mut self,
        head: ConstructorHead<'a>,
        signature: SignatureId,
        state: SourceBindingState<'a>,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<(TermId, UseId), UseFailure> {
        let family = self.store.intern(Term::Family {
            symbol: head.symbol,
            environment: head.environment,
            signature,
        });
        let (binding, bound_context, supplied) = self.source_binding_finish(state)?;
        let receiver = self.uses.get(head.receiver);
        let argument = self.complete_application_use(
            receiver,
            family,
            head.symbol,
            head.environment,
            binding,
            bound_context,
            supplied,
            head.at,
            scope,
            depth,
        )?;
        let value = self.uses.get(argument);
        let term = self.store.unalias(value.term);
        let derived = self.uses.derived(ArgumentUse { term, ..value });
        self.uses.record_base(derived, argument);
        Ok((term, derived))
    }

    /// The preflight's admitted constructor family: a plain lexical module
    /// family with formals, no specializations and no requirement clauses, so
    /// its selection is its primary body and starts no nested retained run.
    pub(super) fn retained_plain_constructor(&self, family: SymbolId) -> bool {
        let view = self.core.symbol(family);
        if view.kind() != Kind::Module
            || view.formals.is_empty()
            || self
                .registries
                .get(&family)
                .is_some_and(|registry| !registry.candidates().is_empty())
        {
            return false;
        }
        let Some(syntax) = view.origin.node() else {
            return false;
        };
        let grammar = self.core.grammar();
        !crate::cst::nodes(syntax).any(|node| {
            grammar.is(node, "template_requires_clause")
                || grammar.is(node, "template_requires_all_clause")
        })
    }
}
