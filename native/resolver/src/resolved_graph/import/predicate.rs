//! Existential sources are checked in the enclosing scope. Only the WHERE
//! expression can use the new alias. Sibling expressions keep their own maps.
use super::*;

fn name(s: &Syntax) -> Option<&str> {
    let [leaf] = s.children.as_slice() else {
        return None;
    };
    if s.kind != "name" || !matches!(leaf.kind.as_str(), "NAME" | "FIELD_NAME" | "KW_VALUE") {
        return None;
    }
    leaf.text.as_deref().filter(|text| !text.is_empty())
}

pub(super) fn bind<'a>(
    nodes: &[Node],
    inventory: &SourceIndex<'_>,
    world: Option<usize>,
    predicate: usize,
    expr: &Expr,
    syntax: &'a Syntax,
    aliases: &mut BTreeMap<&'a str, usize>,
    locals: &[&str],
) -> Result<(), Error> {
    let parts = match syntax.children.as_slice() {
        [neg, rest @ ..] if neg.kind == "KW_NOT" && neg.text.as_deref() == Some("not") => rest,
        parts => parts,
    };
    let ([kw, path, alias, guard, body], [head, binding, _]) = (parts, expr.children.as_slice())
    else {
        return Err(bad("malformed predicate existential"));
    };
    if kw.kind != "KW_EXISTS"
        || kw.text.as_deref() != Some("exists")
        || path.kind != "path"
        || guard.kind != "KW_WHERE"
        || guard.text.as_deref() != Some("where")
        || body.kind != "boolean_sequence"
        || !matches!(binding.link, Link::Structural)
        || binding.ty.is_some()
        || !matches!(expr.link, Link::Structural)
        || !expr
            .ty
            .is_some_and(|t| nodes[t].kind == Kind::BuiltinType && nodes[t].name == "Boolean")
    {
        return Err(bad("invalid predicate existential"));
    }
    let alias = name(alias).ok_or_else(|| bad("missing predicate alias"))?;
    let first = path
        .children
        .first()
        .and_then(name)
        .ok_or_else(|| bad("missing predicate source"))?;
    let bound = |n: &str| {
        n == "row"
            || locals.contains(&n)
            || aliases.contains_key(n)
            || nodes[predicate]
                .facts
                .parameters
                .iter()
                .any(|&p| nodes[p].name == n)
    };
    if bound(first) || bound(alias) {
        return Err(bad("shadowed predicate source or alias"));
    }
    let Link::Name(source) = head.link else {
        return Err(bad("missing predicate source edge"));
    };
    if nodes[source].kind != Kind::Target
        || head.projection.is_some()
        || head.ty.is_some()
        || inventory.resolve(nodes, world, predicate, path, head) != Some(source)
    {
        return Err(bad("wrong predicate source"));
    }
    aliases.insert(alias, source);
    Ok(())
}

pub(super) fn operand(
    nodes: &[Node],
    expr: &Expr,
    syntax: &Syntax,
    first: Option<&str>,
    aliases: &BTreeMap<&str, usize>,
) -> Result<bool, Error> {
    let Some(&source) = first.and_then(|s| aliases.get(s)) else {
        if expr.projection.is_some()
            || matches!(expr.link, Link::Name(t) if nodes[t].kind == Kind::Target)
        {
            return Err(bad("unbound predicate row"));
        }
        return Ok(false);
    };
    if !matches!(expr.link, Link::Name(t) if t == source)
        || syntax.children.first().and_then(name) != first
        || syntax.children.len() != expr.children.len()
        || match expr.projection {
            None => {
                expr.children.len() != 1
                    || nodes[source].view.is_keyless()
                    || expr.ty.is_some()
                    || !matches!(expr.children[0].link, Link::Structural)
            }
            Some((_, inverse)) => {
                inverse
                    || expr.children.len() < 2
                    || !matches!(syntax.children.last(), Some(part) if part.kind == "postfix_part"
                        && matches!(&part.children[..], [dot, field]
                            if dot.kind == "DOT" && dot.text.as_deref() == Some(".") && name(field).is_some()))
                    || expr.children[1..expr.children.len() - 1]
                        .iter()
                        .any(|hop| !matches!(hop.link, Link::Name(_)))
            }
        }
    {
        return Err(bad("wrong predicate row binding"));
    }
    Ok(true)
}

// A local element has no declaration id. Its structural use must be in
// the condition of the matching binder, never in the collection itself.
pub(super) fn every<'a>(
    nodes: &[Node],
    predicate: usize,
    syntax: &'a Syntax,
    locals: &[&str],
    aliases: &BTreeMap<&str, usize>,
) -> Result<&'a str, Error> {
    let [kw, binder, op, _, block] = syntax.children.as_slice() else {
        return Err(bad("malformed every expression"));
    };
    let local = name(binder).ok_or_else(|| bad("missing every binder"))?;
    if kw.text.as_deref() != Some("every")
        || op.text.as_deref() != Some("in")
        || block.kind != "condition_block"
        || locals.contains(&local)
        || aliases.contains_key(local)
        || nodes[predicate]
            .facts
            .parameters
            .iter()
            .any(|&p| nodes[p].name == local)
    {
        return Err(bad("invalid every binder"));
    }
    Ok(local)
}
