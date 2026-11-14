use super::*;

impl Metadata {
    pub(super) fn validate_declaration_links(&self, nodes: &[Node]) -> Result<(), Error> {
        let declaration = |index: usize| -> Result<(), Error> {
            if index >= nodes.len() {
                return Err(bad("dangling component declaration reference"));
            }
            Ok(())
        };
        for node in nodes {
            match &node.view {
                View::Type { fields } => {
                    for &field in fields {
                        declaration(field)?;
                    }
                }
                View::CheckedType {
                    fields, base_type, ..
                } => {
                    declaration(*base_type)?;
                    for &field in fields {
                        declaration(field)?;
                    }
                }
                View::CheckedResource {
                    row_type,
                    fields,
                    target_name,
                    ..
                } => {
                    if let Some(row) = row_type {
                        declaration(*row)?;
                    }
                    for &field in fields {
                        declaration(field)?;
                    }
                    if let Some(target) = target_name {
                        declaration(target.module)?;
                    }
                }
                View::Relation {
                    declared_row,
                    forwarded_fields,
                    ..
                } => {
                    declaration(*declared_row)?;
                    for &field in forwarded_fields {
                        declaration(field)?;
                    }
                }
                View::Field { declared_type } => declaration(*declared_type)?,
                View::Alias { target } => declaration(*target)?,
                View::Resource {
                    row_type: Some(row),
                    ..
                } => declaration(*row)?,
                View::Callable { parameters, .. } => {
                    for &parameter in parameters {
                        declaration(parameter)?;
                    }
                }
                View::World { declarations } => {
                    for &member in declarations {
                        declaration(member)?;
                    }
                }
                _ => {}
            }
        }
        for node in nodes {
            if let View::Relation {
                declared_row,
                key_paths,
                query,
                ..
            } = &node.view
            {
                if !matches!(node.kind, Kind::Source | Kind::View)
                    || (node.kind == Kind::Source && query.is_some())
                    || (node.kind == Kind::View && query.is_none())
                    || key_paths.is_empty()
                    || key_paths.iter().collect::<BTreeSet<_>>().len() != key_paths.len()
                {
                    return Err(bad("invalid relation kind/query/key payload"));
                }
                for path in key_paths {
                    if path.is_empty()
                        || path.iter().any(String::is_empty)
                        || field_path(nodes, *declared_row, path).is_none()
                    {
                        return Err(bad("relation key path is outside declared row fields"));
                    }
                }
            }
        }
        for node in nodes {
            if let View::CheckedResource {
                row_type,
                fields,
                target_name,
                ..
            } = &node.view
            {
                let row_fields = row_type
                    .and_then(|row| field_members(nodes, row))
                    .unwrap_or(&[]);
                if row_fields != fields {
                    return Err(bad(
                        "checked resource fields disagree with recorded row/carrier links",
                    ));
                }
                if let Some(target) = target_name {
                    if !matches!(
                        nodes[target.module].kind,
                        Kind::Module | Kind::World | Kind::Build | Kind::Deployment
                    ) || target.owner_path != node.path
                    {
                        return Err(bad(
                            "checked resource attachment has inconsistent module/owner path",
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn validate_bindings(
        &self,
        nodes: &[Node],
        bindings: &[(usize, Target)],
    ) -> Result<(), Error> {
        let mut seen = BTreeSet::new();
        for &(formal, actual) in bindings {
            if formal >= nodes.len()
                || nodes[formal].kind != Kind::Parameter
                || !matches!(nodes[formal].view, View::Base)
                || !seen.insert(formal)
            {
                return Err(bad("invalid captured formal binding"));
            }
            if let Target::Declaration(actual) = actual {
                if actual >= nodes.len() {
                    return Err(bad("dangling captured actual declaration"));
                }
            }
        }
        Ok(())
    }
    pub(super) fn validate_acyclic_owners(&self) -> Result<(), Error> {
        let mut complete = BTreeSet::new();
        for root in 0..self.owners.len() {
            let mut active = BTreeSet::new();
            let mut current = Some(root);
            while let Some(node) = current {
                if complete.contains(&node) {
                    break;
                }
                if !active.insert(node) {
                    return Err(bad("cyclic declaration ownership"));
                }
                current = self.owners[node];
            }
            complete.extend(active);
        }
        Ok(())
    }
    pub(super) fn validate_aliases(&self, nodes: &[Node]) -> Result<(), Error> {
        let mut complete = BTreeSet::new();
        for root in 0..nodes.len() {
            let mut active = BTreeSet::new();
            let mut current = Some(root);
            while let Some(node) = current {
                if complete.contains(&node) {
                    break;
                }
                if !active.insert(node) {
                    return Err(bad("cyclic alias/carrier-only forwarding"));
                }
                current = match nodes[node].view {
                    View::Alias { target } => Some(target),
                    View::CheckedType { base_type, .. } => Some(base_type),
                    _ => None,
                };
            }
            complete.extend(active);
        }
        Ok(())
    }
    pub(super) fn validate_owned_edges(&self) -> Result<(), Error> {
        let mut complete = BTreeSet::new();
        let mut active = BTreeSet::new();
        for root in 0..self.views.len() {
            let mut pending = vec![(root, false)];
            while let Some((view, finish)) = pending.pop() {
                if complete.contains(&view) {
                    continue;
                }
                if finish {
                    active.remove(&view);
                    complete.insert(view);
                    continue;
                }
                if !active.insert(view) {
                    return Err(bad("cyclic owned creation/base graph"));
                }
                pending.push((view, true));
                pending.extend(
                    self.views[view]
                        .edges
                        .iter()
                        .map(|&index| &self.edges[index])
                        .filter(|edge| matches!(edge.role, "owned_base" | "owned_creation"))
                        .map(|edge| (edge.target_view, false)),
                );
            }
        }
        Ok(())
    }
    /// Canonical formals are shared across selected providers. Count their
    /// actual candidate contexts before dereferencing, so distinct providers
    /// with equal actual types remain distinct and diamonds deduplicate.
    pub(super) fn distinct_formal_bindings(
        &self,
        context: usize,
        mode: &str,
        formal: usize,
    ) -> bool {
        let mut contexts = BTreeSet::new();
        let mut actuals = BTreeSet::new();
        let context = self.views[context].projection_of.unwrap_or(context);
        let mut pending = vec![context];
        let mut seen = BTreeSet::new();
        while let Some(index) = pending.pop() {
            if !seen.insert(index) {
                continue;
            }
            let view = &self.views[index];
            if view.members.contains(&formal)
                && view
                    .bindings
                    .iter()
                    .any(|&(candidate, _)| candidate == formal)
            {
                let bindings = view
                    .bindings
                    .iter()
                    .map(|&(formal, actual)| {
                        (
                            formal,
                            match actual {
                                Target::Declaration(index) => {
                                    Target::Declaration(self.canonical_reference(index))
                                }
                                other => other,
                            },
                        )
                    })
                    .collect::<BTreeMap<_, _>>();
                contexts.insert((
                    view.component.unwrap_or(view.facade),
                    view.definition,
                    bindings,
                ));
                actuals.extend(
                    view.bindings
                        .iter()
                        .filter_map(|&(candidate, actual)| (candidate == formal).then_some(actual)),
                );
            }
            pending.extend(
                view.edges
                    .iter()
                    .map(|&edge| &self.edges[edge])
                    .filter(|edge| matches!(edge.role, "owned_base" | "shared_base"))
                    .map(|edge| edge.target_view),
            );
        }
        if contexts.len() > 1 {
            return true;
        }
        if mode == "initial" {
            for scope in &self.views[context].lexical_scopes {
                actuals.extend(
                    scope
                        .bindings
                        .iter()
                        .filter_map(|&(candidate, actual)| (candidate == formal).then_some(actual)),
                );
            }
        }
        actuals.len() > 1
    }

    pub(super) fn dereferences(
        &self,
        nodes: &[Node],
        context: usize,
        mode: &str,
        source: usize,
        target: usize,
    ) -> bool {
        let mut bindings = Vec::new();
        let context = self.views[context].projection_of.unwrap_or(context);
        let mut views = vec![context];
        let mut seen_views = BTreeSet::new();
        while let Some(view) = views.pop() {
            if !seen_views.insert(view) {
                continue;
            }
            bindings.extend(self.views[view].bindings.iter().copied());
            views.extend(
                self.views[view]
                    .edges
                    .iter()
                    .map(|&index| &self.edges[index])
                    .filter(|edge| matches!(edge.role, "owned_base" | "shared_base"))
                    .map(|edge| edge.target_view),
            );
        }
        if mode == "initial" {
            for scope in &self.views[context].lexical_scopes {
                bindings.extend(scope.bindings.iter().copied());
            }
        }
        let target = self.canonical_reference(target);
        let mut pending = vec![self.canonical_reference(source)];
        let mut seen = BTreeSet::new();
        while let Some(node) = pending.pop() {
            if !seen.insert(node) {
                continue;
            }
            if node == target {
                return true;
            }
            if self.reference_links.get(target).is_some_and(|links| {
                links.referent == Some(self.canonical_reference(node))
                    && links
                        .role_owner
                        .map(|owner| self.canonical_reference(owner))
                        == Some(self.canonical_reference(self.views[context].facade))
            }) {
                return true;
            }
            if let View::Alias { target } = nodes[node].view {
                pending.push(target);
            }
            let scalar_target = match nodes[target].view {
                View::Constant { value } if nodes[target].kind == Kind::Value => Some(value),
                _ => None,
            };
            if let View::ValueAlias { value } = nodes[node].view {
                if scalar_target == Some(value) {
                    return true;
                }
            }
            if bindings
                .iter()
                .chain(nodes[node].context.bindings.iter())
                .any(|&(formal, actual)| {
                    formal == node
                        && matches!(actual, Target::Value(value) if scalar_target == Some(value))
                })
            {
                return true;
            }
            pending.extend(
                bindings
                    .iter()
                    .chain(nodes[node].context.bindings.iter())
                    .filter_map(|&(formal, actual)| match actual {
                        Target::Declaration(actual) if formal == node => Some(actual),
                        _ => None,
                    }),
            );
        }
        false
    }
}
