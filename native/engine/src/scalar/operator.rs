//! Apply one authored scalar operation to formed immediate operands. The
//! shallow view keeps original tokens/spans but cannot revisit operand syntax.
//! Arithmetic and noncomputing validity remain owned by garns_values.
use super::Evaluators;
use garns_syntax::{Node, Parser, Span, Token, Value};
use garns_values::validity::{Description, ValidityHost};
use garns_values::{Constant, ConstantType, Dependence, ErrorCode, EvalError, Host};

pub(super) struct OperatorOperand {
    pub value: Result<Constant, EvalError>,
    pub description: Result<Description, EvalError>,
    pub dependent: Dependence,
    /// Local caller-owned recipe handle. The values evaluator never interprets it.
    pub value_proof: Option<u32>,
}

pub(super) enum OperatorSyntax<'a> {
    Boolean { operands: &'a [&'a Value] },
    List,
    Unary { operand: &'a Value },
    Binary { left: &'a Value, token: &'a Token, right: &'a Value },
}

#[derive(Default, Debug)]
pub(super) struct OperatorWork {
    pub frames: u64,
    pub computations: u64,
    pub validity_nodes: u64,
    pub lookups: u64,
    pub descriptions: u64,
    pub view_nodes: u64,
    pub view_tokens: u64,
}

pub(super) struct OperatorResult {
    pub value: Result<Constant, EvalError>,
    /// Checked only after success or a dependent/deferrable evaluation failure,
    /// matching constant_use. The caller applies its existing error precedence.
    pub description: Option<Result<Description, EvalError>>,
    pub value_proof: Option<u32>,
    pub work: OperatorWork,
}

struct OperatorHost<'s, D, J> {
    slots: &'s [OperatorOperand],
    visited: Vec<bool>,
    can_defer: D,
    join: J,
    work: OperatorWork,
}

fn slot(node: &Value) -> Option<usize> {
    let Value::Tree(node) = node else {
        return None;
    };
    if node.children.len() != 1 {
        return None;
    }
    let Value::Token(token) = &node.children[0] else {
        return None;
    };
    token.text.parse().ok()
}

impl<'a, D: Fn(&Dependence) -> bool, J> Host<'a> for OperatorHost<'_, D, J> {
    fn lookup(&mut self, node: &'a Value) -> Result<Constant, EvalError> {
        let index = slot(node).expect("operator view contains only indexed reference leaves");
        self.visited[index] = true;
        self.work.lookups += 1;
        self.slots[index].value.clone()
    }

    fn dependence(&self, node: &'a Value) -> Dependence {
        if let Some(index) = slot(node) {
            return self.slots[index].dependent.clone();
        }
        let mut dependent = Dependence::new();
        for (index, operand) in self.slots.iter().enumerate() {
            if self.visited[index] {
                dependent.extend(&operand.dependent);
            }
        }
        dependent
    }

    fn can_defer(&self, dependent: &Dependence) -> bool {
        (self.can_defer)(dependent)
    }
}

impl<'a, D, J: FnMut(Option<u32>, Option<u32>) -> Option<u32>> ValidityHost<'a> for OperatorHost<'_, D, J> {
    fn describe(&mut self, node: &'a Value) -> Result<Description, EvalError> {
        let index = slot(node).expect("operator validity sees only indexed reference leaves");
        self.work.descriptions += 1;
        self.slots[index].description.clone()
    }

    fn join_proof(&mut self, left: Option<u32>, right: Option<u32>) -> Option<u32> {
        (self.join)(left, right)
    }
}

fn span(value: &Value) -> Option<Span> {
    match value {
        Value::Tree(node) => node.span,
        Value::Token(token) => Some(token.span),
    }
}

fn invalid(message: &str) -> Box<EvalError> {
    Box::new(EvalError::new(ErrorCode::Unsupported, message))
}

