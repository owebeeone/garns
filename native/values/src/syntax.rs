//! Read-only views of the shared CST (reference: `garns/cst.py`): the Boolean chain,
//! the sole-operand unwrapping (`scalar`) and the reference spine. Nothing here
//! evaluates or rebuilds syntax.

use garns_syntax::{Parser, Token, Value};

use crate::error::{ErrorCode, EvalError, Origin};

/// Grammar symbol ids the evaluator dispatches on, resolved once per parser. A name the
/// grammar lacks gets an id that matches nothing, as the reference's string comparisons
/// would.
pub(crate) struct Kinds {
    pub boolean_sequence: usize,
    pub argument_boolean: usize,
    pub boolean_operator: usize,
    pub argument: usize,
    pub type_ref: usize,
    pub type_expr: usize,
    pub argument_type_expr: usize,
    pub path: usize,
    pub postfix: usize,
    pub name: usize,
    pub identifier: usize,
    pub postfix_part: usize,
    pub bracket_arguments: usize,
    pub pack_index: usize,
    pub pack_expansion: usize,
    pub callable_path: usize,
    pub true_: usize,
    pub false_: usize,
    pub not_expr: usize,
    pub plain_and: usize,
    pub open_and: usize,
    pub plain_or: usize,
    pub open_or: usize,
    pub comparison: usize,
    pub string: usize,
    pub number: usize,
    pub grouped: usize,
    pub list_literal: usize,
    pub negate: usize,
    pub concatenation: usize,
    pub sum: usize,
    pub product: usize,
    /// Token kinds whose text names a path segment (`NAME TYPE_NAME VALUE_NAME KW_FROM`).
    pub name_tokens: [usize; 4],
}

impl Kinds {
    pub fn new(parser: &Parser) -> Self {
        let id = |name: &str| {
            parser.table.symbols.iter().position(|symbol| symbol == name).unwrap_or(usize::MAX)
        };
        Self {
            boolean_sequence: id("boolean_sequence"),
            argument_boolean: id("argument_boolean"),
            boolean_operator: id("boolean_operator"),
            argument: id("argument"),
            type_ref: id("type_ref"),
            type_expr: id("type_expr"),
            argument_type_expr: id("argument_type_expr"),
            path: id("path"),
            postfix: id("postfix"),
            name: id("name"),
            identifier: id("identifier"),
            postfix_part: id("postfix_part"),
            bracket_arguments: id("bracket_arguments"),
            pack_index: id("pack_index"),
            pack_expansion: id("pack_expansion"),
            callable_path: id("callable_path"),
            true_: id("true"),
            false_: id("false"),
            not_expr: id("not_expr"),
            plain_and: id("plain_and"),
            open_and: id("open_and"),
            plain_or: id("plain_or"),
            open_or: id("open_or"),
            comparison: id("comparison"),
            string: id("string"),
            number: id("number"),
            grouped: id("grouped"),
            list_literal: id("list_literal"),
            negate: id("negate"),
            concatenation: id("concatenation"),
            sum: id("sum"),
            product: id("product"),
            name_tokens: [id("NAME"), id("TYPE_NAME"), id("VALUE_NAME"), id("KW_FROM")],
        }
    }

    pub fn is_chain(&self, kind: usize) -> bool {
        kind == self.boolean_sequence || kind == self.argument_boolean
    }

    pub fn is_reference(&self, kind: usize) -> bool {
        [self.identifier, self.path, self.callable_path, self.type_ref].contains(&kind)
    }

    /// `plain_and open_and plain_or open_or`: Some(operator) for these kinds.
    pub fn flat_boolean(&self, kind: usize) -> Option<Op> {
        if kind == self.plain_and || kind == self.open_and {
            Some(Op::And)
        } else if kind == self.plain_or || kind == self.open_or {
            Some(Op::Or)
        } else {
            None
        }
    }
}

/// A Boolean chain operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    And,
    Or,
    Implies,
}

pub fn kind(value: &Value) -> usize {
    match value {
        Value::Tree(node) => node.kind,
        Value::Token(token) => token.kind,
    }
}

