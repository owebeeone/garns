//! Bind the additional selected bodies against their concrete component.
//! Import recomputes the expected edges from syntax and the world inventory.
use super::json_profile::bad;
use super::*;
use std::collections::{BTreeMap, BTreeSet};

fn parts(s: &Syntax) -> impl Iterator<Item = &Syntax> {
    s.children.iter().filter(|c| c.text.is_none())
}
fn child<'a>(s: &'a Syntax, kind: &str) -> Option<&'a Syntax> {
    parts(s).find(|c| c.kind == kind)
}
fn words(s: &Syntax) -> Vec<&str> {
    let mut todo = vec![s];
    let mut result = vec![];
    while let Some(n) = todo.pop() {
        if let Some(t) = n.text.as_deref() {
            result.push(t)
        } else {
            todo.extend(n.children.iter().rev())
        }
    }
    result
}
fn leaves<'a>(s: &'a Syntax, kind: &str) -> Vec<&'a Syntax> {
    let mut todo = vec![s];
    let mut result = vec![];
    while let Some(n) = todo.pop() {
        if n.kind == kind {
            result.push(n)
        } else {
            todo.extend(n.children.iter().rev())
        }
    }
    result
}
fn atom(s: &Syntax) -> Result<&str, Error> {
    match words(s).as_slice() {
        [name] => Ok(name),
        _ => Err(bad("expected single label")),
    }
}
fn field(nodes: &[Node], row: usize, name: &str) -> Result<usize, Error> {
    field_path(nodes, row, &[name.to_owned()]).ok_or_else(|| bad("missing selected field"))
}
pub(super) fn catalogue(s: &Syntax) -> bool {
    let mut seen = BTreeSet::new();
    let Some(label) = child(s, "name") else {
        return false;
    };
    if atom(label).is_err() || parts(s).count() != 5 {
        return false;
    }
    for p in parts(s).skip(1) {
        let w = words(p);
        if p.kind != "catalogue_property"
            || !matches!(
                w.as_slice(),
                ["domain", "(", _, ")"]
                    | ["value", "row"]
                    | ["membership", "all"]
                    | ["cardinality", "partial_function"]
            )
            || !seen.insert(w[0])
        {
            return false;
        }
    }
    true
}

#[derive(Default)]
pub(super) struct Edges {
    names: BTreeMap<*const Syntax, usize>,
    labels: BTreeSet<*const Syntax>,
}
impl Edges {
    fn bind(&mut self, s: &Syntax, id: usize) {
        self.names.insert(s, id);
    }
    pub(super) fn special(&self, s: &Syntax) -> bool {
        self.names.contains_key(&std::ptr::from_ref(s))
            || self.labels.contains(&std::ptr::from_ref(s))
    }
    pub(super) fn link(&self, s: &Syntax) -> Option<Link> {
        let key = std::ptr::from_ref(s);
        if let Some(&target) = self.names.get(&key) {
            return Some(Link::Name(target));
        }
        self.labels.contains(&key).then_some(Link::Structural)
    }
    // Bound variables, assignment labels and workflow-local results carry
    // no declaration identity. Keep checked edges and builtin calls distinct.
    fn lexical_paths(&mut self, site: &Syntax) {
        let mut todo = vec![site];
        while let Some(n) = todo.pop() {
            if matches!(n.kind.as_str(), "path" | "callable_path")
                && !parts(n).any(|p| {
                    p.kind == "postfix_part"
                        && p.children.first().and_then(|c| c.text.as_deref()) == Some("(")
                })
            {
                self.labels.insert(n);
            }
            todo.extend(parts(n));
        }
    }
    pub(super) fn check(&self, s: &Syntax, e: &Expr) -> Result<(), Error> {
        // These uses carry only a local label or an exact declaration edge.
        // Publication emits no independently overridable expression type.
        if self.special(s) && e.ty.is_some() {
            return Err(bad("unexpected type on selected reference"));
        }
        if let Some(&t) = self.names.get(&std::ptr::from_ref(s)) {
            if !matches!(e.link,Link::Name(n) if n==t) || e.projection.is_some() {
                return Err(bad("redirected selected reference"));
            }
        } else if self.labels.contains(&std::ptr::from_ref(s))
            && !matches!(e.link, Link::Structural)
        {
            return Err(bad("redirected local label"));
        }
        Ok(())
    }
}

