//! Collection-specific assignability consumes shared checked expression facts.
use super::*;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn collection_assignable(
        &mut self,
        actual: TermId,
        expected: TermId,
        at: &'a Value,
        env: EnvironmentId,
    ) -> bool {
        let actual_key = self.collection_nominal_type(actual, env);
        let expected_key = self.collection_nominal_type(expected, env);
        if self.session.store.equivalent(actual_key, expected_key) {
            return true;
        }
        if let Some(actual_enum) = self.enum_variant_type(actual_key, env) {
            let expected = self.resource_shape_type(expected_key, env);
            if self.session.store.equivalent(actual_enum, expected) {
                return true;
            }
        }

        if let Term::Application {
            family, arguments, ..
        } = *self.session.store.term(expected_key)
        {
            let args = self.session.store.elements(arguments).collect::<Vec<_>>();
            if args.len() == 1
                && self
                    .resource_family_context(family)
                    .is_some_and(|(symbol, _)| {
                        self.session.core.symbol(symbol).kind() == Kind::BuiltinType
                            && self.session.core.symbol(symbol).name == "optional"
                    })
            {
                if self.context(actual_key).is_some_and(|(symbol, _)| {
                    self.session.core.symbol(symbol).kind() == Kind::Null
                }) {
                    return true;
                }
                return self.collection_assignable(actual, args[0], at, env);
            }
        }
        let mut scalar = at;
        let g = self.session.core.grammar();
        loop {
            let parts = nodes(scalar).collect::<Vec<_>>();
            if matches!(g.rule(scalar), "boolean_sequence" | "grouped" | "argument")
                && parts.len() == 1
            {
                scalar = parts[0];
            } else {
                break;
            }
        }
        if matches!(g.rule(scalar), "number" | "string" | "true" | "false") {
            let actual = self.resource_shape_type(actual, env);
            let expected = self.resource_shape_type(expected, env);
            return self.session.store.equivalent(actual, expected);
        }
        false
    }
}

impl<'r, 's, 'a> RuntimeChecker<'r, 's, 'a> {
    pub(super) fn collection_effective_type(&mut self, index: usize) -> Option<TermId> {
        if let Some(ty) = self.state.collection_result_types.get(&index) {
            return Some(*ty);
        }
        let fact = self.state.runtime_facts[index].clone();
        let grammar = self.state.session.core.grammar();
        let kind = grammar.rule(fact.syntax);
        if matches!(kind, "boolean_sequence" | "grouped" | "argument")
            && fact.children.len() == 1
            && !nodes(fact.syntax).any(|node| grammar.rule(node) == "boolean_operator")
        {
            let ty = self.collection_effective_type(fact.children[0])?;
            self.state.collection_result_types.insert(index, ty);
            return Some(ty);
        }
        let raw = fact.result_type?;
        let name_reference =
            if fact.view_role == super::super::expressions::ExpressionViewRole::Name {
                fact.reference
            } else {
                None
            };
        let selected = name_reference
            .and_then(|term| {
                self.state
                    .context(term)
                    .map(|(symbol, env)| (term, symbol, env))
            })
            .filter(|(_, symbol, _)| {
                matches!(
                    self.state.session.core.symbol(*symbol).kind(),
                    Kind::Target | Kind::Source | Kind::View | Kind::Predicate | Kind::Policy
                )
            })
            .or_else(|| {
                self.state
                    .context(raw)
                    .map(|(symbol, env)| (raw, symbol, env))
            });
        let mut ty = raw;
        if let Some((term, symbol, _)) = selected {
            match self.state.session.core.symbol(symbol).kind() {
                Kind::Target => ty = self.identity_type(term),
                Kind::Predicate | Kind::Policy => ty = self.builtin("Boolean"),
                Kind::Source | Kind::View => {
                    let relation = self.state.relation_fact_for(
                        self.owner,
                        self.environment,
                        term,
                        fact.syntax,
                    )?;
                    ty = self
                        .state
                        .resource_shape_type(relation.row, relation.row_environment);
                }
                _ => {}
            }
        }
        if self.state.session.core.grammar().rule(fact.syntax) == "list_literal" {
            if let Some(first) = fact.children.first() {
                let element = self.collection_effective_type(*first)?;
                ty = self.list_type(element);
            }
        }
        self.state.collection_result_types.insert(index, ty);
        Some(ty)
    }

