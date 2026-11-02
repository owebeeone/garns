//! Source-only scalar/Boolean plans. Calls are an inventory, never a demand schedule.
use super::resolve::Answer;
use super::*;
use crate::cst::{child_tokens, first_text, nodes};
use crate::declarations::kinds::Kind;
use crate::declarations::model::{Diagnostic, Entity, ScopeId, SymbolId};
use crate::declarations::references::{Step, spine};
use crate::intern::{Map, map};
use garns_syntax::Value;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct ExprId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BooleanOp {
    And,
    Or,
    Implies,
}

#[derive(Clone)]
pub(super) struct CallSpec<'a> {
    pub primary: SymbolId,
    pub arguments: Vec<&'a Value>,
    pub source: &'a Value,
    /// M1: a member-of-application call `F[args].Name` names the member. Such
    /// calls are planned only inside member-alias bodies.
    pub member: Option<&'a str>,
    /// M1b: `primary` is a captured module formal and the call reads `member`
    /// of the application bound to it (`Head.Key`).
    pub formal: bool,
}

pub(super) enum ExpressionKind<'a> {
    SourceUse {
        probe: bool,
        /// Keep the operand explicit: a selected alias body can itself contain
        /// supports(...), which must not be mistaken for the outer probe.
        operand: &'a Value,
    },
    Scalar {
        calls: Vec<CallSpec<'a>>,
    },
    Concept(CallSpec<'a>),
    Support(CallSpec<'a>),
    Not(ExprId),
    Boolean {
        operands: Vec<ExprId>,
        operators: Vec<BooleanOp>,
    },
}

pub(super) struct ExpressionPlan<'a> {
    pub source: &'a Value,
    pub scope: ScopeId,
    pub kind: ExpressionKind<'a>,
}

type PlanKey = (usize, ScopeId, EnvironmentId, bool, bool, bool);

pub(super) struct ExpressionPlans<'a> {
    entries: Vec<Rc<ExpressionPlan<'a>>>,
    cache: Map<PlanKey, Option<ExprId>>,
}

impl Default for ExpressionPlans<'_> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            cache: map(),
        }
    }
}

impl<'a> ExpressionPlans<'a> {
    /// Member existence uses the same source-probe producer as other supports
    /// expressions; only its result cache/evaluation owner differs from value mode.
    pub(super) fn member_probe(&mut self, source: &'a Value, scope: ScopeId) -> ExprId {
        let id = ExprId(u32::try_from(self.entries.len()).expect("expression plan capacity"));
        self.entries.push(Rc::new(ExpressionPlan {
            source,
            scope,
            kind: ExpressionKind::SourceUse {
                probe: true,
                operand: source,
            },
        }));
        id
    }
    pub(super) fn source_value(&mut self, source: &'a Value, scope: ScopeId) -> ExprId {
        let id = ExprId(u32::try_from(self.entries.len()).expect("expression plan capacity"));
        self.entries.push(Rc::new(ExpressionPlan {
            source,
            scope,
            kind: ExpressionKind::SourceUse {
                probe: false,
                operand: source,
            },
        }));
        id
    }
    pub(super) fn get(&self, id: ExprId) -> &ExpressionPlan<'a> {
        &self.entries[id.0 as usize]
    }
    pub(super) fn shared(&self, id: ExprId) -> Rc<ExpressionPlan<'a>> {
        self.entries[id.0 as usize].clone()
    }
}

