use super::{Comment, Input, Leaf, Result, WIDTH, wrap};

const STEP: usize = 4;

fn gap(prev: &Leaf, cur: &Leaf) -> bool {
    let a = prev.token.text.as_str();
    let b = cur.token.text.as_str();
    !(prev.unary
        || cur.call
        || matches!(a, "(" | "[" | "...[" | "." | "::")
        || matches!(b, ")" | "]" | "," | ";" | ":" | "." | "::" | "...[")
        || a == "{" && b == "}")
}

#[derive(Default, Clone)]
struct Group {
    broken: bool,
    block: bool,
    has_comma: bool,
    width: usize,
}

fn groups(tokens: &[Leaf]) -> Vec<Group> {
    let mut data = vec![Group::default(); tokens.len()];
    let mut stack = vec![];
    let mut width = 0;
    for (i, t) in tokens.iter().enumerate() {
        let text = t.token.text.as_str();
        if i > 0 && gap(&tokens[i - 1], t) {
            width += 1;
        }
        let before = width;
        width += text.chars().count();
        if let Some(&(start, _)) = stack.last() {
            let g: &mut Group = &mut data[start];
            if t.newline || !t.before.is_empty() {
                g.broken = true;
            }
            if text == "," {
                g.has_comma = true;
            }
        }
        match text {
            "{" | "(" | "[" | "...[" => {
                data[i].block = text == "{" && !t.inline_brace;
                stack.push((i, before));
            }
            ")" | "]" | "}" => {
                if let Some((j, base)) = stack.pop() {
                    data[j].width = width - base;
                }
            }
            _ => {}
        }
    }
    data
}

struct Writer {
    out: String,
    col: usize,
    eol: &'static str,
    limit: usize,
}
impl Writer {
    fn line(&mut self, blank: bool) {
        if self.col > 0 {
            self.out.push_str(self.eol);
            self.col = 0;
        }
        if blank
            && !self.out.is_empty()
            && !self.out.ends_with("\n\n")
            && !self.out.ends_with("\r\n\r\n")
        {
            self.out.push_str(self.eol);
        }
    }
    fn put(&mut self, text: &str, indent: usize, space: bool) -> Result<()> {
        let n = if self.col == 0 {
            indent
        } else {
            usize::from(space)
        };
        if self.out.len() + n + text.len() > self.limit {
            return Err("formatter expansion limit".to_string().into());
        }
        self.out.extend(std::iter::repeat_n(' ', n));
        self.out.push_str(text);
        self.col += n + text.chars().count();
        Ok(())
    }
    fn comments(&mut self, comments: &[Comment], indent: usize) -> Result<()> {
        for c in comments {
            if !c.trailing {
                self.line(c.blank);
            }
            self.put(c.body, indent, true)?;
            self.line(false);
        }
        Ok(())
    }
}

pub(super) fn render(input: &Input, size: usize) -> Result<(String, Vec<(usize, usize)>)> {
    let tokens = &input.leaves;
    let mut w = Writer {
        out: String::new(),
        col: 0,
        eol: input.eol,
        limit: size.saturating_mul(32).saturating_add(65536),
    };
    let mut stack: Vec<bool> = Vec::new();
    let mut indent = 0;
    let data = groups(tokens);
    // Measure the next tightly bound run once. Keep paths and calls
    // together where possible, then allow a break before a selector.
    let mut run = vec![0; tokens.len()];
    for i in (0..tokens.len()).rev() {
        let mut n = tokens[i].token.text.chars().count();
        if let Some(t) = tokens.get(i + 1)
            && !gap(&tokens[i], t)
            && (!matches!(tokens[i].token.text.as_str(), "[" | "(")
                || matches!(t.token.text.as_str(), ")" | "]"))
        {
            n += run[i + 1];
        }
        run[i] = n;
    }
    let mut splits = vec![];
    for (i, t) in tokens.iter().enumerate() {
        let text = t.token.text.as_str();
        let prev = i.checked_sub(1).map(|j| &tokens[j]);
        let a = prev.map_or("", |l| l.token.text.as_str());
        let space = prev.is_some_and(|l| gap(l, t));
        w.comments(&t.before, indent)?;
        let close = matches!(text, ")" | "]" | "}");
        let broken = stack.last() == Some(&true);
        if close && stack.pop() == Some(true) {
            indent -= STEP;
        }
        let own_line = t.line > 0
            || broken && (close || matches!(a, "," | "(" | "[" | "...[" | "{" | ";"))
            || a.starts_with("///");
        let mut depth = indent;
        if own_line {
            w.line(t.line == 2 && t.before.is_empty() || t.blank);
        } else if t.blank && !t.before.is_empty() {
            w.line(true);
        }
        let width = text.chars().count();
        let after = tokens.get(i + 1);
        let suffix = usize::from(after.is_some_and(|l| l.token.text == ";"));
        let mut span = run[i];
        if matches!(
            text,
            "as" | "on" | "of" | "requires" | "assigned" | "inverse" | "deletion" | "default"
        ) && after.is_some()
        {
            span += 1 + run[i + 1];
        }
        let over = w.col + usize::from(space) + span > WIDTH;
        let continuation = matches!(
            a,
            "+" | "-"
                | "*"
                | "/"
                | "="
                | "|"
                | "and"
                | "or"
                | "default"
                | "requires"
                | "=="
                | "!="
                | "++"
                | "%"
                | "->"
                | ":"
        );
        let breakpoint = space || text == "." || (matches!(a, "[" | "(") && !close);
        if w.col > 0 && !own_line && ((breakpoint && over) || (continuation && t.newline)) {
            depth += STEP;
            w.line(false);
        }
        if matches!(text, "(" | "[" | "...[" | "{") {
            let g = &data[i];
            let multiline = (g.block && !after.is_some_and(|l| l.token.text == "}"))
                || g.broken
                || (g.has_comma && w.col.max(depth) + usize::from(space) + g.width > WIDTH);
            stack.push(multiline);
            if multiline {
                indent += STEP;
            }
        }
        if t.plain_default
            && width + depth + suffix > WIDTH
            && w.col == 0
            && let Some(parts) = wrap::split(&text[1..text.len() - 1], depth, suffix)
        {
            splits.push((i, parts.len()));
            for (j, part) in parts.iter().enumerate() {
                if j > 0 {
                    w.put("+", depth, true)?;
                    w.line(false);
                }
                w.put("\"", depth, false)?;
                w.put(part, depth, false)?;
                w.put("\"", depth, false)?;
            }
            continue;
        }
        let payload = if text.starts_with("///") {
            text.strip_suffix('\r').unwrap_or(text)
        } else {
            text
        };
        w.put(payload, depth, space && a != "{")?;
    }
    w.comments(&input.end, 0)?;
    w.line(false);
    Ok((w.out, splits))
}
