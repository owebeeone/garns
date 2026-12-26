//! Replay the ordered nominal fold without invoking the compiler or scheduler.
use super::*;

pub(super) fn validate_rules(nodes: &[Node], worlds: &[Option<usize>]) -> Result<(), Error> {
    let modules = static_modules(nodes, worlds);
    for (id, n) in nodes.iter().enumerate() {
        let mut seen = BTreeSet::new();
        for (token, right, result) in &n.facts.operators {
            if !matches!(token.as_str(), "+" | "-" | "*")
                || !seen.insert((token, right))
                || token == "+" && *right == id && *result != id
            {
                return Err(bad("invalid or conflicting operator"));
            }
            for index in [id, *right, *result] {
                let ty = &nodes[index];
                if worlds[index].is_none() {
                    let (_, path) = ty
                        .path
                        .split_last()
                        .ok_or_else(|| bad("missing static intent path"))?;
                    let file = &n
                        .origin
                        .as_ref()
                        .ok_or_else(|| bad("missing static intent source"))?
                        .file;
                    if !modules
                        .get(&(path, file))
                        .is_some_and(|m| record_rows::contains(m, ty))
                        || !ty.context.bindings.is_empty()
                        || !ty.context.arguments.is_empty()
                    {
                        return Err(bad("invalid static operator owner"));
                    }
                }
                if ty.kind != Kind::Intent
                    || worlds[index] != worlds[id]
                    || ty.path.split_last().map(|p| p.1) != n.path.split_last().map(|p| p.1)
                    || !ty.facts.base.is_some_and(|base| {
                        nodes[base].kind == Kind::BuiltinType && nodes[base].name == "Integer"
                    })
                {
                    return Err(bad("foreign or non-integer operator intent"));
                }
            }
        }
    }
    Ok(())
}

pub(super) fn intent(nodes: &[Node], mut ty: usize, mut present: bool) -> Option<usize> {
    for _ in 0..nodes.len() {
        let node = &nodes[ty];
        match node.kind {
            Kind::Intent => return Some(ty),
            Kind::Type | Kind::ValueType
                if node.facts.requires.is_empty() && node.facts.requirements.is_empty() =>
            {
                ty = node.facts.base?
            }
            Kind::BuiltinType if present && node.name == "optional" => {
                let [Target::Declaration(payload)] = node.context.arguments.as_slice() else {
                    return None;
                };
                ty = *payload;
                present = false;
            }
            _ => return None,
        }
    }
    None
}

// Mirror runtime_type's short-circuit null_guard, retaining the exact binding.
pub(super) fn guarded_parameter(expr: &Expr, syntax: &Syntax) -> Option<usize> {
    if syntax.kind != "boolean_sequence" {
        return None;
    }
    let test = syntax.children.first()?;
    let [path, op, null] = test.children.as_slice() else {
        return None;
    };
    let [connective] = syntax.children.get(1)?.children.as_slice() else {
        return None;
    };
    if test.kind != "comparison"
        || path.kind != "path"
        || path.children.len() != 1
        || null.kind != "null"
        || !matches!(
            (op.text.as_deref(), connective.text.as_deref()),
            (Some("!="), Some("and")) | (Some("=="), Some("or"))
        )
    {
        return None;
    }
    let Link::Name(p) = expr.children.first()?.children.first()?.link else {
        return None;
    };
    Some(p)
}

fn operand(nodes: &[Node], expr: &Expr, syntax: &Syntax, narrowed: &[usize]) -> Option<usize> {
    if matches!(syntax.kind.as_str(), "grouped" | "boolean_sequence") && expr.children.len() == 1 {
        return operand(
            nodes,
            &expr.children[0],
            syntax.children.iter().find(|s| s.text.is_none())?,
            narrowed,
        );
    }
    // A parenthesized legacy same-unit guard sum carries its unit through
    // the children, without creating a new checked result obligation.
    if syntax.kind == "sum"
        && expr.arithmetic.is_empty()
        && expr.ty.is_none()
        && syntax
            .children
            .iter()
            .filter_map(|s| s.text.as_deref())
            .all(|t| t == "+")
    {
        let mut terms = expr
            .children
            .iter()
            .zip(syntax.children.iter().filter(|c| c.text.is_none()))
            .map(|(e, s)| operand(nodes, e, s, narrowed));
        let first = terms.next()??;
        return terms.all(|v| v == Some(first)).then_some(first);
    }
    if let Link::Name(id) = expr.link
        && (nodes[id].kind == Kind::Parameter
            || nodes[id].kind == Kind::Value && nodes[id].facts.value.is_some())
    {
        return intent(nodes, nodes[id].facts.base?, narrowed.contains(&id));
    }
    expr.ty.map(|t| intent(nodes, t, false).unwrap_or(t))
}