pub fn origin(value: &Value) -> Option<Origin> {
    match value {
        Value::Tree(node) => node.span.map(Origin::from),
        Value::Token(token) => Some(token.span.into()),
    }
}

pub fn children(value: &Value) -> &[Value] {
    match value {
        Value::Tree(node) => &node.children,
        Value::Token(_) => &[],
    }
}

/// Child nodes, not tokens (the reference's `children(node)`).
pub fn nodes(value: &Value) -> impl Iterator<Item = &Value> {
    children(value).iter().filter(|child| matches!(child, Value::Tree(_)))
}

/// Direct child tokens.
pub fn tokens(value: &Value) -> impl Iterator<Item = &Token> {
    children(value).iter().filter_map(|child| match child {
        Value::Token(token) => Some(token),
        Value::Tree(_) => None,
    })
}

/// The first token text below `value`, or "" (the reference's `name(node)`).
pub fn first_text(value: &Value) -> &str {
    let mut pending = vec![value];
    while let Some(current) = pending.pop() {
        match current {
            Value::Token(token) => return &token.text,
            Value::Tree(node) => pending.extend(node.children.iter().rev()),
        }
    }
    ""
}

fn malformed(message: &str, syntax: &Value) -> EvalError {
    EvalError::new(ErrorCode::Unsupported, message).with_origin(origin(syntax))
}

/// A flat Boolean chain: operands and the operators between them.
pub struct Chain<'a> {
    pub operands: Vec<&'a Value>,
    pub operators: Vec<Op>,
}

/// The native flat chain of a `boolean_sequence`, or None for any other node.
pub fn boolean_chain<'a>(kinds: &Kinds, node: &'a Value) -> Result<Option<Chain<'a>>, EvalError> {
    if !kinds.is_chain(kind(node)) {
        return Ok(None);
    }
    let parts: Vec<&Value> = nodes(node).collect();
    if parts.is_empty() || parts.len() % 2 != 1 {
        return Err(malformed("malformed Boolean syntax chain", node));
    }
    let mut chain = Chain { operands: Vec::with_capacity(parts.len() / 2 + 1), operators: Vec::new() };
    for (index, part) in parts.into_iter().enumerate() {
        if index % 2 == 0 {
            chain.operands.push(part);
            continue;
        }
        let operator = match first_text(part) {
            "and" => Op::And,
            "or" => Op::Or,
            "implies" => Op::Implies,
            _ => return Err(malformed("malformed Boolean syntax operator", part)),
        };
        if kind(part) != kinds.boolean_operator {
            return Err(malformed("malformed Boolean syntax operator", part));
        }
        chain.operators.push(operator);
    }
    Ok(Some(chain))
}

/// The sole operand below single-operand chains, arguments (their value) and
/// one-child type wrappers.
pub fn scalar<'a>(kinds: &Kinds, mut node: &'a Value) -> Result<&'a Value, EvalError> {
    loop {
        if !matches!(node, Value::Tree(_)) {
            return Ok(node);
        }
        if let Some(chain) = boolean_chain(kinds, node)? {
            if chain.operators.is_empty() {
                node = chain.operands[0];
                continue;
            }
        }
        let kind = kind(node);
        if kind == kinds.argument {
            if let Some(last) = nodes(node).last() {
                node = last;
                continue;
            }
        }
        if kind == kinds.type_ref || kind == kinds.type_expr || kind == kinds.argument_type_expr {
            let mut parts = nodes(node);
            if let (Some(only), None) = (parts.next(), parts.next()) {
                node = only;
                continue;
            }
        }
        return Ok(node);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
    Member,
    Bracket,
    Call,
    Index,
    Without,
    PackIndex,
}

/// One suffix of a reference spine.
pub struct Step<'a> {
    pub kind: StepKind,
    pub syntax: &'a Value,
    /// A member step's name.
    pub name: Option<&'a str>,
    /// Bracket or call arguments, as authored.
    pub arguments: Vec<&'a Value>,
    /// An index or pack-index expression.
    pub expression: Option<&'a Value>,
}

/// A reference: a head name (None when the receiver is not a name) and its suffixes.
pub struct Spine<'a> {
    pub root: &'a Value,
    pub name: Option<&'a str>,
    pub steps: Vec<Step<'a>>,
}

