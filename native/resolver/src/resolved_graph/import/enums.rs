//! Enum membership is a nominal edge, independent of record fields.
use super::*;

pub(super) fn owners(
    nodes: &[Node],
    worlds: &[Option<usize>],
) -> Result<BTreeMap<usize, usize>, Error> {
    let mut owners = BTreeMap::new();
    for (index, node) in nodes.iter().enumerate() {
        if node.kind != Kind::Enum {
            continue;
        }
        if worlds[index].is_none()
            || node.facts.variants.is_empty()
            || !node.context.arguments.is_empty()
            || !node.facts.requirements.is_empty()
        {
            return Err(bad("missing selected enum or variants"));
        }
        let origin = node
            .origin
            .as_ref()
            .ok_or_else(|| bad("missing enum source"))?;
        let mut previous = (origin.line, origin.column);
        let mut names = BTreeSet::new();
        for &id in &node.facts.variants {
            let variant = &nodes[id];
            let source = variant
                .origin
                .as_ref()
                .ok_or_else(|| bad("missing variant source"))?;
            let start = (source.line, source.column);
            if owners.insert(id, index).is_some()
                || !names.insert(&variant.name)
                || variant.path.len() != node.path.len() + 1
                || !variant.path.starts_with(&node.path)
                || !same_bindings(&variant.context, &node.context)
                || !variant.context.arguments.is_empty()
                || !variant.facts.requirements.is_empty()
                || !variant.facts.scopes.is_empty()
                || origin.file != source.file
                || previous >= start
                || origin
                    .end_line
                    .zip(origin.end_column)
                    .is_some_and(|end| start >= end)
            {
                return Err(bad("invalid or unordered enum variant"));
            }
            previous = start;
        }
    }
    if nodes
        .iter()
        .enumerate()
        .any(|(i, n)| n.kind == Kind::EnumVariant && !owners.contains_key(&i))
    {
        return Err(bad("unowned enum variant"));
    }
    Ok(owners)
}

pub(super) fn validate(
    nodes: &[Node],
    owners: &BTreeMap<usize, usize>,
    sources: &SourceIndex<'_>,
    world: Option<usize>,
    reader: usize,
    expr: &Expr,
    path: &Syntax,
) -> Result<(), Error> {
    let variant = match expr.link {
        Link::Name(target) if nodes[target].kind == Kind::EnumVariant => Some(target),
        _ => None,
    };
    let guard = matches!(nodes[reader].kind, Kind::Type | Kind::Intent);
    if variant.is_none() && !matches!(nodes[reader].kind, Kind::Operation | Kind::Query) && !guard {
        return Ok(());
    }
    let resolved = || {
        let (suffix, prefix) = path.children.split_last()?;
        let [dot, member] = suffix.children.as_slice() else {
            return None;
        };
        if suffix.kind != "postfix_part"
            || dot.text.as_deref() != Some(".")
            || member.kind != "name"
            || member.children.len() != 1
        {
            return None;
        }
        let first = prefix.first()?.children.first()?.text.as_deref()?;
        if nodes[reader]
            .facts
            .parameters
            .iter()
            .any(|&p| nodes[p].name == first)
        {
            return None;
        }
        let ty = sources.resolve_parts(nodes, world, reader, path, prefix, None)?;
        (nodes[ty].kind == Kind::Enum).then_some((ty, member.children.first()?.text.as_deref()?))
    };
    match (variant, resolved()) {
        (None, None) => Ok(()),
        (Some(id), Some((ty, name)))
            if owners.get(&id) == Some(&ty)
                && nodes[id].name == name
                && expr.ty == Some(ty)
                && (matches!(nodes[reader].kind, Kind::Operation | Kind::Query)
                    || (guard && nodes[ty].facts.variants.len() == 1))
                && expr
                    .children
                    .iter()
                    .all(|part| matches!(part.link, Link::Structural) && part.ty.is_none()) =>
        {
            Ok(())
        }
        _ => Err(bad("missing or mismatched enum variant binding")),
    }
}
