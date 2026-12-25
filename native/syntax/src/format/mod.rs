//! Lossless input for the formatter. No changes to the parser or CST wire format.
use crate::{Failure, Parser, Token, Value};

type Result<T> = std::result::Result<T, Failure>;

#[derive(Debug, PartialEq)]
struct Comment<'a> {
    body: &'a str,
    trailing: bool,
    blank: bool,
}

struct Leaf<'a> {
    token: &'a Token,
    before: Vec<Comment<'a>>,
    newline: bool,
    blank: bool,
    line: u8,
    unary: bool,
    start: usize,
    inline_brace: bool,
    call: bool,
    plain_default: bool,
    open: bool,
    close: bool,
}

struct Input<'a> {
    leaves: Vec<Leaf<'a>>,
    end: Vec<Comment<'a>>,
    eol: &'static str,
}

fn comments<'a>(
    mut gap: &'a str,
    first: bool,
    eol: &str,
    base: usize,
) -> Result<(Vec<Comment<'a>>, bool)> {
    let mut out = vec![];
    let len = gap.len();
    loop {
        let rest = gap.trim_start_matches([' ', '\t', '\r', '\n', '\x0c']);
        let lines = gap[..gap.len() - rest.len()].matches('\n').count();
        if rest.is_empty() {
            return Ok((out, lines > 1));
        }
        if !rest.starts_with("//") || rest.starts_with("///") {
            return Err("unaccounted source between tokens".to_string().into());
        }
        let (body, next) = match rest.find('\n') {
            Some(i) => (
                rest[..i].strip_suffix('\r').unwrap_or(&rest[..i]),
                &rest[i..],
            ),
            None => (rest, ""),
        };
        if body.ends_with('\r') && eol == "\n" {
            return Err(Failure::Syntax {
                message: "formatting would absorb a comment's final carriage return".into(),
                byte: base + len - rest.len() + body.len() - 1,
            });
        }
        out.push(Comment {
            body,
            trailing: !first && out.is_empty() && lines == 0,
            blank: lines > 1,
        });
        gap = next;
    }
}

impl<'a> Input<'a> {
    fn read(parser: &Parser, s: &'a str, tree: &'a Value) -> Result<Self> {
        let eol = if s.contains('\n') && s.match_indices('\n').all(|(i, _)| s[..i].ends_with('\r'))
        {
            "\r\n"
        } else {
            "\n"
        };
        let mut input = Self {
            leaves: vec![],
            end: vec![],
            eol,
        };
        input.walk(parser, tree);
        let mut positions = s
            .char_indices()
            .map(|(i, _)| i)
            .chain([s.len()])
            .enumerate()
            .peekable();
        let mut offset = |index: usize| -> Result<usize> {
            while positions.peek().is_some_and(|&(i, _)| i < index) {
                positions.next();
            }
            positions
                .peek()
                .filter(|&&(i, _)| i == index)
                .map(|&(_, byte)| byte)
                .ok_or_else(|| "bad token offset".to_string().into())
        };
        let mut prev = 0;
        for leaf in &mut input.leaves {
            let t = leaf.token;
            let start = offset(t.span.start.offset)?;
            let end = offset(t.span.end.offset)?;
            if start < prev || end <= start || s.get(start..end) != Some(&t.text) {
                return Err("inconsistent token span".to_string().into());
            }

            leaf.start = start;
            let gap = &s[prev..start];
            if t.text.starts_with("///") && t.text.ends_with("\r\r") && eol == "\n" {
                return Err(Failure::Syntax {
                    message: "ambiguous documentation line ending".into(),
                    byte: end - 2,
                });
            }
            (leaf.before, leaf.blank) = comments(gap, prev == 0, eol, prev)?;
            leaf.newline = gap.contains('\n');
            prev = end;
        }
        input.end = comments(&s[prev..], prev == 0, eol, prev)?.0;
        Ok(input)
    }