fn step<'a>(kinds: &Kinds, syntax: &'a Value) -> Result<Step<'a>, EvalError> {
    let parts: Vec<&Value> = nodes(syntax).collect();
    let first = tokens(syntax).next().map(|token| token.text.as_str());
    let mut step = Step { kind: StepKind::Member, syntax, name: None, arguments: Vec::new(), expression: None };
    if let Some(arguments) = parts.iter().find(|part| kind(part) == kinds.bracket_arguments) {
        step.kind = StepKind::Bracket;
        step.arguments = nodes(arguments).collect();
    } else if first == Some(".") && parts.len() == 1 && kind(parts[0]) == kinds.name {
        step.name = Some(first_text(parts[0]));
    } else if first == Some("(") {
        step.kind = StepKind::Call;
        step.arguments = parts;
    } else if first == Some("[") && parts.len() == 1 {
        step.kind = StepKind::Index;
        step.expression = Some(parts[0]);
    } else if first == Some("without") {
        step.kind = StepKind::Without;
    } else {
        return Err(malformed("unknown reference suffix", syntax));
    }
    Ok(step)
}

/// The reference spine of `node` (the reference's `reference_spine`).
pub fn reference_spine<'a>(kinds: &Kinds, node: &'a Value) -> Result<Option<Spine<'a>>, EvalError> {
    let node = scalar(kinds, node)?;
    let node_kind = kind(node);
    if node_kind == kinds.name || node_kind == kinds.identifier {
        return Ok(Some(Spine { root: node, name: Some(first_text(node)), steps: Vec::new() }));
    }
    if node_kind != kinds.path && node_kind != kinds.postfix {
        return Ok(None);
    }
    let mut parts = nodes(node);
    let root = parts.next().ok_or_else(|| malformed("missing reference receiver", node))?;
    let mut steps = Vec::new();
    for part in parts {
        if kind(part) == kinds.pack_index {
            let mut index = nodes(part);
            match (index.next(), index.next()) {
                (Some(expression), None) => steps.push(Step {
                    kind: StepKind::PackIndex,
                    syntax: part,
                    name: None,
                    arguments: Vec::new(),
                    expression: Some(expression),
                }),
                _ => return Err(malformed("malformed pack index", part)),
            }
            continue;
        }
        if kind(part) != kinds.postfix_part {
            return Err(malformed("unexpected reference syntax child", part));
        }
        steps.push(step(kinds, part)?);
    }
    let name = (kind(root) == kinds.name).then(|| first_text(root));
    Ok(Some(Spine { root, name, steps }))
}

/// A `path` spine with a name head and only postfix parts (the evaluator's
/// `_native_reference`): calls and applications stay distinct from member paths.
pub fn native_reference<'a>(kinds: &Kinds, node: &'a Value) -> Result<Option<Spine<'a>>, EvalError> {
    let target = scalar(kinds, node)?;
    let mut parts = nodes(target);
    let head = parts.next();
    if kind(target) == kinds.path
        && head.is_some_and(|head| kind(head) == kinds.name)
        && parts.all(|part| kind(part) == kinds.postfix_part)
    {
        return reference_spine(kinds, target);
    }
    Ok(None)
}

/// Path segment names below a reference (the evaluator's `names`). With `strict`, a
/// nested application is unsupported, as the reference raises while collecting.
pub fn segment_names<'a>(kinds: &Kinds, node: &'a Value, strict: bool) -> Result<Vec<&'a str>, EvalError> {
    let mut names = Vec::new();
    let mut pending = vec![node];
    while let Some(current) = pending.pop() {
        match current {
            Value::Token(token) => {
                if kinds.name_tokens.contains(&token.kind) {
                    names.push(token.text.as_str());
                }
            }
            Value::Tree(tree) => {
                if strict && tree.kind == kinds.bracket_arguments {
                    return Err(EvalError::new(
                        ErrorCode::Unsupported,
                        "nested application needs binder resolution",
                    ));
                }
                pending.extend(tree.children.iter().rev());
            }
        }
    }
    Ok(names)
}