fn make_view(
    parser: &Parser,
    authored: &Value,
    syntax: OperatorSyntax<'_>,
) -> Result<(Value, usize, u64), Box<EvalError>> {
    let Value::Tree(original) = authored else {
        return Err(invalid("formed operator requires an authored tree"));
    };
    let id = |name| parser.table.symbols.iter().position(|s| s == name);
    let identifier = id("identifier").ok_or_else(|| invalid("missing identifier rule"))?;
    let name = id("NAME").ok_or_else(|| invalid("missing identifier token"))?;
    let leaf = |operand: &Value, index: usize| -> Result<Value, Box<EvalError>> {
        let origin = span(operand).ok_or_else(|| invalid("formed operand has no span"))?;
        Ok(Value::Tree(Node {
            depth: 1,
            kind: identifier,
            children: vec![Value::Token(Token { kind: name, text: index.to_string(), span: origin })],
            span: Some(origin),
            container: Some(origin),
        }))
    };
    let (children, arity, tokens) = match syntax {
        OperatorSyntax::Boolean { operands } => {
            let mut index = 0;
            let mut children = Vec::new();
            for child in &original.children {
                if operands.get(index).is_some_and(|operand| std::ptr::eq(*operand, child)) {
                    children.push(leaf(child, index)?);
                    index += 1;
                } else {
                    fn copy_operator(value: &Value) -> Value {
                        match value {
                            Value::Token(token) => Value::Token(token.clone()),
                            Value::Tree(node) => Value::Tree(Node {
                                kind: node.kind,
                                depth: node.depth,
                                children: node.children.iter().map(copy_operator).collect(),
                                span: node.span,
                                container: node.container,
                            }),
                        }
                    }
                    children.push(copy_operator(child));
                }
            }
            if index != operands.len() {
                return Err(invalid("Boolean operands do not match authored source"));
            }
            (children, index, index as u64 + 1)
        }
        OperatorSyntax::List => {
            if parser.symbol(original.kind) != "list_literal" {
                return Err(invalid("list view requires authored list"));
            }
            let mut children = Vec::new();
            let mut arity = 0;
            let mut tokens = 1;
            for child in &original.children {
                match child {
                    Value::Token(t) => {
                        children.push(Value::Token(t.clone()));
                        tokens += 1;
                    }
                    Value::Tree(_) => {
                        children.push(leaf(child, arity)?);
                        arity += 1;
                        tokens += 1;
                    }
                }
            }
            (children, arity, tokens)
        }
        OperatorSyntax::Binary { left, token, right } => {
            if !matches!(parser.symbol(original.kind), "sum" | "product" | "concatenation" | "comparison") {
                return Err(invalid("formed binary view requires an arithmetic, concatenation or comparison node"));
            }
            (vec![leaf(left, 0)?, Value::Token(token.clone()), leaf(right, 1)?], 2, 3)
        }
        OperatorSyntax::Unary { operand } => {
            if !matches!(parser.symbol(original.kind), "negate" | "not_expr") {
                return Err(invalid("formed unary view requires an authored unary node"));
            }
            let mut children = Vec::with_capacity(original.children.len());
            let mut operands = 0;
            let mut tokens = 1;
            for child in &original.children {
                match child {
                    Value::Token(token) => {
                        children.push(Value::Token(token.clone()));
                        tokens += 1;
                    }
                    Value::Tree(_) => {
                        children.push(leaf(operand, 0)?);
                        operands += 1;
                    }
                }
            }
            if operands != 1 {
                return Err(invalid("formed unary view requires exactly one operand"));
            }
            (children, 1, tokens)
        }
    };
    Ok((
        Value::Tree(Node {
            depth: 2,
            kind: original.kind,
            children,
            span: original.span,
            container: original.container,
        }),
        arity,
        tokens,
    ))
}

/// Probe one shallow operation without computing its operands. In particular,
/// supports checks declared runtime fields using their types, not their values.
pub(super) fn validate_operator(
    evaluators: &Evaluators<'_>,
    authored: &Value,
    syntax: OperatorSyntax<'_>,
    operands: &[OperatorOperand],
    join_proof: impl FnMut(Option<u32>, Option<u32>) -> Option<u32>,
) -> Result<(Result<Description, EvalError>, OperatorWork), Box<EvalError>> {
    let (view, arity, view_tokens) = make_view(evaluators.parser, authored, syntax)?;
    if operands.len() != arity {
        return Err(invalid("formed validity operand count mismatch"));
    }
    let mut host = OperatorHost {
        slots: operands,
        visited: vec![false; arity],
        can_defer: |_: &Dependence| false,
        join: join_proof,
        work: OperatorWork { view_nodes: arity as u64 + 1, view_tokens, ..Default::default() },
    };
    let (result, nodes) = evaluators.validity().probe_measured(&view, &mut host);
    host.work.validity_nodes = nodes;
    Ok((result, host.work))
}

