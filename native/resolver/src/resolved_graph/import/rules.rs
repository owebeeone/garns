use super::*;

// A rule is owned by the record occurrence, including its component bindings.
pub(in crate::resolved_graph) fn record_rule(
    nodes: &[Node],
    record: usize,
    tree: &Expression,
) -> bool {
    let Some(owner) = &nodes[record].origin else {
        return false;
    };
    let site = &tree.syntax.origin;
    let Some(end) = site.end_line.zip(site.end_column) else {
        return false;
    };
    if site.file != owner.file
        || (site.line, site.column) <= (owner.line, owner.column)
        || end < (site.line, site.column)
        || owner
            .end_line
            .zip(owner.end_column)
            .is_none_or(|limit| end > limit)
    {
        return false;
    }
    let parts = tree.syntax.children.as_slice();
    let parts = if parts.first().is_some_and(|s| s.kind == "KW_FINAL") {
        &parts[1..]
    } else {
        parts
    };
    if tree.syntax.kind != "rule_decl"
        || !matches!(parts, [kw, body] if kw.text.as_deref() == Some("rule") && body.kind == "condition_block"
            && body.children.iter().any(|s| s.text.is_none()))
            && !matches!(parts, [kw, colon, body] if kw.text.as_deref() == Some("rule")
            && colon.text.as_deref() == Some(":") && matches!(body.kind.as_str(), "boolean_sequence" | "conditional"))
    {
        return false;
    }
    let mut todo = vec![(&tree.root, &tree.syntax, Vec::<&str>::new())];
    while let Some((expr, syntax, scope)) = todo.pop() {
        if matches!(
            syntax.kind.as_str(),
            "rule_decl"
                | "condition_block"
                | "boolean_sequence"
                | "comparison"
                | "not_expr"
                | "exists_expr"
                | "boolean_operator"
                | "supports_expr"
                | "every_expr"
                | "true"
                | "false"
        ) && expr.ty.is_some_and(|ty| !boolean_guard(nodes, ty))
        {
            return false;
        }
        if syntax.kind == "path" {
            let Some(name) = syntax
                .children
                .first()
                .and_then(|s| s.children.first())
                .and_then(|s| s.text.as_ref())
            else {
                return false;
            };
            match &expr.link {
                Link::Structural
                    if syntax.children.len() == 1 && scope.contains(&name.as_str()) => {}
                Link::Name(field)
                    if syntax.children.len() == 1
                        && field_path(nodes, record, std::slice::from_ref(name))
                            == Some(*field)
                        && matches!(nodes[*field].view, View::Field { declared_type } if expr.ty == Some(declared_type)) =>
                    {}
                Link::Call(target, args)
                    if syntax.children.len() == 2
                        && syntax.children[1]
                            .children
                            .first()
                            .and_then(|s| s.text.as_deref())
                            == Some("(")
                        && nodes[*target].name == *name
                        && (nodes[*target].kind == Kind::BuiltinFunction
                            || (valid_host_arguments(nodes, *target, args)
                                && nodes[*target].context.identity_owner
                                    == nodes[record].context.identity_owner)) => {}
                _ => return false,
            }
        } else if matches!(expr.link, Link::Name(_) | Link::Call(..)) {
            return false;
        }
        let binder = if syntax.kind == "every_expr" {
            let [kw, name, op, _, body] = syntax.children.as_slice() else {
                return false;
            };
            let Some(local) = name
                .children
                .first()
                .and_then(|token| token.text.as_deref())
            else {
                return false;
            };
            if kw.text.as_deref() != Some("every")
                || op.text.as_deref() != Some("in")
                || name.kind != "name"
                || body.kind != "condition_block"
                || scope.contains(&local)
                || field_path(nodes, record, &[local.to_owned()]).is_some()
            {
                return false;
            }
            Some(local)
        } else {
            None
        };
        for (part, at) in expr
            .children
            .iter()
            .zip(syntax.children.iter().filter(|s| s.text.is_none()))
        {
            let mut nested = scope.clone();
            if at.kind == "condition_block"
                && let Some(local) = binder
            {
                nested.push(local);
            }
            todo.push((part, at, nested));
        }
    }
    true
}
