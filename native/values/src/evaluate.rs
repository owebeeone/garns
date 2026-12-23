//! Constant operations have one owner here. The resolver supplies reference and
//! extension values; it does not duplicate arithmetic or literal interpretation.

use crate::syntax::{self as cst, Kinds, Op, StepKind};
use crate::validity::{ValidType, addition_types};
use crate::{Constant, ConstantType, Dependence, ErrorCode, EvalError};
use garns_syntax::{Parser, Value};
use num_bigint::BigInt;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, DefaultHasher};
use std::sync::Arc;

pub trait Host<'a> {
    fn lookup(&mut self, syntax: &'a Value) -> Result<Constant, EvalError>;

    fn extension(&mut self, _syntax: &'a Value) -> Result<Option<Constant>, EvalError> {
        Ok(None)
    }

    fn dependence(&self, _syntax: &'a Value) -> Dependence {
        Dependence::new()
    }

    fn can_defer(&self, _tokens: &Dependence) -> bool {
        false
    }

    /// Operands sufficient for this successfully computed Boolean result. This
    /// follows the same short-circuit schedule, without re-evaluating operands.
    fn formed_boolean(&mut self, _syntax: &'a Value, _operands: &[&'a Value]) {}
}

#[derive(Clone)]
pub struct Evaluator<'a> {
    parser: &'a Parser,
    kinds: Arc<Kinds>,
    cache: Option<RefCell<Cache>>,
    counts: Cell<Counts>,
}

type Cache = HashMap<
    (usize, Option<ConstantType>),
    Result<Constant, EvalError>,
    BuildHasherDefault<DefaultHasher>,
>;

#[derive(Default, Clone, Copy, Debug)]
pub struct Counts {
    pub frames: u64,
    pub computations: u64,
}

impl<'a> Evaluator<'a> {
    /// Conditions name an explicit validity or value mode at every Boolean leaf.
    /// This validation precedes short-circuit evaluation, as in the reference.
    pub fn validate_condition_modes(&self, node: &'a Value) -> Result<(), EvalError> {
        if let Some(chain) = cst::boolean_chain(&self.kinds, node)? {
            for operand in chain.operands {
                self.validate_condition_modes(operand)?;
            }
            return Ok(());
        }
        match self.parser.symbol(cst::kind(node)) {
            "supports_expr" | "evaluate_expr" => Ok(()),
            "plain_and" | "open_and" | "plain_or" | "open_or" | "not_expr" | "grouped" => {
                for child in cst::nodes(node) {
                    self.validate_condition_modes(child)?;
                }
                Ok(())
            }
            _ => Err(EvalError::new(
                ErrorCode::InvalidValue,
                "condition checks require explicit supports(...) or evaluate(...)",
            )
            .with_origin(cst::origin(node))),
        }
    }

    pub fn new(parser: &'a Parser) -> Self {
        Self {
            parser,
            kinds: Arc::new(Kinds::new(parser)),
            cache: None,
            counts: Cell::new(Counts::default()),
        }
    }

    pub fn evaluate(
        &self,
        node: &'a Value,
        host: &mut impl Host<'a>,
        expected: Option<ConstantType>,
    ) -> Result<Constant, EvalError> {
        self.evaluate_measured(node, host, expected).0
    }

    pub fn evaluate_measured(
        &self,
        node: &'a Value,
        host: &mut impl Host<'a>,
        expected: Option<ConstantType>,
    ) -> (Result<Constant, EvalError>, Counts) {
        let run = Self {
            parser: self.parser,
            kinds: self.kinds.clone(),
            cache: Some(RefCell::new(Cache::default())),
            counts: Cell::new(Counts::default()),
        };
        let result = run.evaluate_run(node, host, expected);
        (result, run.counts.get())
    }

    fn evaluate_run(
        &self,
        node: &'a Value,
        host: &mut impl Host<'a>,
        expected: Option<ConstantType>,
    ) -> Result<Constant, EvalError> {
        let result = self.visit(node, host, expected);
        if let Err(error) = &result {
            let tokens = error.dependent.as_ref().cloned().unwrap_or_default();
            if error.code == ErrorCode::Dependent
                || (error.code != ErrorCode::Unsupported && host.can_defer(&tokens))
            {
                // Check closed siblings before allowing a dependent failure to escape.
                // This is a separate single postorder pass, not a recursive recovery
                // at every ancestor (which would revisit a deep tree quadratically).
                self.validate(node, host)?;
            }
        }
        result
    }