pub(super) fn combine_operator(
    evaluators: &Evaluators<'_>,
    authored: &Value,
    syntax: OperatorSyntax<'_>,
    operands: &[OperatorOperand],
    expected: Option<ConstantType>,
    can_defer: impl Fn(&Dependence) -> bool,
    join_proof: impl FnMut(Option<u32>, Option<u32>) -> Option<u32>,
) -> Result<OperatorResult, Box<EvalError>> {
    let (view, arity, view_tokens) = make_view(evaluators.parser, authored, syntax)?;
    if operands.len() != arity {
        return Err(invalid("formed operator operand count mismatch"));
    }
    let mut host = OperatorHost {
        slots: operands,
        visited: vec![false; arity],
        can_defer,
        join: join_proof,
        work: OperatorWork { view_nodes: arity as u64 + 1, view_tokens, ..Default::default() },
    };
    // Both evaluators borrow the local view only for this synchronous call. No
    // synthetic node or reference can escape into the Session's source lifetime.
    let (value, count) = evaluators.value().evaluate_measured(&view, &mut host, expected);
    host.work.frames = count.frames;
    host.work.computations = count.computations;
    let check = value.is_ok()
        || value.as_ref().err().is_some_and(|EvalError { code, dependent, .. }| {
            matches!(code, ErrorCode::Dependent)
                || (!matches!(code, ErrorCode::Unsupported)
                    && dependent.as_ref().is_some_and(|d| (host.can_defer)(d)))
        });
    let description = if check {
        let (result, count) = evaluators.validity().probe_measured(&view, &mut host);
        host.work.validity_nodes = count;
        Some(result)
    } else {
        None
    };
    let mut value_proof = None;
    for (index, operand) in operands.iter().enumerate() {
        if host.visited[index] {
            value_proof = (host.join)(value_proof, operand.value_proof);
        }
    }
    Ok(OperatorResult { value, description, value_proof, work: host.work })
}

#[cfg(test)]
mod tests {
    use super::{
        Constant, Dependence, Description, ErrorCode, EvalError, OperatorOperand, OperatorResult,
        Evaluators, OperatorSyntax, Parser, Value, combine_operator, span,
    };
    use garns_values::{ConstantType, validity::ValidType};

