//! Validate operation-local identities in lexical order, independently of
//! the producer's retained resolution facts.
use super::*;

fn parts<'a>(e: &'a Expr, s: &'a Syntax) -> impl Iterator<Item = (&'a Expr, &'a Syntax)> {
    e.children
        .iter()
        .zip(s.children.iter().filter(|c| c.text.is_none()))
}
fn name(s: &Syntax) -> Option<&str> {
    match s.children.as_slice() {
        [token] if s.kind == "name" => token.text.as_deref(),
        _ => None,
    }
}
fn identity(nodes: &[Node], e: &Expr, resource: usize) -> bool {
    matches!(e.link,Link::Name(t) if t==resource)
        && e.ty.is_some_and(|ty| {
            nodes[ty].kind == Kind::BuiltinType
                && nodes[ty].name == "identity"
                && nodes[ty].context.arguments == [Target::Declaration(resource)]
        })
}

fn assignment_path(binding: &Syntax) -> Option<Vec<String>> {
    let head = binding.children.first()?;
    let path = head.children.first()?;
    if head.kind != "binding_head" || path.kind != "path" {
        return None;
    }
    let (first, rest) = path.children.split_first()?;
    let mut fields = vec![name(first)?.to_owned()];
    for step in rest {
        let [dot, field] = step.children.as_slice() else {
            return None;
        };
        if step.kind != "postfix_part" || dot.text.as_deref() != Some(".") {
            return None;
        }
        fields.push(name(field)?.to_owned());
    }
    Some(fields)
}

fn check_variant(nodes: &[Node], mut value: &Expr, field: Option<usize>) -> Result<(), Error> {
    while let [inner] = value.children.as_slice() {
        if !matches!(value.link, Link::Structural) {
            break;
        }
        value = inner;
    }
    if !matches!(value.link, Link::Name(v) if nodes[v].kind==Kind::EnumVariant)
        || !value
            .children
            .first()
            .is_some_and(|head| matches!(head.link,Link::Name(m) if nodes[m].kind==Kind::Module))
    {
        return Ok(());
    }
    let Some(View::Field { declared_type }) = field.map(|i| &nodes[i].view) else {
        return Err(bad("missing enum assignment destination"));
    };
    let mut ty = *declared_type;
    for _ in 0..nodes.len() {
        if Some(ty) == value.ty {
            return Ok(());
        }
        match (
            &nodes[ty].view,
            nodes[ty].kind,
            nodes[ty].context.arguments.as_slice(),
        ) {
            (View::Alias { target }, _, _) => ty = *target,
            (_, Kind::BuiltinType, [Target::Declaration(inner)])
                if nodes[ty].name == "optional" =>
            {
                ty = *inner
            }
            (_, Kind::Type | Kind::ValueType, _) if let Some(base) = nodes[ty].facts.base => {
                ty = base
            }
            _ => break,
        }
    }
    Err(bad("wrong enum assignment destination"))
}

