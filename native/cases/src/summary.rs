//! The summary view of a rendering (`RENDERING.md`, "Stated expectations"): the short
//! text that hand-written expectations use, such as `Pair[Text, Integer]` or `3`.
//! It is the view of the old template runner (`b836420:tests/template_goldens.rs`),
//! computed from a rendering instead of from a session.

enum Node<'a> {
    Tag(&'a str, Vec<(&'a str, Node<'a>)>),
    /// A list or a set.
    Items(Vec<Node<'a>>),
    /// A JSON string literal, quotes included.
    Text(&'a str),
    Atom(&'a str),
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        if found {
            self.at += 1;
        }
        found
    }

    fn value(&mut self) -> Option<Node<'a>> {
        let start = self.at;
        match self.peek()? {
            b'[' | b'{' => {
                let close = if self.peek() == Some(b'[') { b']' } else { b'}' };
                self.at += 1;
                Some(Node::Items(self.items(close, Self::value)?))
            }
            b'"' => {
                self.at += 1;
                loop {
                    match self.peek()? {
                        b'\\' => {
                            self.at += 2;
                        }
                        b'"' => {
                            break;
                        }
                        _ => {
                            self.at += 1;
                        }
                    }
                }
                self.at += 1;
                Some(Node::Text(&self.text[start..self.at]))
            }
            _ => {
                while self.peek().is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
                    self.at += 1;
                }
                let word = &self.text[start..self.at];
                if word.is_empty() {
                    return None;
                }
                if self.eat(b'(') {
                    return Some(Node::Tag(word, self.items(b')', Self::field)?));
                }
                Some(Node::Atom(word))
            }
        }
    }

    fn field(&mut self) -> Option<(&'a str, Node<'a>)> {
        let start = self.at;
        while self.peek()? != b'=' {
            self.at += 1;
        }
        let name = &self.text[start..self.at];
        self.at += 1;
        Some((name, self.value()?))
    }

    fn items<T>(&mut self, close: u8, item: fn(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let mut out = Vec::new();
        if self.eat(close) {
            return Some(out);
        }
        loop {
            out.push(item(self)?);
            if self.eat(close) {
                return Some(out);
            }
            if !self.eat(b',') {
                return None;
            }
        }
    }
}

/// The summary of a rendering, or `None` when the text is not a rendering.
/// Aliases are stripped at every level; packs among an application's arguments are
/// flattened; a variant the view does not cover prints as `<unrenderable Tag>`.
pub fn summary(rendering: &str) -> Option<String> {
    let mut parser = Parser { text: rendering, at: 0 };
    let node = parser.value()?;
    if parser.at != rendering.len() {
        return None;
    }
    view(&node)
}

fn field<'n, 'a>(fields: &'n [(&'a str, Node<'a>)], name: &str) -> Option<&'n Node<'a>> {
    fields.iter().find(|(n, _)| *n == name).map(|(_, v)| v)
}

fn view(node: &Node) -> Option<String> {
    let Node::Tag(tag, fields) = node else {
        return None;
    };
    let get = |name| field(fields, name);
    match *tag {
        "Alias" => view(get("target")?),
        "Declared" => view(get("reference")?),
        "FamilyView" => view(get("family")?),
        "Nominal" | "Bound" | "Family" => name(get("symbol")?),
        "Constant" => constant(get("value")?),
        "Application" => {
            let Node::Items(arguments) = get("arguments")? else {
                return None;
            };
            let mut out = Vec::new();
            for argument in arguments {
                match argument {
                    Node::Tag("Pack", pack) => {
                        let Node::Items(elements) = field(pack, "elements")? else {
                            return None;
                        };
                        out.extend(elements.iter().map(view).collect::<Option<Vec<_>>>()?);
                    }
                    other => out.push(view(other)?),
                }
            }
            Some(format!("{}[{}]", view(get("family")?)?, out.join(", ")))
        }
        other => Some(format!("<unrenderable {other}>")),
    }
}

/// The last segment of a symbol's path.
fn name(symbol: &Node) -> Option<String> {
    let Node::Tag("Sym", fields) = symbol else {
        return None;
    };
    let Node::Text(path) = field(fields, "path")? else {
        return None;
    };
    let path: String = serde_json::from_str(path).ok()?;
    path.rsplit('.').next().map(str::to_owned)
}

fn constant(value: &Node) -> Option<String> {
    match value {
        Node::Text(text) | Node::Atom(text) => Some((*text).to_owned()),
        Node::Items(items) => Some(format!("[{}]", items.iter().map(constant).collect::<Option<Vec<_>>>()?.join(", "))),
        Node::Tag(..) => None,
    }
}