    fn walk(&mut self, p: &Parser, value: &'a Value) {
        let Value::Tree(node) = value else {
            if let Value::Token(token) = value {
                self.leaves.push(Leaf {
                    token,
                    before: vec![],
                    newline: false,
                    blank: false,
                    line: 0,
                    unary: false,
                    start: 0,
                    inline_brace: false,
                    call: false,
                    plain_default: false,
                    open: false,
                    close: false,
                });
            }
            return;
        };
        let kind = p.symbol(node.kind);
        let mut in_block = false;
        let mut plain_text = false;
        let mut last_top = "";
        for (i, child) in node.children.iter().enumerate() {
            let at = self.leaves.len();
            self.walk(p, child);
            let len = self.leaves.len();
            if at == len {
                continue;
            }
            if kind == "field_decl" && i == 2 {
                plain_text = len == at + 1 && self.leaves[at].token.text == "Text";
            }
            match child {
                Value::Token(t) => {
                    if t.text == "{" {
                        in_block = !matches!(
                            kind,
                            "object_literal" | "set_literal" | "enum_decl" | "import_decl"
                        );
                        self.leaves[at].inline_brace = !in_block;
                    }
                    if t.text == "}" {
                        in_block = false;
                    }
                    if kind == "negate" {
                        self.leaves[at].unary = true;
                    }
                    if t.text == "["
                        && matches!(
                            kind,
                            "template_parameters" | "bracket_arguments" | "postfix_part"
                        )
                    {
                        self.leaves[at].call = true;
                    }
                    if t.text == "("
                        && matches!(
                            kind,
                            "parameters"
                                | "operator_decl"
                                | "postfix_part"
                                | "supports_expr"
                                | "evaluate_expr"
                                | "backend_constructor"
                        )
                    {
                        self.leaves[at].call = true;
                    }
                }
                Value::Tree(n) => {
                    let name = p.symbol(n.kind);
                    if plain_text
                        && name == "field_modifier"
                        && len == at + 2
                        && self.leaves[at].token.text == "default"
                        && p.symbol(self.leaves[at + 1].token.kind) == "STRING"
                    {
                        self.leaves[at + 1].plain_default = true;
                    }
                    if kind == "start" {
                        self.leaves[at].line = if name == "import_decl" && last_top == name {
                            1
                        } else {
                            2
                        };
                        last_top = name;
                    } else if in_block {
                        self.leaves[at].line = 1;
                    }
                    if kind == "concatenation" && i > 0 && name == "sum" {
                        self.leaves[at].open = true;
                        self.leaves[len - 1].close = true;
                    }
                }
            }
        }
    }
}

mod layout;
mod wrap;
const WIDTH: usize = 100;

pub struct Formatted {
    pub text: String,
    pub overflow: Vec<(usize, usize)>,
    pub replacements: usize,
}

fn invalid() -> Failure {
    Failure::Internal("formatter could not preserve syntax or comments".into())
}

// Modify only grammar operators. A sum to the right of ++ must stay a
// single operand when both operators have additive precedence.
fn migrate(s: &str, input: &Input) -> String {
    let mut result = String::new();
    let mut prev = 0;
    for leaf in &input.leaves {
        let t = leaf.token;
        if t.text != "++" && !leaf.open && !leaf.close {
            continue;
        }
        let start = leaf.start;
        result.push_str(&s[prev..start]);
        if leaf.open {
            result.push('(');
        }
        if t.text == "++" {
            result.push_str(" + ");
        } else {
            result.push_str(&t.text);
        }
        if leaf.close {
            result.push(')');
        }
        prev = start + t.text.len();
    }
    result.push_str(&s[prev..]);
    result
}

// Project the old precedence tree independently of the printer. Ignore
// generated token IDs only for the intentional operator and grouping edits.
#[derive(PartialEq)]
enum Event<'a> {
    Start(&'a str),
    End,
    Token(&'a str),
}

fn projection<'a>(p: &'a Parser, v: &'a Value, out: &mut Vec<Event<'a>>) {
    use Event::{End, Start, Token};
    match v {
        Value::Token(t) => {
            out.push(Token(&t.text));
        }
        Value::Tree(n) if p.symbol(n.kind) == "concatenation" => {
            out.push(Start("sum"));
            for (i, c) in n.children.iter().enumerate() {
                if matches!(c,Value::Token(t) if t.text=="++") {
                    out.push(Token("+"));
                } else if let Value::Tree(sum) = c
                    && p.symbol(sum.kind) == "sum"
                {
                    if i == 0 {
                        for part in &sum.children {
                            projection(p, part, out);
                        }
                    } else {
                        out.extend([Start("grouped"), Token("("), Start("boolean_sequence")]);
                        projection(p, c, out);
                        out.extend([End, Token(")"), End]);
                    }
                } else {
                    projection(p, c, out);
                }
            }
            out.push(End);
        }
        Value::Tree(n) => {
            out.push(Start(p.symbol(n.kind)));
            for c in &n.children {
                projection(p, c, out);
            }
            out.push(End);
        }
    }
}

fn same_tree(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Token(x), Value::Token(y)) => {
            x.kind == y.kind
                && (x.text == y.text
                    || x.text.starts_with("///") && x.text.strip_suffix('\r') == Some(&y.text))
        }
        (Value::Tree(x), Value::Tree(y)) => {
            x.kind == y.kind
                && x.children.len() == y.children.len()
                && x.children
                    .iter()
                    .zip(&y.children)
                    .all(|(l, r)| same_tree(l, r))
        }
        _ => false,
    }
}