    fn find<'a>(parser: &Parser, root: &'a Value, rule: &str) -> &'a Value {
        let mut pending = vec![root];
        while let Some(value) = pending.pop() {
            if let Value::Tree(node) = value {
                if parser.symbol(node.kind) == rule {
                    return value;
                }
                pending.extend(node.children.iter().rev());
            }
        }
        panic!("missing operator {rule}");
    }

    fn pair(node: &Value) -> OperatorSyntax<'_> {
        let Value::Tree(node) = node else { panic!("operator tree required") };
        let mut operands = node.children.iter().filter(|v| matches!(v, Value::Tree(_)));
        let token = node
            .children
            .iter()
            .find_map(|v| match v {
                Value::Token(token) => Some(token),
                _ => None,
            })
            .unwrap();
        OperatorSyntax::Binary { left: operands.next().unwrap(), token, right: operands.next().unwrap() }
    }

    fn concrete(value: Constant, proof: Option<u32>) -> OperatorOperand {
        OperatorOperand {
            description: Ok(Description::closed(ValidType::constant(value.type_identity()))),
            value: Ok(value),
            dependent: Dependence::new(),
            value_proof: proof,
        }
    }

    fn failed(code: ErrorCode, message: &str, dependent: Dependence) -> OperatorOperand {
        let mut error = EvalError::new(code, message).with_dependent(dependent.clone());
        error.cause = Some(if error.is_dependent() { 9 } else { 17 });
        OperatorOperand { value: Err(error.clone()), description: Err(error), dependent, value_proof: None }
    }

    fn run(evaluators: &Evaluators<'_>, at: &Value, operands: &[OperatorOperand]) -> OperatorResult {
        combine_operator(
            evaluators,
            at,
            pair(at),
            operands,
            None,
            |d| d.contains(7),
            |a, b| match (a, b) {
                (None, other) | (other, None) => other,
                (Some(a), Some(b)) => Some(a | b),
            },
        )
        .unwrap_or_else(|e| panic!("invalid view: {e:?}"))
    }

    #[test]
    fn session_reuses_dispatch_until_the_borrowed_parser_changes() {
        use crate::db::Db;
        use garns_decl::declarations::Core;
        use std::rc::Rc;

        let parser = Parser::embedded().unwrap();
        let mut other = Parser::embedded().unwrap();
        let symbols = &mut other.table.symbols;
        let yes = symbols.iter().position(|s| s == "true").unwrap();
        let no = symbols.iter().position(|s| s == "false").unwrap();
        symbols.swap(yes, no);

        let (root, _) = parser.parse("module Test { public alias X = true }")
            .unwrap_or_else(|_| panic!("synthetic source parses"));
        let at = find(&parser, &root, "true");
        let db = Db::new(Core::new(&parser, &[]).unwrap(), 64).unwrap();
        let first = db.evaluators();
        let mut db = db.suspend().resume();
        let resumed = db.evaluators();
        assert!(Rc::ptr_eq(&first, &resumed));
        assert!(std::ptr::eq(first.value(), resumed.value()));
        assert!(std::ptr::eq(first.validity(), resumed.validity()));

        db.core = Core::new(&other, &[]).unwrap();
        let second = db.evaluators();
        assert!(!Rc::ptr_eq(&first, &second));
        for (handles, expected) in [(&first, true), (&second, false), (&first, true)] {
            let value = handles.value().evaluate(at, &mut crate::scalar::Literal, None);
            assert_eq!(value.unwrap(), Constant::Boolean(expected));
        }
    }

    #[test]
    fn shared_dispatch_keeps_local_operand_values_and_proofs_per_call() {
        let parser = Parser::embedded().unwrap();
        let (root, _) = parser.parse("module Test { public alias X = A + B }")
            .unwrap_or_else(|_| panic!("synthetic source parses"));
        let at = find(&parser, &root, "sum");
        let evaluators = Evaluators::new(&parser);
        for n in [1, 2, 4] {
            let slots = [
                concrete(Constant::Integer(n.into()), Some(n)),
                concrete(Constant::Integer(1.into()), None),
            ];
            let result = run(&evaluators, at, &slots);
            assert_eq!(result.value.unwrap(), Constant::Integer((n + 1).into()));
            assert_eq!(result.value_proof, Some(n));
            assert_eq!((result.work.lookups, result.work.computations), (2, 3));
            assert_eq!((result.work.descriptions, result.work.validity_nodes), (2, 3));
        }
    }

    #[test]
    fn prefix_error_and_reversed_hard_operand_do_not_visit_later_syntax() {
        let parser = Parser::embedded().unwrap();
        let (root, _) = parser
            .parse("module Test { public alias X = 1 + \"x\" + Loop }")
            .unwrap_or_else(|_| panic!("synthetic source parses"));
        let at = find(&parser, &root, "sum");
        let result = run(
            &Evaluators::new(&parser),
            at,
            &[concrete(Constant::Integer(1.into()), None), concrete(Constant::text("x").unwrap(), None)],
        );
        let error = result.value.unwrap_err();
        assert!(matches!(error, EvalError { code: ErrorCode::OperandType, .. }));
        assert_eq!(error.origin, span(at).map(Into::into));
        assert_eq!((result.work.lookups, result.work.computations), (2, 3));
        assert!(result.description.is_none());

        let (root, _) = parser
            .parse("module Test { public alias X = Loop + 1 + \"x\" }")
            .unwrap_or_else(|_| panic!("synthetic source parses"));
        let result = run(
            &Evaluators::new(&parser),
            find(&parser, &root, "sum"),
            &[
                failed(ErrorCode::Unsupported, "formed hard child", Dependence::new()),
                concrete(Constant::Integer(1.into()), None),
            ],
        );
        assert!(matches!(result.value, Err(EvalError { code: ErrorCode::Unsupported, cause: Some(17), .. })));
        assert_eq!((result.work.lookups, result.work.computations), (1, 2));
    }

    #[test]
    fn pending_does_not_hide_an_independent_hard_operand_or_type_error() {
        let parser = Parser::embedded().unwrap();
        let (root, _) = parser
            .parse("module Test { public alias X = A + B }")
            .unwrap_or_else(|_| panic!("synthetic source parses"));
        let at = find(&parser, &root, "sum");
        let result = run(
            &Evaluators::new(&parser),
            at,
            &[
                failed(ErrorCode::Dependent, "pending", [7].into_iter().collect()),
                failed(ErrorCode::OperandType, "independent hard", Dependence::new()),
            ],
        );
        assert!(matches!(result.value, Err(EvalError { code: ErrorCode::OperandType, cause: Some(17), .. })));
        assert_eq!((result.work.lookups, result.work.computations), (2, 3));

        let mut pending = failed(ErrorCode::Dependent, "pending", [7].into_iter().collect());
        pending.description = Ok(Description {
            ty: ValidType::INTEGER,
            dependent: [7].into_iter().collect(),
            pending: true,
            type_proof: Some(1),
            validity_proof: Some(1),
        });
        let result = run(&Evaluators::new(&parser), at, &[pending, concrete(Constant::Boolean(true), None)]);
        assert!(matches!(result.value, Err(EvalError { code: ErrorCode::Dependent, .. })));
        let error = result.description.unwrap().unwrap_err();
        assert!(matches!(error, EvalError { code: ErrorCode::OperandType, .. }));
        assert!(error.dependent.unwrap().is_empty());
        assert_eq!(error.proof, None, "closed bad sibling must not borrow pending type proof");
        assert_eq!((result.work.descriptions, result.work.validity_nodes), (2, 3));
    }

    #[test]
    fn concrete_operation_and_validity_each_read_immediate_operands_once() {
        let parser = Parser::embedded().unwrap();
        let (root, _) = parser
            .parse("module Test { public alias X = 12 + 3 }")
            .unwrap_or_else(|_| panic!("synthetic source parses"));
        let result = run(
            &Evaluators::new(&parser),
            find(&parser, &root, "sum"),
            &[
                concrete(Constant::Integer(12.into()), Some(1)),
                concrete(Constant::Integer(3.into()), Some(2)),
            ],
        );
        assert_eq!(result.value.unwrap(), Constant::Integer(15.into()));
        assert_eq!(result.description.unwrap().unwrap().ty, ValidType::INTEGER);
        assert_eq!(result.value_proof, Some(3));
        assert_eq!((result.work.lookups, result.work.computations), (2, 3));
        assert_eq!((result.work.descriptions, result.work.validity_nodes), (2, 3));
        assert_eq!((result.work.view_nodes, result.work.view_tokens), (3, 3));
    }

    #[test]
    fn unary_view_preserves_authored_operator_and_expected_type() {
        let parser = Parser::embedded().unwrap();
        let (root, _) = parser
            .parse("module Test { public alias X = -12 }")
            .unwrap_or_else(|_| panic!("synthetic source parses"));
        let at = find(&parser, &root, "negate");
        let Value::Tree(node) = at else { panic!("operator tree required") };
        let operand = node.children.iter().find(|v| matches!(v, Value::Tree(_))).unwrap();
        let result = combine_operator(
            &Evaluators::new(&parser),
            at,
            OperatorSyntax::Unary { operand },
            &[concrete(Constant::Integer(12.into()), None)],
            Some(ConstantType::INTEGER),
            |_| false,
            |a, b| a.or(b),
        )
        .unwrap_or_else(|e| panic!("invalid view: {e:?}"));
        assert_eq!(result.value.unwrap(), Constant::Integer((-12).into()));
        assert_eq!((result.work.lookups, result.work.computations), (1, 2));
    }
}