    fn visit(
        &self,
        node: &'a Value,
        host: &mut impl Host<'a>,
        expected: Option<ConstantType>,
    ) -> Result<Constant, EvalError> {
        let key = (node as *const Value as usize, expected);
        let mut counts = self.counts.get();
        counts.frames += 1;
        self.counts.set(counts);
        if let Some(cache) = &self.cache {
            if let Some(result) = cache.borrow().get(&key) {
                return result.clone();
            }
        }
        counts.computations += 1;
        self.counts.set(counts);
        let result = self.compute(node, host, expected).and_then(|value| {
            if expected.is_some_and(|expected| expected != value.type_identity()) {
                Err(EvalError::new(
                    ErrorCode::OperandType,
                    "constant has wrong result type",
                ))
            } else {
                Ok(value)
            }
        });
        let result = result.map_err(|mut error| {
            if error.origin.is_none() {
                error.origin = cst::origin(node);
            }
            if error.dependent.is_none() {
                error.dependent = Some(host.dependence(node));
            }
            error
        });
        if let Some(cache) = &self.cache {
            cache.borrow_mut().insert(key, result.clone());
        }
        result
    }

    fn unsupported(&self, node: &Value) -> EvalError {
        EvalError::new(
            ErrorCode::Unsupported,
            format!(
                "unsupported constant expression {}",
                self.parser.symbol(cst::kind(node))
            ),
        )
    }