pub(super) fn bindings(
    nodes: &[Node],
    id: usize,
    s: &Syntax,
    lookup: impl Fn(&str) -> Option<usize>,
) -> Result<Edges, Error> {
    let node = &nodes[id];
    let mut out = Edges::default();
    let member = |name: &str, kinds: &[Kind]| {
        lookup(name)
            .filter(|&k| kinds.contains(&nodes[k].kind) && !nodes[k].view.is_keyless())
            .ok_or_else(|| bad(format!("missing selected member {name}")))
    };
    match node.kind {
        Kind::Intent | Kind::Type => {
            let mut todo = vec![(s, Vec::new())];
            while let Some((site, locals)) = todo.pop() {
                if site.kind == "path" && atom(site).is_ok_and(|name| locals.contains(&name)) {
                    out.labels.insert(site);
                }
                for part in parts(site) {
                    let mut nested = locals.clone();
                    if site.kind == "every_expr" && part.kind == "condition_block" {
                        nested.push(atom(
                            child(site, "name").ok_or_else(|| bad("missing validation binder"))?,
                        )?);
                    }
                    todo.push((part, nested));
                }
            }
        }
        Kind::Query => {
            let Some(block) = child(s, "query_block") else {
                return Ok(out);
            };
            if let Some(union) = child(block, "query_union") {
                let mut common = None;
                for arm in parts(union) {
                    let source = child(arm, "boolean_sequence")
                        .ok_or_else(|| bad("missing union source"))?;
                    let projections =
                        child(arm, "projections").ok_or_else(|| bad("missing union labels"))?;
                    let mut names = BTreeSet::new();
                    for item in parts(projections) {
                        let label =
                            child(item, "path").ok_or_else(|| bad("missing projection label"))?;
                        if !names.insert(atom(label)?) {
                            return Err(bad("duplicate union label"));
                        }
                    }
                    let shape = (words(source), names);
                    if !shape.1.contains("row") || common.as_ref().is_some_and(|c| c != &shape) {
                        return Err(bad("union rows disagree"));
                    }
                    common = Some(shape);
                }
                let (_, labels) = common.ok_or_else(|| bad("empty union"))?;
                let order = child(block, "ordering").ok_or_else(|| bad("missing union order"))?;
                for item in parts(order) {
                    let name = atom(item)?;
                    if name != "identity" && !labels.contains(name) {
                        return Err(bad("unknown union ordering label"));
                    }
                    for path in leaves(item, "path") {
                        out.labels.insert(path);
                    }
                }
            }
            if let Some(selection) = child(block, "query_selection")
                && selection
                    .children
                    .iter()
                    .any(|n| n.text.as_deref() == Some("with"))
            {
                let source = child(selection, "boolean_sequence")
                    .and_then(|b| child(b, "path"))
                    .ok_or_else(|| bad("missing context selection"))?;
                let names = words(source);
                let [root, ".", name] = names.as_slice() else {
                    return Err(bad("invalid context projection"));
                };
                let context = member(root, &[Kind::Context])?;
                let slot = field(nodes, context, name)?;
                let row = nodes[slot]
                    .facts
                    .relationship
                    .as_ref()
                    .ok_or_else(|| bad("missing context relationship"))?
                    .target;
                let [head, tail] = source.children.as_slice() else {
                    return Err(bad("malformed context receiver"));
                };
                out.bind(head, context);
                out.bind(tail, slot);
                out.bind(source, row);
                let fields = child(selection, "projections")
                    .ok_or_else(|| bad("missing context projections"))?;
                for item in parts(fields) {
                    let path = child(item, "path").ok_or_else(|| bad("missing projected field"))?;
                    out.bind(path, field(nodes, row, atom(item)?)?);
                }
            }
        }
        Kind::Predicate => {
            for path in leaves(s, "path") {
                let [root, cat, index, tail] = path.children.as_slice() else {
                    continue;
                };
                if child(index, "bracket_arguments").is_none() {
                    continue;
                }
                let name = atom(root)?;
                if node.facts.parameters.iter().any(|&p| nodes[p].name == name) {
                    continue;
                }
                let Some(resource) = lookup(name).filter(|&i| nodes[i].kind == Kind::Target) else {
                    continue;
                };
                let View::Resource { constraints, .. } = &nodes[resource].view else {
                    return Err(bad("missing catalogue owner"));
                };
                let label = atom(child(cat, "name").ok_or_else(|| bad("missing catalogue name"))?)?;
                if !constraints.iter().any(|c| {
                    c.kind == "catalogue_decl"
                        && child(c, "name").and_then(|n| atom(n).ok()) == Some(label)
                }) {
                    return Err(bad("unknown catalogue"));
                }
                field(
                    nodes,
                    resource,
                    atom(child(tail, "name").ok_or_else(|| bad("missing catalogue field"))?)?,
                )?;
                out.bind(path, resource);
            }
        }
        Kind::Coordination if s.kind == "coordination_decl" => {
            out.lexical_paths(s);
            if child(s, "name").and_then(|v| atom(v).ok()) != Some(&node.name)
                || parts(s)
                    .filter(|p| p.kind == "coordination_property")
                    .count()
                    != 2
                || child(s, "queue_transition").is_none()
            {
                return Err(bad("invalid coordination declaration"));
            }
            let path = child(s, "path").ok_or_else(|| bad("missing coordination resource"))?;
            let target = member(atom(path)?, &[Kind::Target])?;
            out.bind(path, target);
            for prop in parts(s).filter(|n| n.kind == "coordination_property") {
                for p in leaves(
                    child(prop, "path_list").ok_or_else(|| bad("missing coordination keys"))?,
                    "path",
                ) {
                    out.bind(p, field(nodes, target, atom(p)?)?)
                }
            }
        }
        Kind::Workflow if s.kind == "workflow_decl" => {
            out.lexical_paths(s);
            // The unique key and digest refer to formals in the workflow.
            for item in parts(s).filter(|n| n.kind == "workflow_member").take(2) {
                for path in leaves(item, "path") {
                    let name = atom(path)?;
                    let formal = node
                        .facts
                        .parameters
                        .iter()
                        .copied()
                        .find(|&p| nodes[p].name == name)
                        .ok_or_else(|| bad("unknown workflow key"))?;
                    out.bind(path, formal);
                }
            }
            if child(s, "name").and_then(|v| atom(v).ok()) != Some(&node.name)
                || leaves(s, "new_effect").len() != 1
                || leaves(s, "workflow_member").len() != 4
                || leaves(s, "workflow_member")
                    .iter()
                    .filter(|item| {
                        words(item).first() == Some(&"step") && child(item, "expr_call").is_some()
                    })
                    .count()
                    != 1
            {
                return Err(bad("missing workflow declaration"));
            }
            for item in parts(s).filter(|n| n.kind == "workflow_member") {
                if let Some(call) =
                    child(item, "expr_call").filter(|_| words(item).first() == Some(&"step"))
                {
                    let path = child(call, "callable_path")
                        .ok_or_else(|| bad("missing workflow function"))?;
                    out.bind(path, member(atom(path)?, &[Kind::Host])?);
                }
            }
            for new in leaves(s, "new_effect") {
                let path = child(new, "type_ref")
                    .and_then(|t| child(t, "path"))
                    .ok_or_else(|| bad("missing workflow resource"))?;
                out.bind(path, member(atom(path)?, &[Kind::Target])?);
            }
        }
        Kind::Operation => {
            for block in leaves(s, "effects_block") {
                let effects: Vec<_> = parts(block).collect();
                if matches!(effects.as_slice(),[one] if matches!(one.kind.as_str(),"object_effect"|"replace_effect"))
                    || matches!(effects.as_slice(),[binding,iteration] if binding.kind=="let_effect" && iteration.kind=="for_effect")
                    || matches!(effects.as_slice(),[binding] if binding.kind=="let_effect" && child(binding,"enqueue_effect").is_some() && parts(s).count()==2)
                {
                    out.lexical_paths(block);
                }
                let source = match effects.as_slice() {
                    [one]
                        if one.kind == "object_effect"
                            && words(one).first() == Some(&"release_objects") =>
                    {
                        let object = child(one, "object_literal")
                            .ok_or_else(|| bad("missing release bindings"))?;
                        let mut resource = None;
                        let mut roles = vec![];
                        for binding in parts(object) {
                            let key = child(binding, "binding_head")
                                .ok_or_else(|| bad("missing release binding"))?;
                            let expr = child(binding, "boolean_sequence")
                                .ok_or_else(|| bad("missing release value"))?;
                            match atom(
                                child(key, "path").ok_or_else(|| bad("missing binding path"))?,
                            )? {
                                "row" => {
                                    let row = child(expr, "path")
                                        .ok_or_else(|| bad("missing release parameter"))?;
                                    let tokens = words(row);
                                    let ["input", ".", name] = tokens.as_slice() else {
                                        return Err(bad("invalid release parameter"));
                                    };
                                    let param = node
                                        .facts
                                        .parameters
                                        .iter()
                                        .copied()
                                        .find(|&p| nodes[p].name == *name)
                                        .ok_or_else(|| bad("unknown release parameter"))?;
                                    let ty = nodes[param]
                                        .facts
                                        .base
                                        .ok_or_else(|| bad("missing release parameter type"))?;
                                    let [Target::Declaration(owner)] =
                                        nodes[ty].context.arguments.as_slice()
                                    else {
                                        return Err(bad("expected release identity"));
                                    };
                                    resource = Some(*owner);
                                    out.bind(row, *owner);
                                }
                                "role" | "roles" => roles.extend(leaves(expr, "path")),
                                _ => return Err(bad("invalid release property")),
                            }
                        }
                        let r = resource.ok_or_else(|| bad("missing release resource"))?;
                        let mut seen = BTreeSet::new();
                        if roles.is_empty() || nodes[r].kind != Kind::Target {
                            return Err(bad("missing release roles"));
                        }
                        for role in roles {
                            let f = field(nodes, r, atom(role)?)?;
                            if !seen.insert(f) || nodes[f].facts.relationship.is_none() {
                                return Err(bad("invalid release role"));
                            }
                            out.bind(role, f);
                        }
                        None
                    }
                    [one] if one.kind == "replace_effect" => {
                        let object = child(one, "object_literal")
                            .ok_or_else(|| bad("missing replacement mapping"))?;
                        for mapping in parts(object) {
                            let value = child(mapping, "boolean_sequence")
                                .and_then(|b| child(b, "path"))
                                .ok_or_else(|| bad("missing mapped value"))?;
                            if atom(value)? != "item" {
                                return Err(bad("incorrect mapped element"));
                            }
                            out.labels.insert(value);
                        }
                        Some(
                            child(one, "path")
                                .ok_or_else(|| bad("missing replacement resource"))?,
                        )
                    }
                    [binding, iteration]
                        if binding.kind == "let_effect" && iteration.kind == "for_effect" =>
                    {
                        let saved =
                            atom(child(binding, "name").ok_or_else(|| bad("missing collection"))?)?;
                        let item =
                            atom(child(iteration, "name").ok_or_else(|| bad("missing iterator"))?)?;
                        if words(iteration)
                            != ["for", "each", item, "in", saved, "{", "remove", item, "}"]
                        {
                            return Err(bad("invalid removal scope"));
                        }
                        for path in leaves(iteration, "path") {
                            out.labels.insert(path);
                        }
                        child(binding, "filtered_expr")
                            .and_then(|f| child(f, "boolean_sequence"))
                            .and_then(|b| child(b, "path"))
                    }
                    [binding]
                        if binding.kind == "let_effect"
                            && child(binding, "enqueue_effect").is_some()
                            && parts(s).count() == 2 =>
                    {
                        let path = child(binding, "enqueue_effect")
                            .and_then(|e| child(e, "path"))
                            .ok_or_else(|| bad("missing enqueue target"))?;
                        out.bind(path, member(atom(path)?, &[Kind::Task, Kind::Workflow])?);
                        let receipt =
                            atom(child(binding, "name").ok_or_else(|| bad("missing receipt"))?)?;
                        let result = leaves(s, "result_block");
                        let [result] = result.as_slice() else {
                            return Err(bad("missing returned receipt"));
                        };
                        if leaves(result, "path").len() != 1 {
                            return Err(bad("missing receipt reference"));
                        }
                        for p in leaves(result, "path") {
                            if atom(p)? != receipt {
                                return Err(bad("incorrect returned receipt"));
                            }
                            out.labels.insert(p);
                        }
                        None
                    }
                    _ => None,
                };
                if let Some(path) = source {
                    let resource = member(atom(path)?, &[Kind::Target])?;
                    out.bind(path, resource);
                    for p in leaves(block, "path") {
                        if let ["row", ".", name] = words(p).as_slice() {
                            out.bind(p, field(nodes, resource, name)?)
                        }
                    }
                }
            }
        }
        _ => {}
    }
    Ok(out)
}

pub(super) fn validate_catalogues(
    nodes: &[Node],
    resource: usize,
    constraints: &[Syntax],
) -> Result<(), Error> {
    let mut names = BTreeSet::new();
    for declaration in constraints.iter().filter(|n| n.kind == "catalogue_decl") {
        let name = atom(child(declaration, "name").ok_or_else(|| bad("missing catalogue name"))?)?;
        if !names.insert(name) {
            return Err(bad("duplicate catalogue"));
        }
        let domain = parts(declaration)
            .find(|p| p.kind == "catalogue_property" && words(p).first() == Some(&"domain"))
            .ok_or_else(|| bad("missing catalogue domain"))?;
        let paths = leaves(domain, "path");
        let [key] = paths.as_slice() else {
            return Err(bad("invalid catalogue domain"));
        };
        field(nodes, resource, atom(key)?)?;
    }
    Ok(())
}
