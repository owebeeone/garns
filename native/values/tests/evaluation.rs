use garns_syntax::{Parser, Value};
use garns_values::{Constant, ConstantType, ErrorCode, EvalError, Evaluator, Host};

struct Names;
impl<'a> Host<'a> for Names {
    fn lookup(&mut self, _: &'a Value) -> Result<Constant, EvalError> {
        Err(EvalError::new(
            ErrorCode::Dependent,
            "unbound constant parameter",
        ))
    }
}

fn expression(parser: &Parser, source: &str) -> Value {
    let source = format!("module Test[value N = {source}] {{}}");
    let (root, _) = parser
        .parse(&source)
        .unwrap_or_else(|_| panic!("invalid test syntax: {source}"));
    root
}

fn rhs<'a>(parser: &Parser, root: &'a Value) -> &'a Value {
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if let Value::Tree(tree) = node {
            if parser.symbol(tree.kind) == "template_parameter" {
                let mut after = false;
                for part in &tree.children {
                    if matches!(part, Value::Token(t) if t.text == "=") {
                        after = true;
                    } else if after && matches!(part, Value::Tree(_)) {
                        return part;
                    }
                }
            }
            pending.extend(tree.children.iter().rev());
        }
    }
    panic!("expression not found")
}

fn eval(source: &str, expected: Option<ConstantType>) -> Result<Constant, EvalError> {
    let parser = Parser::embedded().unwrap();
    let root = expression(&parser, source);
    Evaluator::new(&parser).evaluate(rhs(&parser, &root), &mut Names, expected)
}

#[test]
fn literals_and_arithmetic_are_exact_and_boolean_is_not_integer() {
    assert_eq!(eval("12 + 3 * 4 - 5", None).unwrap(), Constant::integer(19));
    assert_eq!(
        eval("-123456789012345678901234567890 + 1", None).unwrap(),
        eval("-123456789012345678901234567889", None).unwrap()
    );
    assert_eq!(eval("1.5", None).unwrap_err().code, ErrorCode::Unsupported);
    assert_eq!(
        eval("true", Some(ConstantType::INTEGER)).unwrap_err().code,
        ErrorCode::OperandType
    );
    assert_eq!(
        eval("1 + true", None).unwrap_err().code,
        ErrorCode::OperandType
    );
    assert_eq!(
        eval("4 / 2", None).unwrap_err().code,
        ErrorCode::Unsupported
    );
}

#[test]
fn strings_normalize_and_reject_prohibited_code_points() {
    assert_eq!(
        eval("\"e\\u0301\" + \"!\"", None).unwrap(),
        Constant::text("é!").unwrap()
    );
    assert_eq!(
        eval("\"\\uD800\"", None).unwrap_err().code,
        ErrorCode::InvalidValue
    );
    assert_eq!(
        eval("\"\\uFEFF\"", None).unwrap_err().code,
        ErrorCode::InvalidValue
    );
}

#[test]
fn homogeneous_lists_empty_context_and_h6_indexing() {
    assert_eq!(
        eval("[10, 20, 30][1]", None).unwrap(),
        Constant::integer(20)
    );
    assert_eq!(
        eval("[[10], [20]][1][0]", None).unwrap(),
        Constant::integer(20)
    );
    assert_eq!(
        eval("[]", Some(ConstantType::INTEGER.list())).unwrap(),
        Constant::list(ConstantType::INTEGER, vec![]).unwrap()
    );
    assert_eq!(eval("[]", None).unwrap_err().code, ErrorCode::InvalidValue);
    assert_eq!(
        eval("[1, true]", None).unwrap_err().code,
        ErrorCode::OperandType
    );
    assert_eq!(eval("[1][]", None).unwrap_err().code, ErrorCode::IndexEmpty);
    assert_eq!(eval("[1][0, 1]", None).unwrap_err().code, ErrorCode::Arity);
    assert_eq!(
        eval("[1][false]", None).unwrap_err().code,
        ErrorCode::IndexType
    );
    assert_eq!(
        eval("[1][-1]", None).unwrap_err().code,
        ErrorCode::InvalidValue
    );
    assert_eq!(
        eval("[1][99999999999999999999999999999999]", None)
            .unwrap_err()
            .code,
        ErrorCode::InvalidValue
    );
}

#[test]
fn flat_boolean_precedence_and_short_circuit_match_the_reference() {
    assert_eq!(
        eval("true or false and Missing", None).unwrap(),
        Constant::Boolean(true)
    );
    assert_eq!(
        eval("false and Missing", None).unwrap(),
        Constant::Boolean(false)
    );
    assert_eq!(
        eval("false implies Missing", None).unwrap(),
        Constant::Boolean(true)
    );
    assert_eq!(
        eval("true implies false implies false", None).unwrap(),
        Constant::Boolean(true)
    );
    assert_eq!(eval("1 < 2 <= 2", None).unwrap(), Constant::Boolean(true));
    assert_eq!(eval("1 > 2 < 3", None).unwrap(), Constant::Boolean(false));
}

#[test]
fn dependent_failure_does_not_hide_independent_invalid_siblings() {
    assert_eq!(
        eval("[Missing, 1, true]", None).unwrap_err().code,
        ErrorCode::OperandType
    );
    assert_eq!(
        eval("[Missing, 1 / 2]", None).unwrap_err().code,
        ErrorCode::Unsupported
    );
    assert_eq!(
        eval("Missing and 4", None).unwrap_err().code,
        ErrorCode::OperandType
    );
    assert_eq!(
        eval("Missing and false and (1 / 2 > 0)", None)
            .unwrap_err()
            .code,
        ErrorCode::Dependent
    );
}

#[test]
fn validation_reuses_closed_subtrees_in_linear_work() {
    fn work(n: usize) -> u64 {
        let parser = Parser::embedded().unwrap();
        let source = format!("[Missing, {}1{}]", "(".repeat(n), ")".repeat(n));
        let root = expression(&parser, &source);
        let (result, counts) =
            Evaluator::new(&parser).evaluate_measured(rhs(&parser, &root), &mut Names, None);
        assert_eq!(result.unwrap_err().code, ErrorCode::Dependent);
        counts.computations
    }
    let a = work(8);
    let b = work(32);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}

#[test]
fn text_concatenation_checks_all_operands_and_normalizes_the_join() {
    assert_eq!(
        eval(r#""e" ++ "\u0301" ++ "!" "#, Some(ConstantType::TEXT)).unwrap(),
        Constant::text("é!").unwrap()
    );
    assert_eq!(
        eval(r#""abc" ++ "\uFEFF""#, None).unwrap_err().code,
        ErrorCode::InvalidValue
    );
    for source in [r#""a" ++ 1"#, r#"false ++ "b""#, "1 ++ 2", "[1] ++ [2]"] {
        assert_eq!(eval(source, None).unwrap_err().code, ErrorCode::OperandType);
    }
}
