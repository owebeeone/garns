//! A keyless operation names a resource, never a per-occurrence identity.
//! Reuse the checked source bindings to verify the concrete component.
use super::*;

#[derive(Default)]
pub(super) struct Writes {
    targets: BTreeSet<*const Expr>,
    fields: BTreeSet<*const Expr>,
}

// Mirror the resolver's single-operand unwrapping, checking the actual
// parentheses and structural links before descending through each group.
fn filtered_target<'a>(
    mut expr: &'a Expr,
    mut syntax: &'a Syntax,
) -> Result<(&'a Expr, &'a Syntax), Error> {
    while syntax.kind != "path" {
        if !matches!(expr.link, Link::Structural) || expr.ty.is_some() {
            return Err(bad("unexpected keyless target wrapper"));
        }
        let [child] = expr.children.as_slice() else {
            return Err(bad("expected a single keyless target"));
        };
        syntax = match (syntax.kind.as_str(), syntax.children.as_slice()) {
            ("boolean_sequence", [inner]) => inner,
            ("grouped", [open, inner, close])
                if open.kind == "LPAR"
                    && open.text.as_deref() == Some("(")
                    && close.kind == "RPAR"
                    && close.text.as_deref() == Some(")")
                    && inner.kind == "boolean_sequence" =>
            {
                inner
            }
            _ => return Err(bad("invalid keyless target group")),
        };
        expr = child;
    }
    Ok((expr, syntax))
}

impl Writes {
    pub(super) fn target(&self, expr: &Expr) -> bool {
        self.targets.contains(&std::ptr::from_ref(expr))
    }

    pub(super) fn field(&self, expr: &Expr) -> bool {
        self.fields.contains(&std::ptr::from_ref(expr))
    }

    pub(super) fn block(
        &mut self,
        nodes: &[Node],
        index: &SourceIndex<'_>,
        world: Option<usize>,
        operation: usize,
        expr: &Expr,
        syntax: &Syntax,
    ) -> Result<(), Error> {
        for (effect, site) in expr
            .children
            .iter()
            .zip(syntax.children.iter().filter(|s| s.text.is_none()))
        {
            // Never give a let-bound construction the capability to return an identity.
            let (target, path, body, filter) = match (
                site.kind.as_str(),
                site.children.as_slice(),
                effect.children.as_slice(),
            ) {
                ("new_effect", [keyword, ty, body], [head, _])
                    if keyword.kind == "KW_NEW"
                        && keyword.text.as_deref() == Some("new")
                        && ty.kind == "type_ref"
                        && ty.children.len() == 1
                        && head.children.len() == 1 =>
                {
                    (&head.children[0], &ty.children[0], Some(body), None)
                }
                (action, [keyword, list, guard, condition, rest @ ..], [head, test, ..])
                    if matches!(
                        (action, keyword.kind.as_str(), keyword.text.as_deref(), rest),
                        ("set_effect", "KW_SET", Some("set"), [_])
                            | ("remove_effect", "KW_REMOVE", Some("remove"), [])
                    ) && guard.kind == "KW_WHERE"
                        && guard.text.as_deref() == Some("where")
                        && list.kind == "expr_list"
                        && list.children.len() == 1
                        && list.children[0].kind == "boolean_sequence"
                        && head.children.len() == 1 =>
                {
                    let (target, path) = filtered_target(&head.children[0], &list.children[0])?;
                    (target, path, rest.first(), Some((test, condition)))
                }
                _ => continue,
            };
            let selected = match target.link {
                Link::Name(resource) => Some(resource),
                _ => None,
            };
            let marked = target
                .children
                .iter()
                .any(|child| matches!(child.link, Link::Name(_)));
            // A structural child is normal on a keyed constructor. A stripped
            // owner and redirected parent must not turn a keyless append into one.
            if !marked && filter.is_none() && !selected.is_some_and(|i| nodes[i].view.is_keyless())
            {
                if index
                    .resolve_path(nodes, world, operation, path, None)
                    .is_some_and(|i| nodes[i].view.is_keyless())
                {
                    return Err(bad("missing keyless append owner"));
                }
                continue;
            }
            let resource = selected
                .filter(|&i| nodes[i].view.is_keyless())
                .ok_or_else(|| bad("missing or redirected keyless operation target"))?;
            if path.kind != "path"
                || target.ty.is_some()
                || effect.ty.is_some()
                || body.is_some_and(|b| b.kind != "object_literal")
                || index.resolve(nodes, world, operation, path, target) != Some(resource)
            {
                return Err(bad("invalid keyless operation target"));
            }
            self.targets.insert(std::ptr::from_ref(target));
            if let Some((test, condition)) = filter {
                if condition.kind != "boolean_sequence"
                    || test.children.is_empty()
                    || !test.ty.is_some_and(|ty| {
                        nodes[ty].kind == Kind::BuiltinType && nodes[ty].name == "Boolean"
                    })
                {
                    return Err(bad("missing keyless update condition"));
                }
                let mut todo = vec![(test, condition)];
                while let Some((part, at)) = todo.pop() {
                    if at.kind == "path"
                        && at
                            .children
                            .first()
                            .and_then(|s| s.children.first())
                            .and_then(|s| s.text.as_deref())
                            == Some("row")
                    {
                        if part.projection != Some((resource, false))
                            || !matches!(&at.children[..], [root, suffix] if root.kind == "name"
                                && suffix.kind == "postfix_part"
                                && matches!(&suffix.children[..], [dot, name] if dot.kind == "DOT"
                                    && dot.text.as_deref() == Some(".") && name.kind == "name"))
                            || part.children.len() != 2
                            || !matches!(part.link,Link::Name(id) if id == resource)
                        {
                            return Err(bad("invalid keyless filter field"));
                        }
                        self.fields.insert(std::ptr::from_ref(part));
                    }
                    todo.extend(
                        part.children
                            .iter()
                            .zip(at.children.iter().filter(|s| s.text.is_none())),
                    );
                }
            }
        }
        Ok(())
    }
}