enum Draft<'a> {
    Ready(ExpressionKind<'a>),
    Alias(&'a Value, bool),
    Not(&'a Value),
    Boolean(Vec<&'a Value>, Vec<BooleanOp>),
}

enum Work<'a> {
    Enter(&'a Value, bool),
    Finish(&'a Value, bool, Draft<'a>),
}

impl<'a> Session<'a> {
    /// A mode-invalid or unsupported source returns None before retained work.
    /// Include the proof environment in the cache: an outer binding which was
    /// atomic in one application must not admit a structural binding in another.
    pub(super) fn retained_expression_plan(
        &mut self,
        source: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        condition: bool,
    ) -> Answer<Option<ExprId>> {
        let members = self.retained_member_calls.get();
        let source_graph = self.source_active;
        let key = |node: &Value, mode| {
            (
                node as *const Value as usize,
                scope,
                environment,
                mode,
                members,
                source_graph,
            )
        };
        let root_key = key(source, condition);
        if let Some(&found) = self.retained_expression_plans.cache.get(&root_key) {
            return Ok(found);
        }
        if condition && let Err(error) = self.evaluator.validate_condition_modes(source) {
            if source_graph {
                return Err(self.diagnostic(
                    Failure::new(error.code.diagnostic(), error.message),
                    source,
                    scope,
                ));
            }
            self.retained_expression_plans.cache.insert(root_key, None);
            return Ok(None);
        }
        let mut pending = vec![Work::Enter(source, condition)];
        while let Some(work) = pending.pop() {
            self.retained_preflight_node();
            match work {
                Work::Enter(node, mode) => {
                    if self
                        .retained_expression_plans
                        .cache
                        .contains_key(&key(node, mode))
                    {
                        continue;
                    }
                    let Some(draft) =
                        self.retained_expression_draft(node, scope, environment, mode)
                    else {
                        self.retained_expression_plans
                            .cache
                            .insert(key(node, mode), None);
                        continue;
                    };
                    let children = match &draft {
                        Draft::Ready(_) => Vec::new(),
                        Draft::Alias(child, child_mode) => vec![(*child, *child_mode)],
                        Draft::Not(child) => vec![(*child, mode)],
                        Draft::Boolean(children, _) => {
                            children.iter().map(|child| (*child, mode)).collect()
                        }
                    };
                    pending.push(Work::Finish(node, mode, draft));
                    pending.extend(
                        children
                            .into_iter()
                            .rev()
                            .map(|(child, mode)| Work::Enter(child, mode)),
                    );
                }
                Work::Finish(node, mode, draft) => {
                    let child = |this: &Self, node, mode| {
                        this.retained_expression_plans.cache[&key(node, mode)]
                    };
                    let kind = match draft {
                        Draft::Ready(kind) => Some(kind),
                        Draft::Alias(target, child_mode) => {
                            let found = child(self, target, child_mode);
                            self.retained_expression_plans
                                .cache
                                .insert(key(node, mode), found);
                            continue;
                        }
                        Draft::Not(target) => child(self, target, mode).map(ExpressionKind::Not),
                        Draft::Boolean(targets, operators) => targets
                            .into_iter()
                            .map(|target| child(self, target, mode))
                            .collect::<Option<Vec<_>>>()
                            .map(|operands| ExpressionKind::Boolean {
                                operands,
                                operators,
                            }),
                    };
                    let found = kind.map(|kind| {
                        let id = ExprId(self.retained_expression_plans.entries.len() as u32);
                        self.retained_expression_plans
                            .entries
                            .push(Rc::new(ExpressionPlan {
                                source: node,
                                scope,
                                kind,
                            }));
                        id
                    });
                    self.retained_expression_plans
                        .cache
                        .insert(key(node, mode), found);
                }
            }
        }
        Ok(self.retained_expression_plans.cache[&root_key])
    }

    fn retained_expression_draft(
        &self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        condition: bool,
    ) -> Option<Draft<'a>> {
        let rule = self.core.grammar().rule(node);
        let parts: Vec<_> = nodes(node).collect();
        if matches!(rule, "boolean_sequence" | "argument_boolean") {
            if parts.len() == 1 {
                return Some(Draft::Alias(parts[0], condition));
            }
            if parts.is_empty() || parts.len() % 2 != 1 {
                return None;
            }
            let mut operators = Vec::new();
            for operator in parts.iter().skip(1).step_by(2) {
                if !self.core.grammar().is(operator, "boolean_operator") {
                    return None;
                }
                operators.push(match first_text(operator)? {
                    "and" => BooleanOp::And,
                    "or" => BooleanOp::Or,
                    "implies" => BooleanOp::Implies,
                    _ => return None,
                });
            }
            return Some(Draft::Boolean(
                parts.into_iter().step_by(2).collect(),
                operators,
            ));
        }
        if matches!(rule, "plain_and" | "open_and" | "plain_or" | "open_or") {
            let operator = if matches!(rule, "plain_and" | "open_and") {
                BooleanOp::And
            } else {
                BooleanOp::Or
            };
            if parts.is_empty() {
                return None;
            }
            let operators = vec![operator; parts.len() - 1];
            return Some(Draft::Boolean(parts, operators));
        }
        if rule == "not_expr" {
            return (parts.len() == 1).then(|| Draft::Not(parts[0]));
        }
        if matches!(
            rule,
            "grouped" | "type_ref" | "type_expr" | "argument_type_expr"
        ) && parts.len() == 1
        {
            return Some(Draft::Alias(parts[0], condition));
        }
        if rule == "argument" {
            return parts.last().map(|child| Draft::Alias(child, condition));
        }
        if rule == "evaluate_expr" {
            return (condition && parts.len() == 1).then(|| Draft::Alias(parts[0], false));
        }
        if rule == "supports_expr" {
            if !condition {
                return None;
            }
            let source = *parts.first()?;
            if self.source_active {
                if let Some(reference) = spine(self.core.grammar(), source).ok().flatten() {
                    let enabled = self.retained_member_calls.replace(true);
                    let call = self.retained_member_call(source, &reference, scope);
                    self.retained_member_calls.set(enabled);
                    if let Some(call) = call {
                        return Some(Draft::Ready(ExpressionKind::Support(call)));
                    }
                }
                if let Some(call) = self.retained_call_spec(source, scope, true) {
                    if !matches!(
                        self.core.symbol(call.primary).entity,
                        crate::declarations::model::Entity::Formal(_)
                    ) {
                        return Some(Draft::Ready(ExpressionKind::Support(call)));
                    }
                }
                return Some(Draft::Ready(ExpressionKind::SourceUse {
                    probe: true,
                    operand: source,
                }));
            }
            let call = self.retained_call_spec(source, scope, true)?;
            if !self.retained_call_arguments(&call, scope, environment, true) {
                return None;
            }
            return Some(Draft::Ready(ExpressionKind::Support(call)));
        }
        if condition {
            return None;
        }
        if self.source_active {
            if let Some(call) = self.retained_call_spec(node, scope, false) {
                return Some(Draft::Ready(ExpressionKind::Concept(call)));
            }
            return Some(Draft::Ready(ExpressionKind::SourceUse {
                probe: false,
                operand: node,
            }));
        }
        if let Some(call) = self.retained_call_spec(node, scope, false) {
            if !self.retained_call_arguments(&call, scope, environment, false) {
                return None;
            }
            return Some(Draft::Ready(ExpressionKind::Concept(call)));
        }
        self.retained_scalar_calls(node, scope, environment)
            .map(|calls| Draft::Ready(ExpressionKind::Scalar { calls }))
    }

    pub(super) fn retained_call_spec(
        &self,
        source: &'a Value,
        scope: ScopeId,
        allow_module: bool,
    ) -> Option<CallSpec<'a>> {
        let reference = spine(self.core.grammar(), source).ok()??;
        let primary = self.core.lookup(reference.name?, scope)?;
        let kind = self.core.symbol(primary).kind();
        if kind != Kind::Concept && !(allow_module && kind == Kind::Module) {
            return None;
        }
        let arguments = if reference.steps.is_empty() && kind == Kind::Concept {
            // A bare generic family in supports is a valid entity, not an
            // empty-argument application. Value-mode concepts do apply defaults.
            if allow_module && !self.core.symbol(primary).formals.is_empty() {
                return None;
            }
            Vec::new()
        } else if reference.steps.len() == 1 {
            let Step::Bracket { arguments, .. } = reference.steps.into_iter().next()? else {
                return None;
            };
            arguments
        } else {
            return None;
        };
        Some(CallSpec {
            primary,
            arguments,
            source,
            member: None,
            formal: false,
        })
    }

    /// A member-of-application call admitted while planning a member body.
    fn retained_member_call(
        &self,
        node: &'a Value,
        reference: &crate::declarations::references::Spine<'a>,
        scope: ScopeId,
    ) -> Option<CallSpec<'a>> {
        if !self.retained_member_calls.get() {
            return None;
        }
        let [Step::Bracket { arguments, .. }, Step::Member { name, .. }] =
            reference.steps.as_slice()
        else {
            return None;
        };
        let primary = self.core.lookup(reference.name?, scope)?;
        if self.core.symbol(primary).kind() != Kind::Module {
            return None;
        }
        Some(CallSpec {
            primary,
            arguments: arguments.clone(),
            source: node,
            member: Some(name),
            formal: false,
        })
    }

    /// M1b: `Head.Name` on a module formal that the certified family captures.
    /// The bound application is known only after matching; roots certify it
    /// against their actual module arguments (`retained_formal_universe`).
    fn retained_formal_member_call(
        &self,
        node: &'a Value,
        reference: &crate::declarations::references::Spine<'a>,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Option<CallSpec<'a>> {
        let [Step::Member { name, .. }] = reference.steps.as_slice() else {
            return None;
        };
        let formal = self.core.lookup(reference.name?, scope)?;
        let Entity::Formal(view) = &self.core.symbol(formal).entity else {
            return None;
        };
        if view.role != crate::declarations::model::FormalRole::Module
            || view.default.is_some()
            || view.constraint.is_some()
        {
            return None;
        }
        // An unbound formal is admitted while its family is certified (it is
        // captured by that family's selection). A formal bound to a module
        // application is admitted in any context: execution re-plans with the
        // captured binding, and a root's own preflight plans with its actual
        // arguments, which root certification covers. The decision for one
        // plan key never depends on which of the two planned it first.
        let admitted = match self.store.binding(environment, formal) {
            None => {
                self.retained_preflight_family.get().is_some()
                    && self.retained_family_formal(formal)
            }
            Some(term) => matches!(
                self.store.term(self.store.unalias(term)),
                Term::Application {
                    category: Category::Module,
                    ..
                }
            ),
        };
        if !admitted {
            return None;
        }
        Some(CallSpec {
            primary: formal,
            arguments: Vec::new(),
            source: node,
            member: Some(name),
            formal: true,
        })
    }

    /// M1: plan a member alias's right-hand side, admitting member calls.
    pub(super) fn retained_member_plan(
        &mut self,
        source: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Answer<Option<ExprId>> {
        let previous = self.retained_member_calls.replace(true);
        let result = self.retained_expression_plan(source, scope, environment, false);
        self.retained_member_calls.set(previous);
        result
    }

    fn retained_call_arguments(
        &self,
        call: &CallSpec<'a>,
        scope: ScopeId,
        environment: EnvironmentId,
        constructors: bool,
    ) -> bool {
        self.retained_applied_arguments(
            call.primary,
            &call.arguments,
            scope,
            environment,
            constructors,
        )
    }

    /// The arguments of an application of `primary`. M4b: a constructor is
    /// admitted only where its receiving formal is known and takes a module by
    /// kind (an unconstrained module formal or the pack); after an expansion the
    /// receiving position is unknown.
    fn retained_applied_arguments(
        &self,
        primary: SymbolId,
        arguments: &[&'a Value],
        scope: ScopeId,
        environment: EnvironmentId,
        constructors: bool,
    ) -> bool {
        let mut expanded = false;
        arguments.iter().enumerate().all(|(index, &argument)| {
            let receiving =
                constructors && !expanded && self.retained_constructor_slot(primary, index);
            let inner = self.retained_scalar_child(argument).unwrap_or(argument);
            expanded |= self.core.grammar().is(inner, "pack_expansion");
            self.retained_call_argument(argument, scope, environment, receiving)
        })
    }

    /// Whether the callee's formal at `index` (or its trailing pack) receives a
    /// module by kind only: an unconstrained, undefaulted module formal or a pack.
    fn retained_constructor_slot(&self, callee: SymbolId, index: usize) -> bool {
        let formals = &self.core.symbol(callee).formals;
        let formal = formals.get(index).copied().or_else(|| {
            formals.last().copied().filter(|&last| {
                matches!(&self.core.symbol(last).entity, Entity::Formal(view) if view.role == crate::declarations::model::FormalRole::Pack)
            })
        });
        let Some(formal) = formal else {
            return false;
        };
        let Entity::Formal(view) = &self.core.symbol(formal).entity else {
            return false;
        };
        match view.role {
            crate::declarations::model::FormalRole::Pack => true,
            crate::declarations::model::FormalRole::Module => {
                view.constraint.is_none() && view.default.is_none()
            }
            _ => false,
        }
    }

    fn retained_call_argument(
        &self,
        argument: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        constructors: bool,
    ) -> bool {
        // I7: an expansion of an admitted pack formal forms through the
        // shared source binder; its child atoms compose structurally.
        let inner = self.retained_scalar_child(argument).unwrap_or(argument);
        if self.core.grammar().is(inner, "pack_expansion") {
            self.retained_pack_expansion(inner, scope, environment)
        } else {
            self.retained_scalar_syntax(argument, scope, environment)
                || (constructors && self.retained_written_constructor(argument, scope, environment))
        }
    }

    /// M4b: admitted only in `supports` guard arguments (`constructors`). In a
    /// member call (`Len[Tuple[T...]].Result` in a recursive body) it would move
    /// that recursion onto structural composition that grows quadratically;
    /// member and concept calls keep excluding it.
    ///
    /// A written application of a plain lexical module family (no
    /// specializations, no requirement clauses) whose own arguments are admitted
    /// call arguments, such as `Tuple[K, 2]` in `supports(Len[Tuple[K, 2]])`. Its
    /// selection is the family's primary body, so forming it in a graph task
    /// starts no nested retained run. Its child atoms compose through the same
    /// structural paths as an already formed constructor (I6b).
    fn retained_written_constructor(
        &self,
        argument: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> bool {
        let mut node = argument;
        while let Some(child) = self.retained_scalar_child(node) {
            node = child;
        }
        self.retained_preflight_node();
        let Ok(Some(reference)) = spine(self.core.grammar(), node) else {
            return false;
        };
        let [Step::Bracket { arguments, .. }] = reference.steps.as_slice() else {
            return false;
        };
        let Some(family) = reference
            .name
            .and_then(|name| self.core.lookup(name, scope))
        else {
            return false;
        };
        if !self.retained_plain_constructor(family) {
            return false;
        }
        self.retained_applied_arguments(family, arguments, scope, environment, true)
    }

    fn retained_scalar_calls(
        &self,
        source: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Option<Vec<CallSpec<'a>>> {
        let mut pending = vec![source];
        let mut calls = Vec::new();
        while let Some(node) = pending.pop() {
            self.retained_preflight_node();
            let rule = self.core.grammar().rule(node);
            if let Some(child) = self.retained_scalar_child(node) {
                pending.push(child);
                continue;
            }
            if matches!(
                rule,
                "supports_expr"
                    | "evaluate_expr"
                    | "list_literal"
                    | "set_literal"
                    | "object_literal"
                    | "not_expr"
                    | "plain_and"
                    | "open_and"
                    | "plain_or"
                    | "open_or"
            ) || (matches!(rule, "boolean_sequence" | "argument_boolean")
                && nodes(node).count() != 1)
                || child_tokens(node).any(|token| token.text == "...")
            {
                return None;
            }
            if let Some(reference) = spine(self.core.grammar(), node).ok()? {
                // I7: pack builtins and pack indexing over an admitted pack formal.
                if !reference.steps.is_empty()
                    && let Some(children) =
                        self.retained_pack_reference(&reference, scope, environment)
                {
                    pending.extend(children);
                    continue;
                }
                // M1b: `Head.Name` on a captured module formal.
                if let Some(call) =
                    self.retained_formal_member_call(node, &reference, scope, environment)
                {
                    calls.push(call);
                    continue;
                }
                // M1: `F[args].Name` on a module family, in a member-alias body.
                if let Some(call) = self.retained_member_call(node, &reference, scope) {
                    if !self.retained_call_arguments(&call, scope, environment, false) {
                        return None;
                    }
                    calls.push(call);
                    continue;
                }
                if let Some(name) = reference.name {
                    if let Some(symbol) = self.core.lookup(name, scope) {
                        if self.core.symbol(symbol).kind() == Kind::Concept {
                            let call = self.retained_call_spec(node, scope, false)?;
                            if !self.retained_call_arguments(&call, scope, environment, false) {
                                return None;
                            }
                            calls.push(call);
                            continue;
                        }
                        if !matches!(
                            self.core.symbol(symbol).entity,
                            Entity::Formal(_) | Entity::Builtin(_)
                        ) || self
                            .store
                            .binding(environment, symbol)
                            // A bound formal holds any admitted argument term (I6b constructor
                            // applications included), so planning with the binding
                            // agrees with preflight planning without it.
                            .is_some_and(|term| !self.retained_argument_term(term))
                        {
                            return None;
                        }
                    }
                    if !reference.steps.is_empty() {
                        return None;
                    }
                    // An absent bare name is still a semantic error, not an
                    // unsupported syntax shape. Do not demand it during preflight.
                    continue;
                }
                if !reference.steps.is_empty() {
                    return None;
                }
            }
            pending.extend(nodes(node).collect::<Vec<_>>().into_iter().rev());
        }
        Some(calls)
    }

    /// Peel one transparent layer before reference decoding. Re-decoding every
    /// suffix of a nested wrapper chain would make a scalar scan quadratic.
    pub(super) fn retained_scalar_child(&self, node: &'a Value) -> Option<&'a Value> {
        let rule = self.core.grammar().rule(node);
        let mut parts = nodes(node);
        if rule == "argument" {
            return parts.last();
        }
        if matches!(
            rule,
            "grouped"
                | "type_ref"
                | "type_expr"
                | "argument_type_expr"
                | "boolean_sequence"
                | "argument_boolean"
        ) {
            let only = parts.next()?;
            if parts.next().is_none() {
                return Some(only);
            }
        }
        None
    }

    pub(super) fn retained_concept_body(&self, symbol: SymbolId) -> Answer<&'a Value> {
        let view = self.core.symbol(symbol);
        let Some(syntax) = view.origin.node() else {
            return Err(Diagnostic {
                code: "E_INTERNAL",
                message: "concept has no syntax".into(),
                file: self.core.scope_file(view.scope).into(),
                line: 1,
                column: 1,
                related: Vec::new(),
                source_node: None,
                cycle_origin: None,
            });
        };
        nodes(syntax)
            .filter(|node| {
                !matches!(
                    self.core.grammar().rule(node),
                    "name"
                        | "template_parameters"
                        | "template_requires_clause"
                        | "template_requires_all_clause"
                        | "type_ref"
                )
            })
            .last()
            .ok_or_else(|| {
                self.diagnostic(
                    Failure::new("E_CONSTANT_INVALID_VALUE", "missing concept condition"),
                    syntax,
                    view.scope,
                )
            })
    }
}
