//! Validate a supplied postorder CST against the embedded grammar. No source
//! text or file access. LR states check the exact retained child boundaries
//! and rule labels. Private helpers contribute their flattened arity only.
use super::*;

type Point = (usize, usize, usize);
pub type Item = (String, Option<String>, usize, Point, Point);

fn advances(a: Position, b: Position) -> bool {
    b.offset >= a.offset
        && b.line >= a.line
        && if b.line == a.line {
            b.column.checked_sub(a.column) == Some(b.offset - a.offset)
        } else {
            b.offset - a.offset >= b.line - a.line
                && b.column <= b.offset - a.offset - (b.line - a.line) + 1
        }
}

impl Parser {
    pub fn snapshot(&self, items: Vec<Item>) -> Result<Value, String> {
        self.validate(items)
            .ok_or_else(|| "invalid GARNS CST structure, token or span".into())
    }

    fn validate(&self, items: Vec<Item>) -> Option<Value> {
        let symbols: HashMap<_, _> = self
            .table
            .symbols
            .iter()
            .enumerate()
            .map(|(i, s)| (s.as_str(), i))
            .collect();
        let point = |(offset, line, column): Point| {
            (line > 0 && column > 0).then_some(Position {
                offset,
                line,
                column,
            })
        };
        let initial = point((0, 1, 1))?;
        let mut last = initial;
        let mut states = vec![self.table.start];
        let mut counts: Vec<usize> = vec![];
        let mut stack: Vec<Value> = vec![];
        let mut tokens = items
            .iter()
            .filter_map(|(name, text, ..)| text.as_ref().map(|_| name.clone()))
            .collect::<Vec<_>>()
            .into_iter();
        let mut records = items.into_iter();
        let mut lookahead = None;
        let mut end = false;
        loop {
            if lookahead.is_none() && !end {
                lookahead = tokens.next();
                end = lookahead.is_none();
            }
            let kind = match &lookahead {
                Some(s) => *symbols.get(s.as_str())?,
                None => self.table.eof,
            };
            let [_, action, target] = self.action(*states.last()?, kind)?;
            if action == 0 {
                let (name, text, n, a, b) = records.next()?;
                let text = text?;
                let start = point(a)?;
                let finish = point(b)?;
                if n != 0 || text.is_empty() || name != lookahead.take()? || !advances(last, start)
                {
                    return None;
                }
                let index = self
                    .table
                    .terminals
                    .iter()
                    .position(|t| t.name == kind && !t.ignore)?;
                // Contextual terminals (field labels, host requirements, etc.)
                // inspect following tokens. Trivia is absent from v3.
                let mut sample = text.clone();
                if self.table.terminals[index].pattern.contains("(?=") {
                    for next in records
                        .as_slice()
                        .iter()
                        .filter_map(|(_, s, ..)| s.as_deref())
                    {
                        sample.push(' ');
                        sample.push_str(next);
                        if self.symbol(kind) == "SELECT_BY" && next == "="
                            || self.symbol(kind) != "SELECT_BY"
                                && sample.split_whitespace().count() >= 5
                        {
                            break;
                        }
                    }
                }
                let m = self.regexes[index].find(&sample).ok()??;
                if m.start() != 0 || m.end() != text.len() {
                    return None;
                }
                let mut pos = start;
                for c in text.chars() {
                    pos.offset = pos.offset.checked_add(1)?;
                    if c == '\n' {
                        pos.line = pos.line.checked_add(1)?;
                        pos.column = 1;
                    } else {
                        pos.column = pos.column.checked_add(1)?;
                    }
                }
                if (pos.offset, pos.line, pos.column) != b {
                    return None;
                }
                last = finish;
                stack.push(Value::Token(Token {
                    kind,
                    text,
                    span: Span { start, end: finish },
                }));
                states.push(target);
                counts.push(1);
                continue;
            }
            let rule = &self.table.rules[target];
            let base = counts.len().checked_sub(rule.rhs.len())?;
            let count = counts.drain(base..).sum::<usize>();
            states.truncate(base + 1);
            let goto = self.action(*states.last()?, rule.origin)?[2];
            states.push(goto);
            if self.symbol(rule.kind).starts_with('_') {
                counts.push(count);
            } else if rule.expand1 && count == 1 {
                counts.push(1);
            } else {
                let (name, text, n, a, b) = records.next()?;
                if name != self.symbol(rule.kind) || text.is_some() || n != count {
                    return None;
                }
                let children = stack.split_off(stack.len().checked_sub(n)?);
                let depth = 1 + children
                    .iter()
                    .map(|v| match v {
                        Value::Tree(t) => t.depth,
                        _ => 0,
                    })
                    .max()
                    .unwrap_or(0);
                if depth > MAX_CST_DEPTH {
                    return None;
                }
                let span = Span {
                    start: point(a)?,
                    end: point(b)?,
                };
                if end && goto == self.table.end {
                    if a != (0, 1, 1) || !advances(last, span.end) {
                        return None;
                    }
                } else {
                    let mut spans = children.iter().filter_map(Value::container);
                    let first = spans.next()?;
                    let final_span = spans.last().unwrap_or(first);
                    let tuple = |p: Position| (p.offset, p.line, p.column);
                    if tuple(first.start) != a || tuple(final_span.end) != b {
                        return None;
                    }
                }
                stack.push(Value::Tree(Node {
                    kind: rule.kind,
                    span: Some(span),
                    container: Some(span),
                    children,
                    depth,
                }));
                counts.push(1);
            }
            if end && goto == self.table.end {
                if stack.len() != 1 || records.next().is_some() {
                    return None;
                }
                return stack.pop();
            }
        }
    }
}

/// Flat records keep serialization depth independent of the authored tree.
impl Value {
    pub fn snapshot_items(&self, parser: &Parser) -> Vec<Item> {
        fn emit(value: &Value, p: &Parser, out: &mut Vec<Item>) {
            let (kind, text, n, span) = match value {
                Value::Tree(node) => {
                    for child in &node.children {
                        emit(child, p, out);
                    }
                    (node.kind, None, node.children.len(), node.span)
                }
                Value::Token(token) => (token.kind, Some(token.text.clone()), 0, Some(token.span)),
            };
            let point = |pos: Position| (pos.offset, pos.line, pos.column);
            let start = span.map(|s| point(s.start)).unwrap_or((0, 1, 1));
            let end = span.map(|s| point(s.end)).unwrap_or((0, 1, 1));
            out.push((p.symbol(kind).to_owned(), text, n, start, end));
        }
        let mut out = vec![];
        emit(self, parser, &mut out);
        out
    }
}
