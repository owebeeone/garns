//! GARNS table-driven LALR parser runtime and concrete syntax tree.
//!
//! Shared by the Python bindings (`_garns_native`) and the Rust resolver. The table
//! (`native/parser/table.json`) is generated from `garns/grammar.lark` by
//! `tools/generate_native_parser.py`; the grammar fingerprint is checked at startup.
#![allow(dead_code)]
use fancy_regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
pub struct Terminal {
    pub name: usize,
    pub pattern: String,
    pub ignore: bool,
    pub first: Vec<usize>,
}
#[derive(Deserialize)]
pub struct Rule {
    pub origin: usize,
    pub kind: usize,
    pub expand1: bool,
    pub rhs: Vec<(usize, bool)>,
}
#[derive(Deserialize)]
pub struct Table {
    pub symbols: Vec<String>,
    pub terminals: Vec<Terminal>,
    pub lexers: Vec<Vec<usize>>,
    pub states: Vec<Vec<[usize; 3]>>,
    pub rules: Vec<Rule>,
    pub start: usize,
    pub end: usize,
    pub eof: usize,
    pub grammar_sha256: String,
    pub format_version: u32,
    pub generator_lark_version: String,
}
#[derive(Clone, Copy)]
pub struct Position {
    pub offset: usize,
    pub line: usize,
    pub column: usize,
}
#[derive(Clone, Copy)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}
#[derive(Clone)]
pub struct Token {
    pub kind: usize,
    pub text: String,
    pub span: Span,
}
pub const MAX_CST_DEPTH: usize = 128;