pub(super) fn validate_steps(
    nodes: &[Node],
    owner: &Node,
    expr: &Expr,
    syntax: &Syntax,
    guard: bool,
    narrowed: &[usize],
    v2: bool,
) -> Result<(), Error> {
    if !matches!(syntax.kind.as_str(), "sum" | "product") {
        return if expr.arithmetic.is_empty() {
            Ok(())
        } else {
            Err(bad("misplaced operator fold"))
        };
    }
    let mut operands = expr
        .children
        .iter()
        .zip(syntax.children.iter().filter(|c| c.text.is_none()))
        .map(|(e, s)| operand(nodes, e, s, narrowed));
    let first = operands.next().flatten();
    if expr.arithmetic.is_empty() {
        if expr.ty.is_some_and(|t| nodes[t].kind == Kind::Intent)
            || first.is_some_and(|t| {
                v2 && nodes[t].kind == Kind::Intent
                    && matches!(owner.kind, Kind::Operation | Kind::Query | Kind::Question)
                    && (!guard
                        || syntax.kind != "sum"
                        || syntax
                            .children
                            .iter()
                            .filter_map(|c| c.text.as_deref())
                            .any(|t| t != "+")
                        || operands.any(|v| v != Some(t)))
            })
        {
            return Err(bad("missing checked arithmetic"));
        }
        return Ok(());
    }
    if !matches!(owner.kind, Kind::Query | Kind::Question | Kind::Operation)
        || !matches!(expr.link, Link::Structural)
        || expr.children.len() != expr.arithmetic.len() + 1
        || syntax.children.len() != expr.arithmetic.len() * 2 + 1
        || !expr.arithmetic.iter().any(|step| step.check_result)
    {
        return Err(bad("invalid operator fold"));
    }
    let mut left = first;
    for (i, step) in expr.arithmetic.iter().enumerate() {
        let implicit = guard && step.left == step.right && step.token == "+";
        if left != Some(step.left)
            || operands.next().flatten() != Some(step.right)
            || syntax.children[2 * i + 1].text.as_deref() != Some(&step.token)
            || (syntax.kind == "product") != (step.token == "*")
            || step.check_result == implicit
            || (if implicit {
                step.result != step.left
            } else {
                !nodes[step.left]
                    .facts
                    .operators
                    .iter()
                    .any(|(token, r, out)| {
                        *token == step.token && *r == step.right && *out == step.result
                    })
            })
        {
            return Err(bad("inconsistent operator selection or validation"));
        }
        left = Some(step.result);
    }
    if left != expr.ty {
        return Err(bad("wrong operator result"));
    }
    Ok(())
}

// Replay the same integer-only, conjunctive bounds admitted by the compiler.
fn ungroup(mut node: &Syntax) -> &Syntax {
    loop {
        node = match (node.kind.as_str(), node.children.as_slice()) {
            ("grouped", [_, inner, _]) | ("boolean_sequence", [inner]) => inner,
            _ => return node,
        };
    }
}

fn accepts_integer(root: &Syntax, value: &Constant) -> bool {
    let Constant::Integer(actual) = value else {
        return false;
    };
    let mut todo = vec![root];
    while let Some(s) = todo.pop() {
        match (s.kind.as_str(), s.children.as_slice()) {
            ("boolean_sequence", parts) if parts.len() % 2 == 1 => {
                for (i, part) in parts.iter().enumerate() {
                    if i % 2 == 0 {
                        todo.push(part);
                    } else if part.children.first().and_then(|op| op.text.as_deref()) != Some("and")
                    {
                        return false;
                    }
                }
            }
            ("grouped", [_, part, _]) => todo.push(part),
            ("comparison", [a, op, b]) => {
                let (a, b) = (ungroup(a), ungroup(b));
                let (other, reverse) = if a.kind == "validation_input" {
                    (b, false)
                } else if b.kind == "validation_input" {
                    (a, true)
                } else {
                    return false;
                };
                let mut tokens = vec![other];
                let mut text = String::new();
                while let Some(x) = tokens.pop() {
                    if let Some(t) = &x.text {
                        if !matches!(t.as_str(), "(" | ")") {
                            text.push_str(t);
                        }
                    } else {
                        tokens.extend(x.children.iter().rev());
                    }
                }
                let Ok(n) = text.parse() else {
                    return false;
                };
                let (l, r) = if reverse { (&n, actual) } else { (actual, &n) };
                if !match op.text.as_deref() {
                    Some(">=") => l >= r,
                    Some("<=") => l <= r,
                    Some(">") => l > r,
                    Some("<") => l < r,
                    Some("==") => l == r,
                    Some("!=") => l != r,
                    _ => false,
                } {
                    return false;
                }
            }
            _ => return false,
        }
    }
    true
}

pub(super) fn validate_constants(nodes: &[Node], values: &[Constant]) -> Result<(), Error> {
    for n in nodes
        .iter()
        .filter(|n| n.kind == Kind::Value && n.facts.value.is_some())
    {
        let value = &values[n.facts.value.unwrap()];
        if !matches!(value, Constant::Integer(_)) || !n.facts.requires.is_empty() {
            return Err(bad("invalid typed constant"));
        }
        let mut base = n.facts.base.ok_or_else(|| bad("missing constant type"))?;
        let mut seen = BTreeSet::new();
        while nodes[base].kind != Kind::BuiltinType {
            let layer = &nodes[base];
            if !seen.insert(base)
                || !matches!(layer.kind, Kind::Intent | Kind::Type | Kind::ValueType)
                || !layer
                    .facts
                    .requires
                    .iter()
                    .all(|e| accepts_integer(&e.syntax, value))
            {
                return Err(bad("invalid integer constant constraint"));
            }
            base = layer
                .facts
                .base
                .ok_or_else(|| bad("missing constant carrier"))?;
        }
        if nodes[base].name != "Integer" {
            return Err(bad("non-integer constant carrier"));
        }
    }
    Ok(())
}
