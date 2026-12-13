//! Read-only traversal of the shared parser's concrete syntax tree.
//!
//! Token helpers say which tokens they visit: `child_tokens` yields the direct token
//! children of a node, `descendant_tokens` every token below it in source order (the
//! Python reference's `tokens`).

use std::collections::HashMap;

use garns_syntax::{Parser, Token, Value};

/// Symbol lookups by grammar name, resolved once per parser.
pub struct Syntax<'p> {
    pub parser: &'p Parser,
    by_name: HashMap<&'p str, usize>,
}

impl<'p> Syntax<'p> {
    pub fn new(parser: &'p Parser) -> Self {
        let by_name = parser
            .table
            .symbols
            .iter()
            .enumerate()
            .map(|(index, name)| (name.as_str(), index))
            .collect();
        Self { parser, by_name }
    }

    /// The symbol id of a grammar name, or `usize::MAX` if the grammar lacks it.
    pub fn id(&self, name: &str) -> usize {
        self.by_name.get(name).copied().unwrap_or(usize::MAX)
    }

    pub fn kind(&self, value: &Value) -> usize {
        match value {
            Value::Tree(node) => node.kind,
            Value::Token(token) => token.kind,
        }
    }

    pub fn name_of(&self, value: &Value) -> &'p str {
        Grammar::new(self.parser).rule(value)
    }

    pub fn is(&self, value: &Value, kind: usize) -> bool {
        self.kind(value) == kind
    }
}

/// Grammar-name queries over syntax values. A copyable handle on the parser, so it can
/// be used while the caller mutates its own state.
#[derive(Clone, Copy)]
pub struct Grammar<'p> {
    parser: &'p Parser,
}

impl<'p> Grammar<'p> {
    pub fn new(parser: &'p Parser) -> Self {
        Self { parser }
    }

    pub fn parser(self) -> &'p Parser {
        self.parser
    }

    /// The grammar name of a node's rule or a token's terminal.
    pub fn rule(self, value: &Value) -> &'p str {
        match value {
            Value::Tree(node) => self.parser.symbol(node.kind),
            Value::Token(token) => self.parser.symbol(token.kind),
        }
    }

    pub fn is(self, value: &Value, name: &str) -> bool {
        self.rule(value) == name
    }

    /// Child nodes of `value` whose rule is `name`.
    pub fn named<'v>(self, value: &'v Value, name: &'v str) -> impl Iterator<Item = &'v Value> + use<'v, 'p> {
        nodes(value).filter(move |child| self.is(child, name))
    }

    /// The first child node of `value` whose rule is `name`.
    pub fn first<'v>(self, value: &'v Value, name: &str) -> Option<&'v Value> {
        nodes(value).find(|child| self.is(child, name))
    }

    /// Whether `value` has a direct token child of terminal `name`.
    pub fn token_named<'v>(self, value: &'v Value, name: &str) -> Option<&'v Token> {
        child_tokens(value).find(|token| self.parser.symbol(token.kind) == name)
    }
}

/// All children of a tree value, nodes and tokens.
pub fn children(value: &Value) -> &[Value] {
    match value {
        Value::Tree(node) => &node.children,
        Value::Token(_) => &[],
    }
}

/// Child nodes (not tokens) of a tree value.
pub fn nodes(value: &Value) -> impl Iterator<Item = &Value> {
    children(value).iter().filter(|child| matches!(child, Value::Tree(_)))
}

/// Direct child tokens of a tree value.
pub fn child_tokens(value: &Value) -> impl Iterator<Item = &Token> {
    children(value).iter().filter_map(|child| match child {
        Value::Token(token) => Some(token),
        Value::Tree(_) => None,
    })
}

/// Whether `value` has a direct child token with this text.
pub fn has_token(value: &Value, text: &str) -> bool {
    child_tokens(value).any(|token| token.text == text)
}

/// The first child node after the first direct child token with this text.
pub fn after_token<'v>(value: &'v Value, text: &str) -> Option<&'v Value> {
    let children = children(value);
    let start = children.iter().position(|child| matches!(child, Value::Token(token) if token.text == text))?;
    children[start + 1..].iter().find(|child| matches!(child, Value::Tree(_)))
}

/// Every token below `value`, in source order. Lazy, so taking the first few is cheap.
pub fn descendant_tokens(value: &Value) -> DescendantTokens<'_> {
    DescendantTokens { stack: vec![std::slice::from_ref(value).iter()] }
}

pub struct DescendantTokens<'v> {
    stack: Vec<std::slice::Iter<'v, Value>>,
}

impl<'v> Iterator for DescendantTokens<'v> {
    type Item = &'v Token;

    fn next(&mut self) -> Option<&'v Token> {
        while let Some(top) = self.stack.last_mut() {
            match top.next() {
                Some(Value::Token(token)) => return Some(token),
                Some(Value::Tree(node)) => self.stack.push(node.children.iter()),
                None => {
                    self.stack.pop();
                }
            }
        }
        None
    }
}

/// The first token text anywhere below `value` (a `name` node holds one token).
pub fn first_text(value: &Value) -> Option<&str> {
    descendant_tokens(value).next().map(|token| token.text.as_str())
}

/// Line and column of the start of a value, for diagnostics.
pub fn position(value: &Value) -> (usize, usize) {
    match value {
        Value::Token(token) => (token.span.start.line, token.span.start.column),
        Value::Tree(node) => node
            .span
            .map(|span| (span.start.line, span.start.column))
            .unwrap_or((1, 1)),
    }
}