pub(super) fn validate(
    nodes: &[Node],
    index: &SourceIndex<'_>,
    world: Option<usize>,
    op: usize,
    tree: &Expression,
) -> Result<BTreeSet<*const Expr>, Error> {
    let mut labels = BTreeSet::new();
    let mut todo = vec![(&tree.root, &tree.syntax, BTreeMap::new(), false, None)];
    while let Some((e, s, mut scope, mut effects, mut destination)) = todo.pop() {
        if s.kind == "operation_section" {
            effects = s.children.first().is_some_and(|k| k.kind == "KW_EFFECTS");
        }
        if s.kind == "effects_block" {
            for (stmt, site) in parts(e, s) {
                if site.kind == "let_effect" && site.children.iter().any(|p| p.kind == "new_effect")
                {
                    let [label, insert] = stmt.children.as_slice() else {
                        return Err(bad("invalid inserted binding"));
                    };
                    let [keyword, id, equals, new] = site.children.as_slice() else {
                        return Err(bad("invalid inserted syntax"));
                    };
                    let local = name(id).ok_or_else(|| bad("missing inserted name"))?;
                    let (target, path) = constructor(insert, new)?;
                    if !effects
                        || keyword.text.as_deref() != Some("let")
                        || equals.text.as_deref() != Some("=")
                        || new.kind != "new_effect"
                        || index.resolve_path(nodes, world, op, path, None) != Some(target)
                        || nodes[target].kind != Kind::Target
                        || nodes[target].view.is_keyless()
                        || !identity(nodes, label, target)
                        || nodes[op]
                            .facts
                            .parameters
                            .iter()
                            .any(|&p| nodes[p].name == local)
                        || nodes[op]
                            .path
                            .split_last()
                            .is_some_and(|(_, prefix)| index.member(world, prefix, local).is_some())
                        || scope.contains_key(local)
                    {
                        return Err(bad("invalid inserted resource binding"));
                    }
                    labels.insert(std::ptr::from_ref(label));
                    todo.push((insert, new, scope.clone(), effects, None));
                    scope.insert(local, target);
                } else {
                    todo.push((stmt, site, scope.clone(), effects, None));
                }
            }
            continue;
        }
        if s.kind == "set_effect"
            && let [targets, patch] = e.children.as_slice()
            && s.children
                .last()
                .is_some_and(|c| c.kind == "object_literal")
        {
            let mut path = targets;
            while let [inner] = path.children.as_slice()
                && matches!(path.link, Link::Structural)
            {
                path = inner;
            }
            if let Link::Name(parameter) = path.link
                && nodes[parameter].kind == Kind::Parameter
                && let Some(ty) = nodes[parameter].facts.base
                && let [Target::Declaration(row)] = nodes[ty].context.arguments.as_slice()
            {
                destination = Some(*row);
            }
            if path.children.len() == 1 && destination.is_none() {
                for binding in &patch.children {
                    if let [_, value] = binding.children.as_slice() {
                        check_variant(nodes, value, None)?;
                    }
                }
            }
            if let [_, field] = path.children.as_slice() {
                let Link::Name(member) = field.link else {
                    return Err(bad("missing related update member"));
                };
                let target = nodes[member]
                    .facts
                    .relationship
                    .as_ref()
                    .filter(|r| !r.optional)
                    .ok_or_else(|| bad("expected required update relationship"))?
                    .target;
                if !matches!(path.projection, Some((_, false)))
                    || nodes[target].kind != Kind::Target
                    || nodes[target].view.is_keyless()
                    || patch.ty.is_some()
                {
                    return Err(bad("invalid related update target"));
                }
                destination = Some(target);
                let mut assigned: Vec<Vec<String>> = Vec::new();
                for (_, binding) in parts(patch, s.children.last().unwrap()) {
                    let fields =
                        assignment_path(binding).ok_or_else(|| bad("invalid update assignment"))?;
                    if field_path(nodes, target, &fields).is_none()
                        || assigned
                            .iter()
                            .any(|p| p.starts_with(&fields) || fields.starts_with(p))
                    {
                        return Err(bad("invalid related update field"));
                    }
                    assigned.push(fields);
                }
            }
        }
        if s.kind == "binding_head" {
            continue;
        }
        if s.kind == "new_effect" {
            destination = if let Ok((resource, path)) = constructor(e, s) {
                if !scope.is_empty()
                    && index.resolve_path(nodes, world, op, path, None) != Some(resource)
                {
                    return Err(bad("redirected constructor destination"));
                }
                Some(resource)
            } else {
                None
            };
        }
        if s.kind == "binding" {
            let field = destination.and_then(|row| field_path(nodes, row, &assignment_path(s)?));
            if let [_, value] = e.children.as_slice()
                && destination.is_some()
            {
                check_variant(nodes, value, field)?;
            }
            destination = field
                .and_then(|member| nodes[member].facts.relationship.as_ref().map(|r| r.target));
        }
        if s.kind == "path"
            && let [id] = s.children.as_slice()
            && let Some(target) = name(id).and_then(|n| scope.get(n)).copied()
        {
            let [label] = e.children.as_slice() else {
                return Err(bad("invalid inserted identity use"));
            };
            if !identity(nodes, e, target)
                || !identity(nodes, label, target)
                || destination != Some(target)
            {
                return Err(bad("wrong inserted identity"));
            }
            labels.insert(std::ptr::from_ref(label));
        }
        for (child, site) in parts(e, s) {
            todo.push((child, site, scope.clone(), effects, destination));
        }
    }
    Ok(labels)
}
fn constructor<'a>(e: &Expr, s: &'a Syntax) -> Result<(usize, &'a Syntax), Error> {
    if let [ty, body] = e.children.as_slice()
        && let [head] = ty.children.as_slice()
        && let [kw, reference, object] = s.children.as_slice()
        && let [path] = reference.children.as_slice()
        && kw.text.as_deref() == Some("new")
        && reference.kind == "type_ref"
        && path.kind == "path"
        && object.kind == "object_literal"
        && body.ty.is_none()
        && let Link::Name(t) = head.link
    {
        return Ok((t, path));
    }
    Err(bad("expected a bound resource constructor"))
}