    fn compute(
        &self,
        node: &'a Value,
        host: &mut impl Host<'a>,
        expected: Option<ConstantType>,
    ) -> Result<Constant, EvalError> {
        if let Some(value) = host.extension(node)? {
            return Ok(value);
        }
        let k = &self.kinds;
        let kind = cst::kind(node);
        if let Some(chain) = cst::boolean_chain(k, node)? {
            if chain.operators.is_empty() {
                return self.visit(chain.operands[0], host, expected);
            }
            return self.boolean(node, &chain.operands, &chain.operators, host, false);
        }
        if kind == k.argument
            || kind == k.type_ref
            || kind == k.type_expr
            || kind == k.argument_type_expr
        {
            let scalar = cst::scalar(k, node)?;
            if !std::ptr::eq(scalar, node) {
                return self.visit(scalar, host, expected);
            }
        }
        if let Some(view) = cst::reference_spine(k, node)? {
            if view.name.is_some() {
                // The host owns member/application dispatch. In particular a family
                // receiver must be applied by the binder, never treated as a list.
                return host.lookup(node);
            }
            let mut value = self.visit(view.root, host, None)?;
            for step in view.steps {
                if step.kind != StepKind::Bracket {
                    return Err(self.unsupported(step.syntax));
                }
                value = self.index(value, &step.arguments, step.syntax, host)?;
            }
            return Ok(value);
        }
        if kind == k.true_ || kind == k.false_ {
            return Ok(Constant::Boolean(kind == k.true_));
        }
        if kind == k.number {
            let literal = cst::first_text(node);
            if !literal.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(EvalError::new(
                    ErrorCode::Unsupported,
                    "only exact integer constants are supported",
                ));
            }
            return BigInt::parse_bytes(literal.as_bytes(), 10)
                .map(Constant::Integer)
                .ok_or_else(|| {
                    EvalError::new(ErrorCode::InvalidValue, "invalid integer constant")
                });
        }
        if kind == k.string {
            let text: String = serde_json::from_str(cst::first_text(node)).map_err(|_| {
                EvalError::new(ErrorCode::InvalidValue, "prohibited Unicode character")
            })?;
            return Constant::text(&text);
        }
        let parts: Vec<_> = cst::nodes(node).collect();
        if kind == k.grouped && parts.len() == 1 {
            return self.visit(parts[0], host, expected);
        }
        if kind == k.not_expr && parts.len() == 1 {
            return Ok(Constant::Boolean(!self.truth(parts[0], host)?));
        }
        if kind == k.negate && parts.len() == 1 {
            let value = self.visit(parts[0], host, None)?;
            return match value {
                Constant::Integer(value) => Ok(Constant::Integer(-value)),
                _ => Err(EvalError::new(
                    ErrorCode::OperandType,
                    "unary minus requires integer",
                )),
            };
        }
        if let Some(operator) = k.flat_boolean(kind) {
            return self.boolean(
                node,
                &parts,
                &vec![operator; parts.len().saturating_sub(1)],
                host,
                false,
            );
        }
        if kind == k.list_literal {
            let mut element_type = expected.and_then(ConstantType::element);
            let mut values = Vec::with_capacity(parts.len());
            for part in parts {
                let value = self.visit(part, host, element_type)?;
                element_type = element_type.or(Some(value.type_identity()));
                values.push(value);
            }
            let element_type = element_type.ok_or_else(|| {
                EvalError::new(
                    ErrorCode::InvalidValue,
                    "empty list requires expected element type",
                )
            })?;
            return Constant::list(element_type, values);
        }
        if kind == k.sum || kind == k.product || kind == k.concatenation || kind == k.comparison {
            let operators: Vec<_> = cst::tokens(node).map(|token| token.text.as_str()).collect();
            if parts.is_empty() || operators.len() + 1 != parts.len() {
                return Err(self.unsupported(node));
            }
            let mut left = self.visit(parts[0], host, None)?;
            let mut comparison = true;
            for (operator, right) in operators.into_iter().zip(&parts[1..]) {
                let right = self.visit(right, host, None)?;
                if kind == k.comparison {
                    comparison &= compare(&left, &right, operator)?;
                    left = right;
                } else {
                    left = binary(left, right, operator)?;
                }
            }
            return if kind == k.comparison {
                Ok(Constant::Boolean(comparison))
            } else {
                Ok(left)
            };
        }
        if k.is_reference(kind) {
            return host.lookup(node);
        }
        Err(self.unsupported(node))
    }

    fn index(
        &self,
        receiver: Constant,
        arguments: &[&'a Value],
        at: &'a Value,
        host: &mut impl Host<'a>,
    ) -> Result<Constant, EvalError> {
        if arguments
            .iter()
            .any(|node| cst::kind(node) == self.kinds.pack_expansion)
        {
            return Err(EvalError::new(
                ErrorCode::PackExpansionContext,
                "pack expansion requires a template receiver",
            )
            .with_origin(cst::origin(at)));
        }
        if arguments.is_empty() {
            return Err(
                EvalError::new(ErrorCode::IndexEmpty, "indexing requires an index")
                    .with_origin(cst::origin(at)),
            );
        }
        if arguments.len() != 1 {
            return Err(
                EvalError::new(ErrorCode::Arity, "indexing expects exactly one index")
                    .with_origin(cst::origin(at)),
            );
        }
        let index = self.visit(arguments[0], host, None)?;
        let Constant::Integer(index) = index else {
            return Err(EvalError::new(
                ErrorCode::IndexType,
                "index must be an Integer",
            ));
        };
        let Constant::List(list) = receiver else {
            return Err(EvalError::new(
                ErrorCode::OperandType,
                "indexing requires a list",
            ));
        };
        let index = usize::try_from(index)
            .ok()
            .and_then(|index| list.items().get(index));
        index.cloned().ok_or_else(|| {
            EvalError::new(ErrorCode::InvalidValue, "constant list index out of range")
        })
    }

    fn truth(&self, node: &'a Value, host: &mut impl Host<'a>) -> Result<bool, EvalError> {
        match self.visit(node, host, Some(ConstantType::BOOLEAN))? {
            Constant::Boolean(value) => Ok(value),
            _ => unreachable!(),
        }
    }

    fn boolean(
        &self,
        node: &'a Value,
        operands: &[&'a Value],
        operators: &[Op],
        host: &mut impl Host<'a>,
        validating: bool,
    ) -> Result<Constant, EvalError> {
        if operands.is_empty() || operators.len() + 1 != operands.len() {
            return Err(EvalError::new(
                ErrorCode::Unsupported,
                "malformed Boolean expression",
            ));
        }
        let mut deferred = None;
        let mut operand = |i: usize| -> Result<Option<bool>, EvalError> {
            let result = if validating {
                self.validate(operands[i], host)
                    .and_then(|value| match value {
                        Some(Constant::Boolean(value)) => Ok(Some(value)),
                        Some(_) => Err(EvalError::new(
                            ErrorCode::OperandType,
                            "logical operand requires Boolean",
                        )
                        .with_origin(cst::origin(operands[i]))),
                        None => Ok(None),
                    })
            } else {
                self.truth(operands[i], host).map(Some)
            };
            match result {
                Err(error) if validating && deferrable(host, &error) => {
                    if deferred.is_none() {
                        deferred = Some(error);
                    }
                    Ok(None)
                }
                other => other,
            }
        };
        // Schedule the flat ranges directly: AND > OR > right-associative IMPLIES.
        let mut start = 0;
        let mut unknown_antecedent = false;
        let mut answer = None;
        let mut antecedent_inputs = Vec::new();
        let mut decisive = Vec::new();
        for stop in 0..operands.len() {
            if stop + 1 != operands.len() && operators[stop] != Op::Implies {
                continue;
            }
            let mut disjunction = false;
            let mut unknown_or = false;
            let mut and_start = start;
            let mut or_inputs = Vec::new();
            for end in start..=stop {
                if end != stop && operators[end] != Op::Or {
                    continue;
                }
                let mut conjunction = true;
                let mut unknown_and = false;
                let mut and_inputs = Vec::new();
                for i in and_start..=end {
                    match operand(i)? {
                        Some(false) => {
                            conjunction = false;
                            and_inputs.clear();
                            and_inputs.push(i);
                            break;
                        }
                        Some(true) => {
                            and_inputs.push(i);
                        }
                        None => {
                            unknown_and = true;
                            and_inputs.push(i);
                        }
                    }
                }
                if conjunction && !unknown_and {
                    disjunction = true;
                    or_inputs = and_inputs;
                    break;
                }
                or_inputs.extend(and_inputs);
                unknown_or |= conjunction && unknown_and;
                and_start = end + 1;
            }
            let value = if disjunction {
                Some(true)
            } else if unknown_or {
                None
            } else {
                Some(false)
            };
            if stop + 1 != operands.len() {
                if value == Some(false) {
                    answer = Some(true);
                    decisive = or_inputs;
                    break;
                }
                antecedent_inputs.extend(or_inputs);
                unknown_antecedent |= value.is_none();
                start = stop + 1;
            } else {
                answer = if unknown_antecedent && value != Some(true) {
                    None
                } else {
                    value
                };
                if answer == Some(true) {
                    decisive = or_inputs;
                } else {
                    antecedent_inputs.extend(or_inputs);
                    decisive = std::mem::take(&mut antecedent_inputs);
                }
            }
        }
        if let Some(error) = deferred {
            return Err(error);
        }
        if !validating && answer.is_some() {
            let operands: Vec<_> = decisive.into_iter().map(|index| operands[index]).collect();
            host.formed_boolean(node, &operands);
        }
        answer
            .map(Constant::Boolean)
            .ok_or_else(|| EvalError::new(ErrorCode::Dependent, "unbound Boolean operand"))
    }

    /// Validate independent subtrees without inventing a value for a failed child.
    fn validate(
        &self,
        node: &'a Value,
        host: &mut impl Host<'a>,
    ) -> Result<Option<Constant>, EvalError> {
        let k = &self.kinds;
        if let Some(chain) = cst::boolean_chain(k, node)? {
            if chain.operators.is_empty() {
                return self.validate(chain.operands[0], host);
            }
            return self
                .boolean(node, &chain.operands, &chain.operators, host, true)
                .map(Some);
        }
        let kind = cst::kind(node);
        if let Some(operator) = k.flat_boolean(kind) {
            let parts: Vec<_> = cst::nodes(node).collect();
            return self
                .boolean(
                    node,
                    &parts,
                    &vec![operator; parts.len().saturating_sub(1)],
                    host,
                    true,
                )
                .map(Some);
        }
        if kind == k.sum || kind == k.product || kind == k.concatenation || kind == k.comparison {
            for token in cst::tokens(node) {
                let supported = if kind == k.comparison {
                    matches!(token.text.as_str(), "==" | "!=" | "<" | "<=" | ">" | ">=")
                } else if kind == k.concatenation {
                    token.text == "++"
                } else {
                    matches!(token.text.as_str(), "+" | "-" | "*")
                };
                if !supported {
                    return Err(EvalError::new(
                        ErrorCode::Unsupported,
                        format!("unsupported constant operator {}", token.text),
                    )
                    .with_origin(cst::origin(node)));
                }
            }
        }
        let reference = cst::reference_spine(k, node)?.is_some() || k.is_reference(kind);
        let mut pending = None;
        let mut known_type = None;
        if !reference {
            for child in cst::nodes(node) {
                match self.validate(child, host) {
                    Ok(Some(value)) if kind == k.list_literal => {
                        let ty = value.type_identity();
                        if known_type.is_some_and(|known| known != ty) {
                            return Err(EvalError::new(
                                ErrorCode::OperandType,
                                "list element has wrong type",
                            )
                            .with_origin(cst::origin(child)));
                        }
                        known_type = Some(ty);
                    }
                    Ok(_) => {}
                    Err(error) if deferrable(host, &error) => {
                        if pending.is_none() {
                            pending = Some(error);
                        }
                    }
                    Err(error) => {
                        return Err(error);
                    }
                }
            }
        }
        if let Some(error) = pending {
            return Err(error);
        }
        match self.visit(node, host, None) {
            Ok(value) => Ok(Some(value)),
            Err(error)
                if error.code == ErrorCode::InvalidValue
                    && error.message == "empty list requires expected element type" =>
            {
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }
}

fn deferrable<'a>(host: &impl Host<'a>, error: &EvalError) -> bool {
    error.code == ErrorCode::Dependent
        || (error.code != ErrorCode::Unsupported
            && error
                .dependent
                .as_ref()
                .is_some_and(|tokens| host.can_defer(tokens)))
}

fn binary(left: Constant, right: Constant, operator: &str) -> Result<Constant, EvalError> {
    let accepted = addition_types(operator);
    match (left, right, operator) {
        (Constant::Integer(a), Constant::Integer(b), _)
            if accepted.contains(&ValidType::INTEGER) =>
        {
            Ok(Constant::Integer(a + b))
        }
        (Constant::Integer(a), Constant::Integer(b), "-") => Ok(Constant::Integer(a - b)),
        (Constant::Integer(a), Constant::Integer(b), "*") => Ok(Constant::Integer(a * b)),
        (Constant::Text(a), Constant::Text(b), _) if accepted.contains(&ValidType::TEXT) => {
            Constant::text(&format!("{}{}", a.as_str(), b.as_str()))
        }
        (_, _, "++") => Err(EvalError::new(
            ErrorCode::OperandType,
            "concatenation requires two text operands",
        )),
        (a, b, "+") => {
            let message = match a {
                Constant::Integer(_) | Constant::Text(_) => format!("expected {}", a.class_name()),
                _ => "addition requires strings or integers".to_owned(),
            };
            let _ = b;
            Err(EvalError::new(ErrorCode::OperandType, message))
        }
        (Constant::Integer(_), _, "-" | "*") => Err(EvalError::new(
            ErrorCode::OperandType,
            "expected IntegerValue",
        )),
        (_, _, other) => Err(EvalError::new(
            ErrorCode::Unsupported,
            format!("unsupported constant operator {other}"),
        )),
    }
}

fn compare(left: &Constant, right: &Constant, operator: &str) -> Result<bool, EvalError> {
    let order = match (left, right) {
        (Constant::Integer(a), Constant::Integer(b)) => a.cmp(b),
        (Constant::Text(a), Constant::Text(b)) => a.cmp(b),
        (Constant::Integer(_) | Constant::Text(_), _) => {
            return Err(EvalError::new(
                ErrorCode::OperandType,
                "comparison requires matching integers or strings",
            ));
        }
        _ => {
            return Err(EvalError::new(
                ErrorCode::OperandType,
                "comparison requires integers or strings",
            ));
        }
    };
    Ok(match operator {
        "==" => order.is_eq(),
        "!=" => !order.is_eq(),
        "<" => order.is_lt(),
        "<=" => !order.is_gt(),
        ">" => order.is_gt(),
        ">=" => !order.is_lt(),
        _ => {
            return Err(EvalError::new(
                ErrorCode::Unsupported,
                format!("unsupported constant comparison {operator}"),
            ));
        }
    })
}