fn anchors<'a>(input: &Input<'a>) -> Vec<(usize, bool, &'a str)> {
    let mut out = vec![];
    for (i, list) in input
        .leaves
        .iter()
        .map(|l| &l.before)
        .chain([&input.end])
        .enumerate()
    {
        for c in list {
            out.push((i, c.trailing, c.body));
        }
    }
    out
}

impl Parser {
    /// Formatting never resolves declarations or changes parser acceptance.
    pub fn format_source(&self, source: &str) -> Result<Formatted> {
        let (mut tree, _) = self.parse(source)?;
        let input = Input::read(self, source, &tree)?;
        let replacements = input.leaves.iter().filter(|t| t.token.text == "++").count();
        let mut text = if replacements == 0 {
            source.to_owned()
        } else {
            migrate(source, &input)
        };
        if replacements > 0 {
            let candidate = self.parse(&text).map_err(|_| invalid())?.0;
            let mut expected = vec![];
            let mut actual = vec![];
            projection(self, &tree, &mut expected);
            projection(self, &candidate, &mut actual);
            if actual != expected {
                return Err(invalid());
            }
            tree = candidate;
        }
        // A newly multiline group can move the next wrap point one nesting
        // level per pass. Allow for the parsed depth in addition to the
        // ordinary layout passes. The parser caps depth at MAX_CST_DEPTH.
        // Still require a verified fixed point before returning any output.
        let depth = match &tree {
            Value::Tree(node) => node.depth,
            Value::Token(_) => 0,
        };
        for _ in 0..6 + depth {
            let input = Input::read(self, &text, &tree)?;
            let (next, splits) = layout::render(&input, source.len())?;
            if next == text {
                let overflow = text
                    .lines()
                    .enumerate()
                    .filter_map(|(i, l)| {
                        let width = l.chars().count();
                        (width > WIDTH).then_some((i + 1, width))
                    })
                    .collect();
                return Ok(Formatted {
                    text,
                    overflow,
                    replacements,
                });
            }
            let parsed = self.parse(&next).map_err(|_| invalid())?.0;
            let rendered = Input::read(self, &next, &parsed)?;
            if splits.is_empty() {
                if !same_tree(&tree, &parsed) || anchors(&input) != anchors(&rendered) {
                    return Err(invalid());
                }
            } else {
                // Build the expected tree independently by splicing ONLY the
                // new literal pieces into the original source.
                let mut expected = String::new();
                let mut start = 0;
                let mut offset = 0;
                for (idx, n) in splits {
                    let original = &input.leaves[idx];
                    let mut interior = String::new();
                    expected.push_str(&text[start..original.start]);
                    for j in 0..n {
                        let t = &rendered
                            .leaves
                            .get(idx + offset + 2 * j)
                            .ok_or_else(invalid)?
                            .token
                            .text;
                        let raw = t
                            .strip_prefix('"')
                            .and_then(|s| s.strip_suffix('"'))
                            .ok_or_else(invalid)?;
                        interior.push_str(raw);
                        if j != 0 {
                            expected.push_str(" + ");
                        }
                        expected.push_str(t);
                    }
                    let raw = &original.token.text;
                    if interior != raw[1..raw.len() - 1] {
                        return Err(invalid());
                    }
                    offset += 2 * (n - 1);
                    start = original.start + raw.len();
                }
                expected.push_str(&text[start..]);
                let reference = self.parse(&expected).map_err(|_| invalid())?.0;
                if !same_tree(&reference, &parsed)
                    || anchors(&Input::read(self, &expected, &reference)?) != anchors(&rendered)
                {
                    return Err(invalid());
                }
            }
            tree = parsed;
            text = next;
        }
        Err("formatter layout did not stabilize".to_string().into())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_ranges() {
        let p = Parser::embedded().unwrap();
        let source = "// Ω\r\nmodule M { /// note\r\n public alias X=\"//\" } // end";
        let (mut tree, _) = p.parse(source).ok().unwrap();
        let input = Input::read(&p, source, &tree).ok().unwrap();
        assert_eq!(input.eol, "\r\n");
        assert_eq!(input.leaves[0].before[0].body, "// Ω");
        assert_eq!(input.end[0].body, "// end");
        let Value::Tree(root) = &mut tree else {
            panic!()
        };
        let Value::Tree(module) = &mut root.children[0] else {
            panic!()
        };
        let Value::Token(t) = &mut module.children[0] else {
            panic!()
        };
        t.span.start.offset += 1;
        assert!(Input::read(&p, source, &tree).is_err());
        assert!(comments(" { ", true, "\n", 0).is_err());
    }
}
