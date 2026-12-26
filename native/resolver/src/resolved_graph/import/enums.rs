//! Enum membership is a nominal edge, independent of record fields.
use super::*;

pub(super) fn owners(
    nodes: &[Node],
    worlds: &[Option<usize>],
) -> Result<BTreeMap<usize, usize>, Error> {
    let mut owners = BTreeMap::new();
    let modules = static_modules(nodes, worlds);
    let mut shared = BTreeSet::new();
    for (index, node) in nodes.iter().enumerate() {
        if node.kind != Kind::Enum {
            continue;
        }
        if worlds[index].is_none() {
            let (_, path) = node
                .path
                .split_last()
                .ok_or_else(|| bad("missing enum path"))?;
            let origin = node
                .origin
                .as_ref()
                .ok_or_else(|| bad("missing enum source"))?;
            if !modules
                .get(&(path, &origin.file))
                .is_some_and(|m| record_rows::contains(m, node))
                || !shared.insert((&node.path, &origin.file))
                || !node.context.bindings.is_empty()
            {
                return Err(bad("invalid static enum owner"));
            }
        }
        if node.facts.variants.is_empty()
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
        let ty = if let Link::Name(module) = expr.children.first()?.link {
            let owner = &nodes[module];
            if owner.kind != Kind::Module
                || prefix.len() < 2
                || expr.children.len() != path.children.len()
            {
                return None;
            }
            let mut names = vec![first];
            for part in &prefix[1..] {
                let [dot, label] = part.children.as_slice() else {
                    return None;
                };
                if part.kind != "postfix_part"
                    || dot.text.as_deref() != Some(".")
                    || label.kind != "name"
                {
                    return None;
                }
                names.push(label.children.first()?.text.as_deref()?);
            }
            // A selected import can rename the first segment. A package
            // qualifier adds one segment before the full module path.
            let name = names.pop()?;
            if !(names == owner.path
                || names[1..] == owner.path
                || (names.len() == 1
                    && owner.path.len() == 1
                    && owner.origin.as_ref()?.file != path.origin.file))
            {
                return None;
            }
            let mut key = owner.path.clone();
            key.push(name.to_owned());
            let ty = *sources
                .static_enums
                .get(&(key.as_slice(), owner.origin.as_ref()?.file.as_str()))?;
            if !record_rows::contains(owner, &nodes[ty]) {
                return None;
            }
            ty
        } else {
            sources.resolve_parts(nodes, world, reader, path, prefix, None)?
        };
        (nodes[ty].kind == Kind::Enum).then_some((ty, member.children.first()?.text.as_deref()?))
    };
    // Losing both the provider and the variant must not turn a qualified
    // enum value into untyped syntax. An alias can change the module prefix,
    // but the final type and member are still present. Never infer an owner
    // from this pair. Valid uses must carry the actual definition edge.
    if matches!(expr.link, Link::Structural)
        && let [_, .., ty, member] = path.children.as_slice()
        && path.children[1..].iter().all(|part| {
            part.kind == "postfix_part"
                && matches!(&part.children[..], [dot, label]
                if dot.text.as_deref() == Some(".") && label.kind == "name")
        })
        && let Some(ty) = ty.children[1]
            .children
            .first()
            .and_then(|t| t.text.as_deref())
        && let Some(member) = member.children[1]
            .children
            .first()
            .and_then(|t| t.text.as_deref())
        && sources.static_variants.contains(&(ty, member))
    {
        return Err(bad("missing shared enum evidence"));
    }
    match (variant, resolved()) {
        (None, None) => Ok(()),
        (Some(id), Some((ty, name)))
            if owners.get(&id) == Some(&ty)
                && nodes[id].name == name
                && expr.ty == Some(ty)
                && (matches!(nodes[reader].kind, Kind::Operation | Kind::Query)
                    || (guard && nodes[ty].facts.variants.len() == 1))
                && expr.children.iter().enumerate().all(|(i, part)| {
                    (matches!(part.link, Link::Structural)
                        || i == 0
                            && matches!(part.link, Link::Name(t) if nodes[t].kind==Kind::Module))
                        && part.ty.is_none()
                }) =>
        {
            Ok(())
        }
        _ => Err(bad("missing or mismatched enum variant binding")),
    }
}