pub struct Node {
    pub depth: usize,
    pub kind: usize,
    pub children: Vec<Value>,
    pub span: Option<Span>,
    pub container: Option<Span>,
}
pub enum Value {
    Token(Token),
    Tree(Node),
}
#[derive(Default)]
pub struct Stats {
    pub tokens: usize,
    pub reductions: usize,
    pub tree_nodes_constructed: usize,
    /// Children `reduce` visits to find a node's depth: each child of the reduced rule,
    /// once (a work counter, Rust resolver plan R2). Linear in the input; rescanning a
    /// node's whole child vector at every reduction made it quadratic for flat lists.
    pub children_visited: usize,
    pub depth_limit: bool,
}
impl Value {
    fn container(&self) -> Option<Span> {
        match self {
            Self::Token(t) => Some(t.span),
            Self::Tree(n) => n.container,
        }
    }
}
pub enum Failure {
    Syntax { message: String, byte: usize },
    Internal(String),
    Limit,
}
impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self::Internal(message)
    }
}
pub struct Parser {
    pub table: Table,
    pub regexes: Vec<Regex>,
    pub buckets: Vec<Vec<Vec<usize>>>,
    pub state_lexer: Vec<usize>,
}
impl Parser {
    pub fn new(expected_sha256: &str) -> Result<Self, String> {
        let table: Table =
            serde_json::from_str(include_str!("../../parser/table.json")).map_err(|e| e.to_string())?;
        if table.format_version != 1 {
            return Err("unsupported native table format".to_owned());
        }
        if table.grammar_sha256 != expected_sha256 {
            return Err(
                "native parser grammar fingerprint mismatch; rebuild native parser".to_owned(),
            );
        }
        let regexes = table
            .terminals
            .iter()
            .map(|t| {
                Regex::new(&format!(r"\A(?:{})", t.pattern))
                    .map_err(|e| format!("{}: {}", table.symbols[t.name], e))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut groups: HashMap<Vec<usize>, usize> = HashMap::new();
        let mut buckets = Vec::new();
        let mut state_lexer = Vec::new();
        for context in &table.lexers {
            let group = if let Some(&index) = groups.get(context) {
                index
            } else {
                let index = buckets.len();
                let mut dispatch = vec![Vec::new(); 256];
                for &terminal in context {
                    for &first in &table.terminals[terminal].first {
                        dispatch[first].push(terminal);
                    }
                }
                groups.insert(context.clone(), index);
                buckets.push(dispatch);
                index
            };
            state_lexer.push(group);
        }
        Ok(Self {
            table,
            regexes,
            buckets,
            state_lexer,
        })
    }
    pub fn positions(source: &str) -> Vec<Position> {
        let mut result = vec![
            Position {
                offset: 0,
                line: 1,
                column: 1
            };
            source.len() + 1
        ];
        let mut current = Position {
            offset: 0,
            line: 1,
            column: 1,
        };
        for (byte, ch) in source.char_indices() {
            result[byte] = current;
            current.offset += 1;
            if ch == '\n' {
                current.line += 1;
                current.column = 1;
            } else {
                current.column += 1;
            }
            result[byte + ch.len_utf8()] = current;
        }
        result
    }
    fn scan(
        &self,
        source: &str,
        pos: &mut usize,
        state: usize,
    ) -> Result<(usize, usize, usize), Failure> {
        loop {
            if *pos == source.len() {
                return Ok((self.table.eof, *pos, *pos));
            }
            let mut matched = None;
            for &terminal in
                &self.buckets[self.state_lexer[state]][source.as_bytes()[*pos] as usize]
            {
                if let Some(m) = self.regexes[terminal]
                    .find(&source[*pos..])
                    .map_err(|e| e.to_string())?
                {
                    if m.start() == 0 {
                        matched = Some((terminal, m.end()));
                        break;
                    }
                }
            }
            let (terminal, length) = matched.ok_or_else(|| Failure::Syntax {
                message: "invalid syntax".to_owned(),
                byte: *pos,
            })?;
            if length == 0 {
                return Err(Failure::Internal("zero-width terminal".to_owned()));
            }
            let start = *pos;
            *pos += length;
            if self.table.terminals[terminal].ignore {
                continue;
            }
            return Ok((self.table.terminals[terminal].name, start, *pos));
        }
    }
    fn lex(
        &self,
        source: &str,
        pos: &mut usize,
        state: usize,
        positions: &[Position],
    ) -> Result<Token, Failure> {
        let (kind, start, end) = self.scan(source, pos, state)?;
        Ok(Token {
            kind,
            text: source[start..end].to_owned(),
            span: Span {
                start: positions[start],
                end: positions[end],
            },
        })
    }
    fn action(&self, state: usize, symbol: usize) -> Option<[usize; 3]> {
        let row = &self.table.states[state];
        row.binary_search_by_key(&symbol, |a| a[0])
            .ok()
            .map(|i| row[i])
    }
    fn reduce(
        &self,
        rule: &Rule,
        children: Vec<Value>,
        stats: &mut Stats,
        with_spans: bool,
    ) -> Result<Value, String> {
        let container = if with_spans {
            let mut spans = children.iter().filter_map(Value::container);
            let first = spans.next();
            let last = spans.last().or(first);
            first.zip(last).map(|(a, b)| Span {
                start: a.start,
                end: b.end,
            })
        } else {
            None
        };
        // The deepest child is tracked while children are collected. An inlined private
        // helper (own depth 0) already carries the depth of everything it holds, so a
        // long comma list never rescans its growing child vector: rescanning it at every
        // reduction made flat lists quadratic. Every child visited here counts in
        // `Stats::children_visited`, which `tests/linear.rs` bounds.
        let mut filtered = Vec::new();
        let mut deepest_child = 0usize;
        for (child, (_, expand)) in children.into_iter().zip(rule.rhs.iter()) {
            stats.children_visited += 1;
            if *expand {
                match child {
                    Value::Tree(mut node) => {
                        deepest_child = deepest_child.max(node.depth);
                        if filtered.is_empty() {
                            filtered = node.children;
                        } else {
                            filtered.append(&mut node.children);
                        }
                    }
                    _ => {
                        return Err("private helper did not produce tree".to_owned());
                    }
                }
            } else {
                if let Value::Tree(node) = &child {
                    deepest_child = deepest_child.max(node.depth);
                }
                filtered.push(child);
            }
        }
        if rule.expand1 && filtered.len() == 1 {
            let mut child = filtered.pop().unwrap();
            if let Value::Tree(ref mut node) = child {
                node.container = container;
            }
            return Ok(child);
        }
        // Private helpers are inlined by their owning rule and do not add a
        // retained CST level. expand1 has already returned its sole child.
        let own_depth = usize::from(!self.table.symbols[rule.kind].starts_with('_'));
        let depth = own_depth + deepest_child;
        if depth > MAX_CST_DEPTH {
            stats.depth_limit = true;
            // Continue LR recognition to keep syntax errors ahead of limits.
            // Each discarded subtree is itself bounded, including its Drop.
            filtered.clear();
        }
        stats.tree_nodes_constructed += 1;
        Ok(Value::Tree(Node {
            depth,
            kind: rule.kind,
            children: filtered,
            span: container,
            container,
        }))
    }
    pub fn parse(&self, source: &str) -> Result<(Value, Stats), Failure> {
        let positions = Self::positions(source);
        let mut states = vec![self.table.start];
        let mut values = Vec::new();
        let mut pos = 0;
        let mut stats = Stats::default();
        loop {
            let token = self.lex(source, &mut pos, *states.last().unwrap(), &positions)?;
            loop {
                let state = *states.last().unwrap();
                let [_, action, target] =
                    self.action(state, token.kind)
                        .ok_or_else(|| Failure::Syntax {
                            message: format!(
                                "unexpected {} {:?}",
                                self.table.symbols[token.kind], token.text
                            ),
                            byte: source
                                .char_indices()
                                .nth(token.span.start.offset)
                                .map(|(i, _)| i)
                                .unwrap_or(source.len()),
                        })?;
                if action == 0 {
                    stats.tokens += 1;
                    states.push(target);
                    values.push(Value::Token(token));
                    break;
                }
                let rule = &self.table.rules[target];
                stats.reductions += 1;
                let count = rule.rhs.len();
                states.truncate(states.len() - count);
                let children = values.split_off(values.len() - count);
                let value = self.reduce(rule, children, &mut stats, true)?;
                let goto = self
                    .action(*states.last().unwrap(), rule.origin)
                    .ok_or_else(|| "missing goto".to_owned())?;
                if goto[1] != 0 {
                    return Err(Failure::Internal("goto is not shift".to_owned()));
                }
                states.push(goto[2]);
                values.push(value);
                if token.kind == self.table.eof && goto[2] == self.table.end {
                    let mut root = values.pop().ok_or_else(|| "missing result".to_owned())?;
                    if let Value::Tree(ref mut n) = root {
                        n.span = Some(Span {
                            start: positions[0],
                            end: positions[source.len()],
                        });
                    }
                    if stats.depth_limit {
                        return Err(Failure::Limit);
                    }
                    return Ok((root, stats));
                }
            }
        }
    }
}

impl Parser {
    /// A parser over the embedded table, trusting its own grammar fingerprint. Python
    /// callers use `Parser::new` with the fingerprint of the grammar they loaded.
    pub fn embedded() -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Fingerprint {
            grammar_sha256: String,
        }
        let fingerprint: Fingerprint = serde_json::from_str(include_str!("../../parser/table.json"))
            .map_err(|e| e.to_string())?;
        Self::new(&fingerprint.grammar_sha256)
    }

    /// The grammar symbol (rule or terminal) name for a node or token kind.
    pub fn symbol(&self, kind: usize) -> &str {
        &self.table.symbols[kind]
    }

    /// The grammar fingerprint embedded in the table.
    pub fn grammar_sha256(&self) -> &str {
        &self.table.grammar_sha256
    }
}
pub mod snapshot;

pub mod format;
