//! Reference decoding: the static dotted-name form of a reference (the reference's
//! `static_names` / `require_static_names`). A shape the reference rejects with
//! `CSTError` is a `ShapeError`, which becomes an `E_STATIC_PATH` diagnostic.

use garns_syntax::Value;

use crate::cst::{children, first_text, nodes, Grammar};

/// A reference shape the reference rejects with `CSTError`.
pub(super) struct ShapeError<'a> {
    pub message: &'static str,
    pub at: &'a Value,
}

/// One step after the root of a reference.
enum ReferenceStep {
    /// `. name`
    Member(String),
    /// An application, call, `without` or index: not part of a static name.
    Other,
}

fn reference_step<'a>(g: Grammar<'a>, part: &'a Value) -> Result<ReferenceStep, ShapeError<'a>> {
    let parts: Vec<&Value> = nodes(part).collect();
    let first_token = children(part).iter().find_map(|c| match c {
        Value::Token(t) => Some(t.text.as_str()),
        Value::Tree(_) => None,
    });
    if parts.iter().any(|p| g.is(p, "bracket_arguments")) {
        return Ok(ReferenceStep::Other);
    }
    if first_token == Some(".") && parts.len() == 1 && g.is(parts[0], "name") {
        return Ok(ReferenceStep::Member(first_text(parts[0]).unwrap_or_default().to_owned()));
    }
    if matches!(first_token, Some("(") | Some("without")) || (first_token == Some("[") && parts.len() == 1) {
        return Ok(ReferenceStep::Other);
    }
    Err(ShapeError { message: "unknown reference suffix", at: part })
}

/// Unwrap single-operand boolean and argument wrappers around a reference.
fn scalar<'a>(g: Grammar<'a>, mut value: &'a Value) -> &'a Value {
    loop {
        let rule = g.rule(value);
        let mut parts = nodes(value);
        if matches!(rule, "boolean_sequence" | "argument_boolean")
            && let (Some(only), None) = (parts.next(), parts.next())
        {
            value = only;
            continue;
        }
        if rule == "argument"
            && let Some(last) = parts.last()
        {
            value = last;
            continue;
        }
        return value;
    }
}

/// The reference's `static_names`: a plain dotted path, `Ok(None)` for other reference
/// shapes, and `Err` where the reference raises `CSTError`.
pub(super) fn static_names<'a>(g: Grammar<'a>, value: &'a Value) -> Result<Option<Vec<String>>, ShapeError<'a>> {
    if g.is(value, "callable_path") {
        let parts = children(value);
        let first_is_name = matches!(parts.first(), Some(first @ Value::Token(_)) if g.rule(first) == "NAME");
        if !first_is_name || parts.len() % 2 != 1 {
            return Ok(None);
        }
        let mut result = vec![first_text(&parts[0]).unwrap_or_default().to_owned()];
        for pair in parts[1..].chunks(2) {
            let dot = matches!(&pair[0], Value::Token(t) if t.text == ".");
            if !dot || !g.is(&pair[1], "name") {
                return Ok(None);
            }
            result.push(first_text(&pair[1]).unwrap_or_default().to_owned());
        }
        return Ok(Some(result));
    }
    let value = scalar(g, value);
    if g.is(value, "name") || g.is(value, "identifier") {
        return Ok(Some(vec![first_text(value).unwrap_or_default().to_owned()]));
    }
    if !g.is(value, "path") && !g.is(value, "postfix") {
        return Ok(None);
    }
    let mut parts = nodes(value);
    let Some(root) = parts.next() else {
        return Err(ShapeError { message: "missing reference receiver", at: value });
    };
    let mut names = Vec::new();
    let mut plain = g.is(root, "name");
    if plain {
        names.push(first_text(root).unwrap_or_default().to_owned());
    }
    for part in parts {
        match g.rule(part) {
            "pack_index" => plain = false,
            "postfix_part" => match reference_step(g, part)? {
                ReferenceStep::Member(name) => names.push(name),
                ReferenceStep::Other => plain = false,
            },
            _ => return Err(ShapeError { message: "unexpected reference syntax child", at: part }),
        }
    }
    Ok(plain.then_some(names))
}