    pub(in crate::application_report) fn collection_boolean(
        &mut self,
        at: &'a Value,
    ) -> Option<(TermId, usize)> {
        let before = self.state.diagnostics.attempted_epoch();
        let pending = self.state.defer_epoch;
        let boolean = self.builtin("Boolean");
        let result = self.collection_value(at, boolean)?;
        if !self
            .state
            .collection_assignable(result.0, boolean, at, self.environment)
        {
            self.fail(
                at,
                "E_COLLECTION_TYPE",
                "collection condition requires Boolean type",
            );
            return None;
        }
        self.collection_expression(result.1);
        if self.state.diagnostics.attempted_epoch() != before || self.state.defer_epoch != pending {
            return None;
        }
        Some(result)
    }

    pub(in crate::application_report) fn collection_expression(&mut self, root: usize) {
        let mut pending = vec![root];
        let mut callee_positions = HashSet::new();
        let mut scan = vec![root];
        let mut scanned = HashSet::new();
        while let Some(index) = scan.pop() {
            if !scanned.insert(index) {
                continue;
            }
            let fact = &self.state.runtime_facts[index];
            scan.extend(fact.children.iter().copied());
            if self.state.session.core.grammar().rule(fact.syntax) == "postfix_part"
                && crate::cst::has_token(fact.syntax, "(")
            {
                if let Some(callee) = fact.children.first() {
                    callee_positions.insert(*callee);
                }
            }
        }
        let mut seen = HashSet::new();
        while let Some(index) = pending.pop() {
            if !seen.insert(index) {
                continue;
            }
            let fact = self.state.runtime_facts[index].clone();
            let _ = self.collection_effective_type(index);
            self.collection_call(index);
            pending.extend(fact.children.iter().copied());
            let g = self.state.session.core.grammar();
            let kind = g.rule(fact.syntax);
            if kind == "number"
                && crate::cst::first_text(fact.syntax)
                    .is_some_and(|text| text.contains(['.', 'e', 'E']))
            {
                self.fail(
                    fact.syntax,
                    "E_COLLECTION_EXPRESSION",
                    "noninteger numeric literals are not lowered",
                );
            }
            if matches!(kind, "sum" | "product" | "negate" | "concatenation") {
                self.fail(
                    fact.syntax,
                    "E_COLLECTION_EXPRESSION",
                    "collection arithmetic lowering is not implemented",
                );
            }
            if let Some(reference) = fact.reference {
                if let Some((symbol, _)) = self.state.context(reference) {
                    let view = self.state.session.core.symbol(symbol);
                    let selected_kind = view.kind();
                    if matches!(selected_kind, Kind::Operation | Kind::Method | Kind::Recipe) {
                        self.fail(
                            fact.syntax,
                            "E_COLLECTION_CALL",
                            "collection expressions cannot invoke effectful callables",
                        );
                    } else if matches!(
                        selected_kind,
                        Kind::Predicate | Kind::Policy | Kind::Function | Kind::Host
                    ) && !callee_positions.contains(&index)
                        && fact.view_role != super::super::expressions::ExpressionViewRole::Call
                        && !(kind == "postfix_part" && crate::cst::has_token(fact.syntax, "("))
                        && view
                            .origin
                            .node()
                            .and_then(|node| g.first(node, "parameters"))
                            .is_some_and(|parameters| {
                                nodes(parameters).any(|node| g.rule(node) == "parameter")
                            })
                    {
                        self.fail(
                            fact.syntax,
                            "E_COLLECTION_CALL",
                            "parameterized helpers require explicit arguments",
                        );
                    }
                }
            }
            let logical = matches!(kind, "not_expr" | "condition_block" | "authority_section")
                || kind == "boolean_sequence"
                    && nodes(fact.syntax).any(|node| g.rule(node) == "boolean_operator");
            if logical {
                let boolean = self.builtin("Boolean");
                for child in &fact.children {
                    let child_index = *child;
                    let mut child = self.state.runtime_facts[child_index].clone();
                    child.result_type = self.collection_effective_type(child_index);
                    if !child.result_type.is_some_and(|ty| {
                        self.state.collection_assignable(
                            ty,
                            boolean,
                            child.syntax,
                            self.environment,
                        )
                    }) {
                        self.fail(
                            child.syntax,
                            "E_COLLECTION_TYPE",
                            "logical collection operands require Boolean type",
                        );
                    }
                }
            }
            if kind == "conditional" && fact.children.len() == 3 {
                let mut condition = self.state.runtime_facts[fact.children[0]].clone();
                condition.result_type = self.collection_effective_type(fact.children[0]);
                let mut left = self.state.runtime_facts[fact.children[1]].clone();
                left.result_type = self.collection_effective_type(fact.children[1]);
                let mut right = self.state.runtime_facts[fact.children[2]].clone();
                right.result_type = self.collection_effective_type(fact.children[2]);
                let boolean = self.builtin("Boolean");
                if !condition.result_type.is_some_and(|ty| {
                    self.state.collection_assignable(
                        ty,
                        boolean,
                        condition.syntax,
                        self.environment,
                    )
                }) {
                    self.fail(
                        condition.syntax,
                        "E_COLLECTION_TYPE",
                        "conditional requires Boolean condition",
                    );
                }
                if !left
                    .result_type
                    .zip(right.result_type)
                    .is_some_and(|(left, right_type)| {
                        self.state.collection_assignable(
                            right_type,
                            left,
                            right.syntax,
                            self.environment,
                        )
                    })
                {
                    self.fail(
                        right.syntax,
                        "E_COLLECTION_TYPE",
                        "conditional branches have incompatible types",
                    );
                }
            }
            if matches!(kind, "list_literal" | "set_literal") {
                let container = self
                    .collection_effective_type(index)
                    .map(|ty| self.state.resource_shape_type(ty, self.environment));
                let element = container.and_then(|container| {
                    match *self.state.session.store.term(container) {
                        Term::Application { arguments, .. } => {
                            let args = self
                                .state
                                .session
                                .store
                                .elements(arguments)
                                .collect::<Vec<_>>();
                            if args.len() == 1 { Some(args[0]) } else { None }
                        }
                        _ => None,
                    }
                });
                if let Some(element) = element {
                    for child in &fact.children {
                        let child_index = *child;
                        let mut child = self.state.runtime_facts[child_index].clone();
                        child.result_type = self.collection_effective_type(child_index);
                        if !child.result_type.is_some_and(|actual| {
                            self.state.collection_assignable(
                                actual,
                                element,
                                child.syntax,
                                self.environment,
                            )
                        }) {
                            self.fail(
                                child.syntax,
                                "E_COLLECTION_TYPE",
                                "collection literal elements have incompatible types",
                            );
                        }
                    }
                } else {
                    self.fail(
                        fact.syntax,
                        "E_COLLECTION_TYPE",
                        "collection literal requires an element type",
                    );
                }
            }
            if kind != "comparison" || fact.children.len() < 2 {
                continue;
            }
            let left = self.state.runtime_facts[fact.children[0]].clone();
            let Some(left_type) = self.collection_effective_type(fact.children[0]) else {
                self.fail(
                    left.syntax,
                    "E_COLLECTION_TYPE",
                    "collection operands require a value type",
                );
                continue;
            };
            for child in fact.children.iter().skip(1) {
                let right = self.state.runtime_facts[*child].clone();
                let Some(right_type) = self.collection_effective_type(*child) else {
                    self.fail(
                        right.syntax,
                        "E_COLLECTION_TYPE",
                        "collection operands require a value type",
                    );
                    continue;
                };
                let valid = if crate::cst::has_token(fact.syntax, "in") {
                    let container = self.state.resource_shape_type(right_type, self.environment);
                    match *self.state.session.store.term(container) {
                        Term::Application {
                            family, arguments, ..
                        } => {
                            let args = self
                                .state
                                .session
                                .store
                                .elements(arguments)
                                .collect::<Vec<_>>();
                            args.len() == 1
                                && self.state.resource_family_context(family).is_some_and(
                                    |(symbol, _)| {
                                        self.state.session.core.symbol(symbol).kind()
                                            == Kind::BuiltinType
                                            && matches!(
                                                self.state
                                                    .session
                                                    .core
                                                    .symbol(symbol)
                                                    .name
                                                    .as_str(),
                                                "list" | "set"
                                            )
                                    },
                                )
                                && self.state.collection_assignable(
                                    left_type,
                                    args[0],
                                    left.syntax,
                                    self.environment,
                                )
                        }
                        _ => false,
                    }
                } else {
                    self.state.collection_assignable(
                        right_type,
                        left_type,
                        right.syntax,
                        self.environment,
                    )
                };
                if !valid {
                    self.fail(
                        fact.syntax,
                        "E_COLLECTION_TYPE",
                        "comparison operands have incompatible collection types",
                    );
                }
            }
        }
    }
}
