//! Verify lexical provider, field and method as one chain before accepting a call.
use super::*;

fn name(s: &Syntax) -> Option<&str> {
    let [leaf] = s.children.as_slice() else {
        return None;
    };
    leaf.text.as_deref()
}

// Repeated instances share declaration origins. A reference to a locally
// instantiated type must not silently move to a sibling copy of that type.
fn check_type(
    nodes: &[Node],
    worlds: &[Option<usize>],
    index: &SourceIndex<'_>,
    owner: usize,
    target: usize,
) -> Result<(), Error> {
    let scope = nodes[owner]
        .path
        .split_last()
        .ok_or_else(|| bad("missing provider scope"))?
        .1;
    if let Some(local) = index.member(worlds[owner], scope, &nodes[target].name)
        && local != target
        && nodes[local].origin == nodes[target].origin
    {
        return Err(bad("redirected evidence type"));
    }
    Ok(())
}

pub(super) fn validate(
    nodes: &[Node],
    worlds: &[Option<usize>],
    index: &SourceIndex<'_>,
    reader: usize,
    expr: &Expr,
    path: &Syntax,
    view_ref: bool,
    enums: &mut BTreeSet<*const Expr>,
) -> Result<bool, Error> {
    let scope = nodes[reader]
        .path
        .split_last()
        .ok_or_else(|| bad("missing callable scope"))?
        .1;
    let first = path.children.first().and_then(name);
    let lexical = first.and_then(|n| index.member(worlds[reader], scope, n));
    let needs_provider = match nodes[reader].kind {
        Kind::Policy => true,
        Kind::View => view_ref && lexical.is_some_and(|n| matches!(nodes[n].kind, Kind::Policy | Kind::Context)
            || (path.children.len()==1 && matches!(nodes[n].kind, Kind::View | Kind::Source | Kind::Target))
            || matches!(nodes[n].view, View::Field{declared_type} if nodes[declared_type].kind==Kind::Context)),
        Kind::Format => lexical.is_some_and(|n| nodes[n].kind == Kind::Member),
        Kind::Predicate => {
            path.children.len() > 2
                && lexical.is_some_and(|n| matches!(nodes[n].kind, Kind::Member | Kind::Host))
                && !nodes[reader]
                    .facts
                    .parameters
                    .iter()
                    .any(|&p| Some(nodes[p].name.as_str()) == first)
        }
        _ => false,
    };
    if nodes[reader].kind == Kind::Operation
        && path.children.len() == 2
        && path.children[1]
            .children
            .first()
            .and_then(|s| s.text.as_deref())
            == Some("(")
        && lexical.is_some_and(|n| nodes[n].kind == Kind::Predicate)
        && !matches!(expr.link,Link::Call(t,_) if lexical==Some(t))
    {
        return Err(bad("missing authority predicate"));
    }
    if let Link::Call(target, args) = &expr.link
        && nodes[reader].kind == Kind::Operation
        && nodes[*target].kind == Kind::Predicate
        && (lexical != Some(*target)
            || !valid_arguments(nodes, *target, args)
            || !matches_call_path(path, &nodes[*target].name))
    {
        return Err(bad("invalid authority predicate"));
    }
    let callee = match &expr.link {
        Link::Call(method, args)
            if nodes[*method].kind == Kind::Method && nodes[reader].kind == Kind::Predicate =>
        {
            Some((*method, args))
        }
        _ => None,
    };
    if needs_provider && nodes[reader].kind == Kind::Predicate && callee.is_none() {
        return Err(bad("missing evidence method"));
    }
    if needs_provider && callee.is_none() && !matches!(expr.link,Link::Name(n) if lexical==Some(n))
    {
        return Err(bad("missing evidence edge"));
    }
    let slot = if callee.is_some() {
        let Some(Link::Name(slot)) = expr.children.first().map(|e| &e.link) else {
            return Err(bad("missing method receiver"));
        };
        *slot
    } else if let Link::Name(slot) = expr.link {
        match nodes[slot].kind {
            Kind::Policy | Kind::Context | Kind::Member => slot,
            Kind::Host if matches!(nodes[slot].view,View::Field{declared_type} if nodes[declared_type].kind==Kind::Context) => {
                slot
            }
            _ => return Ok(false),
        }
    } else {
        return Ok(false);
    };
    if lexical != Some(slot)
        || !same_owned_component(nodes, worlds, reader, slot)
        || path.children.first().and_then(name) != Some(&nodes[slot].name)
    {
        return Err(bad("wrong evidence provider"));
    }
    let mut ty = match nodes[slot].view {
        View::Field { declared_type } => declared_type,
        _ => slot,
    };
    check_type(nodes, worlds, index, slot, ty)?;
    let mut pos = 1;
    if nodes[ty].kind == Kind::Context && path.children.len() > 1 {
        let part = &path.children[1];
        let [dot, label] = part.children.as_slice() else {
            return Err(bad("expected evidence member"));
        };
        let Some(Link::Name(field)) = expr.children.get(1).map(|e| &e.link) else {
            return Err(bad("missing evidence field"));
        };
        if part.kind != "postfix_part"
            || label.kind != "name"
            || dot.text.as_deref() != Some(".")
            || name(label) != Some(&nodes[*field].name)
            || field_path(nodes, ty, std::slice::from_ref(&nodes[*field].name)) != Some(*field)
        {
            return Err(bad("wrong evidence field"));
        }
        let View::Field { declared_type } = nodes[*field].view else {
            return Err(bad("untyped evidence field"));
        };
        check_type(nodes, worlds, index, ty, declared_type)?;
        ty = declared_type;
        pos += 1;
    }
    if let Some((method, args)) = callee {
        let target = &nodes[method];
        if !matches!(nodes[slot].kind, Kind::Host | Kind::Member)
            || index.member(worlds[reader], &nodes[ty].path, &target.name) != Some(method)
        {
            return Err(bad("unbound signature method"));
        }
        if path.children.len() != pos + 2
            || nodes[ty].kind != Kind::Signature
            || !matches_call_path(path, &target.name)
            || !valid_arguments(nodes, method, args)
            || target.path.len() != nodes[ty].path.len() + 1
            || !target.path.starts_with(&nodes[ty].path)
            || worlds[method] != worlds[ty]
        {
            return Err(bad("wrong signature method"));
        }
        for ((label, indices), &param) in args.iter().zip(&target.facts.parameters) {
            let formal = match label {
                Some(n) => *target
                    .facts
                    .parameters
                    .iter()
                    .find(|&&p| nodes[p].name == *n)
                    .ok_or_else(|| bad("unknown method label"))?,
                None => param,
            };
            let expected = nodes[formal]
                .facts
                .base
                .ok_or_else(|| bad("missing method parameter type"))?;
            check_type(nodes, worlds, index, ty, expected)?;
            if nodes[expected].kind != Kind::Enum || worlds[expected] != worlds[method] {
                return Err(bad("wrong evidence argument type"));
            }
            let mut e = expr;
            let mut s = path;
            for &i in indices {
                e = e
                    .children
                    .get(i)
                    .ok_or_else(|| bad("missing method argument"))?;
                s = s
                    .children
                    .iter()
                    .filter(|c| c.text.is_none())
                    .nth(i)
                    .ok_or_else(|| bad("missing method argument syntax"))?;
            }
            while s.kind != "path" && e.children.len() == 1 {
                e = &e.children[0];
                s = s
                    .children
                    .iter()
                    .find(|c| c.text.is_none())
                    .ok_or_else(|| bad("missing enum argument"))?;
            }
            let Link::Name(variant) = e.link else {
                return Err(bad("missing method enum value"));
            };
            if e.ty != Some(expected)
                || !nodes[expected].facts.variants.contains(&variant)
                || !matches!(s.children.as_slice(), [n] if name(n)==Some(&nodes[variant].name))
            {
                return Err(bad("wrong method enum value"));
            }
            enums.insert(std::ptr::from_ref(e));
        }
    } else if (nodes[reader].kind == Kind::Policy
        && (pos != 2 || nodes[ty].kind != Kind::BuiltinType || nodes[ty].name != "Boolean"))
        || path.children.len() != pos
        || (nodes[slot].kind != Kind::Policy && expr.ty != Some(ty))
    {
        return Err(bad("invalid evidence read"));
    }
    Ok(true)
}
