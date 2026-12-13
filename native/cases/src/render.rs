//! The lexical grammar of `RENDERING.md`. Renderers build a `Doc` and print it here,
//! so quoting, set order and the size limit have one implementation.

/// A rendering longer than this is replaced by `Oversize(limit=LIMIT)`.
pub const LIMIT: usize = 1 << 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Doc {
    Node(&'static str, Vec<(&'static str, Doc)>),
    List(Vec<Doc>),
    /// Printed sorted by rendered bytes, duplicates removed.
    Set(Vec<Doc>),
    /// Printed as a JSON string literal.
    Text(String),
    /// Printed verbatim: `none`, booleans, `builtin`, integers and vocabulary words.
    Atom(String),
}

impl Doc {
    pub fn atom(text: impl ToString) -> Doc {
        Doc::Atom(text.to_string())
    }

    /// The document, or the atom `none`.
    pub fn opt(doc: Option<Doc>) -> Doc {
        doc.unwrap_or_else(|| Doc::atom("none"))
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        if out.len() > LIMIT {
            return format!("Oversize(limit={LIMIT})");
        }
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Doc::Node(tag, fields) => {
                out.push_str(tag);
                out.push('(');
                for (n, (name, value)) in fields.iter().enumerate() {
                    if n > 0 {
                        out.push(',');
                    }
                    out.push_str(name);
                    out.push('=');
                    value.write(out);
                }
                out.push(')');
            }
            Doc::List(items) => join(out, '[', items.iter().map(Doc::render), ']'),
            Doc::Set(items) => {
                let mut items: Vec<String> = items.iter().map(Doc::render).collect();
                items.sort();
                items.dedup();
                join(out, '{', items.into_iter(), '}');
            }
            Doc::Text(text) => out.push_str(&serde_json::Value::from(text.as_str()).to_string()),
            Doc::Atom(atom) => out.push_str(atom),
        }
    }
}

fn join(out: &mut String, open: char, items: impl Iterator<Item = String>, close: char) {
    out.push(open);
    for (n, item) in items.enumerate() {
        if n > 0 {
            out.push(',');
        }
        out.push_str(&item);
    }
    out.push(close);
}
