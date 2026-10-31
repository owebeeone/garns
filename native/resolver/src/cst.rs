//! Read-only views over the shared parser's concrete syntax tree.

use std::collections::HashMap;

use garns_syntax::{Parser, Value};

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

    pub fn name_of(&self, value: &Value) -> &str {
        self.parser.symbol(self.kind(value))
    }

    pub fn is(&self, value: &Value, kind: usize) -> bool {
        self.kind(value) == kind
    }
}

/// Child nodes (not tokens) of a tree value.
pub fn nodes(value: &Value) -> impl Iterator<Item = &Value> {
    let children: &[Value] = match value {
        Value::Tree(node) => &node.children,
        Value::Token(_) => &[],
    };
    children.iter().filter(|child| matches!(child, Value::Tree(_)))
}

/// Direct child tokens of a tree value.
pub fn tokens(value: &Value) -> impl Iterator<Item = &garns_syntax::Token> {
    let children: &[Value] = match value {
        Value::Tree(node) => &node.children,
        Value::Token(_) => &[],
    };
    children.iter().filter_map(|child| match child {
        Value::Token(token) => Some(token),
        Value::Tree(_) => None,
    })
}

/// The first token text anywhere below `value` (a `name` node holds one token).
pub fn first_text(value: &Value) -> Option<&str> {
    match value {
        Value::Token(token) => Some(token.text.as_str()),
        Value::Tree(node) => node.children.iter().find_map(first_text),
    }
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
