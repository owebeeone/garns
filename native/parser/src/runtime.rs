use fancy_regex::Regex;
use serde::Deserialize;
use std::{collections::HashMap, time::Instant};

#[derive(Deserialize)]
struct Terminal {
    name: usize,
    pattern: String,
    ignore: bool,
    first: Vec<usize>,
}
#[derive(Deserialize)]
struct Rule {
    origin: usize,
    kind: usize,
    expand1: bool,
    rhs: Vec<(usize, bool)>,
}
#[derive(Deserialize)]
struct Table {
    symbols: Vec<String>,
    terminals: Vec<Terminal>,
    lexers: Vec<Vec<usize>>,
    states: Vec<Vec<[usize; 3]>>,
    rules: Vec<Rule>,
    start: usize,
    end: usize,
    eof: usize,
    grammar_sha256: String,
    format_version: u32,
    generator_lark_version: String,
}
#[derive(Clone, Copy)]
struct Position {
    offset: usize,
    line: usize,
    column: usize,
}
#[derive(Clone, Copy)]
struct Span {
    start: Position,
    end: Position,
}
#[derive(Clone)]
struct Token {
    kind: usize,
    text: String,
    span: Span,
}
const MAX_CST_DEPTH: usize = 128;

struct Node {
    depth: usize,
    kind: usize,
    children: Vec<Value>,
    span: Option<Span>,
    container: Option<Span>,
}
enum Value {
    Token(Token),
    Tree(Node),
}
#[derive(Default)]
struct Stats {
    tokens: usize,
    reductions: usize,
    tree_nodes_constructed: usize,
    depth_limit: bool,
}
impl Value {
    fn container(&self) -> Option<Span> {
        match self {
            Self::Token(t) => Some(t.span),
            Self::Tree(n) => n.container,
        }
    }
}
enum Failure {
    Syntax { message: String, byte: usize },
    Internal(String),
    Limit,
}
impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self::Internal(message)
    }
}
struct Parser {
    table: Table,
    regexes: Vec<Regex>,
    buckets: Vec<Vec<Vec<usize>>>,
    state_lexer: Vec<usize>,
}
impl Parser {
    fn new(expected_sha256: &str) -> Result<Self, String> {
        let table: Table =
            serde_json::from_str(include_str!("../table.json")).map_err(|e| e.to_string())?;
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
    fn positions(source: &str) -> Vec<Position> {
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
        // reduction made flat lists quadratic.
        let mut filtered = Vec::new();
        let mut deepest_child = 0usize;
        for (child, (_, expand)) in children.into_iter().zip(rule.rhs.iter()) {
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
    fn parse(&self, source: &str) -> Result<(Value, Stats), Failure> {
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
