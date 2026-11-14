use super::*;

impl Metadata {
    /// Runtime binders belong to their checked callable or an enclosing lexical
    /// data/callable scope; public component reachability is not a substitute.
    pub(in crate::resolved_graph) fn validate_expression_locals(
        &self,
        nodes: &[Node],
        expressions: &[ExpressionNode],
    ) -> Result<(), Error> {
        for (owner, node) in nodes.iter().enumerate() {
            let roots: &[usize] = match &node.view {
                View::Callable {
                    body: Some(root), ..
                } => std::slice::from_ref(root),
                View::Relation {
                    query: Some(root), ..
                } => std::slice::from_ref(root),
                View::Concept { condition, .. } => std::slice::from_ref(condition),
                View::CheckedType { requires, .. } => requires,
                _ => &[],
            };
            self.validate_local_roots(nodes, expressions, self.canonical_reference(owner), roots)?;
        }
        Ok(())
    }

    /// Defaults are checked value-expression roots owned by declared callable
    /// parameters. The importer checks links, not source-order visibility or
    /// assignability rules already decided by the native checker.
    pub(in crate::resolved_graph) fn validate_parameter_defaults(
        &self,
        nodes: &[Node],
        expressions: &[ExpressionNode],
        defaults: impl IntoIterator<Item = (usize, usize)>,
    ) -> Result<(), Error> {
        let mut seen = BTreeSet::new();
        for (parameter, root) in defaults {
            let declaration = nodes
                .get(parameter)
                .ok_or_else(|| bad("dangling default parameter"))?;
            if !matches!(declaration.kind, Kind::Local | Kind::Parameter)
                || !matches!(declaration.view, View::Field { .. })
                || !seen.insert(parameter)
            {
                return Err(bad(
                    "default must belong to a unique typed runtime parameter",
                ));
            }
            let owner = self
                .owners
                .get(parameter)
                .copied()
                .flatten()
                .ok_or_else(|| bad("default parameter lacks callable owner"))?;
            let Some(Node {
                view: View::Callable { parameters, .. },
                ..
            }) = nodes.get(owner)
            else {
                return Err(bad("default parameter owner is not a callable"));
            };
            if parameters
                .iter()
                .filter(|&&candidate| candidate == parameter)
                .count()
                != 1
            {
                return Err(bad(
                    "default target is not a declared parameter of its callable",
                ));
            }
            let expression = expressions
                .get(root)
                .ok_or_else(|| bad("dangling default expression root"))?;
            if expression.result_type.is_none() {
                return Err(bad("parameter default expression has no value result"));
            }
            self.validate_local_roots(nodes, expressions, owner, &[root])?;
        }
        Ok(())
    }

    /// Checked record clauses remain ordered roots of their actual field;
    /// parameter defaults retain their callable's binder context.
    pub(in crate::resolved_graph) fn validate_field_expressions<'a>(
        &self,
        nodes: &[Node],
        expressions: &[ExpressionNode],
        fields: impl IntoIterator<Item = (usize, &'a FieldExpressions)>,
    ) -> Result<(), Error> {
        let mut seen = BTreeSet::new();
        for (field, facets) in fields {
            let node = nodes
                .get(field)
                .ok_or_else(|| bad("dangling expression field"))?;
            if !seen.insert(field) || !matches!(node.view, View::Field { .. }) {
                return Err(bad("field expressions require a unique typed field"));
            }
            if self.canonical_reference(field) != field || self.contextual_referent(field).is_some()
            {
                if facets.defaults.is_empty() && facets.policies.is_empty() {
                    continue;
                }
                if self.contextual_referent(field).is_some() {
                    return Err(bad("contextual field cannot own expression routines"));
                }
            }
            let canonical = self.canonical_reference(field);
            if matches!(node.kind, Kind::Local | Kind::Parameter) {
                if facets.defaults.len() > 1 || !facets.policies.is_empty() {
                    return Err(bad(
                        "runtime parameter admits at most one default and no policies",
                    ));
                }
                self.validate_parameter_defaults(
                    nodes,
                    expressions,
                    facets.defaults.iter().map(|&root| (field, root)),
                )?;
                continue;
            }
            if node.kind != Kind::Field {
                return Err(bad(
                    "checked field clauses have the wrong declaration category",
                ));
            }
            let owner = self
                .owners
                .get(canonical)
                .copied()
                .flatten()
                .ok_or_else(|| bad("checked field lacks its record owner"))?;
            let record = nodes
                .get(owner)
                .ok_or_else(|| bad("dangling checked field owner"))?;
            let members = match &record.view {
                View::Type { fields } | View::CheckedType { fields, .. }
                    if matches!(record.kind, Kind::Record | Kind::Signature) =>
                {
                    fields
                }
                _ => {
                    return Err(bad(
                        "checked field owner must be its actual record or signature",
                    ));
                }
            };
            if members
                .iter()
                .filter(|&&member| member == canonical)
                .count()
                != 1
            {
                return Err(bad("checked field is not declared by its record owner"));
            }
            for &root in facets.defaults.iter().chain(&facets.policies) {
                if expressions
                    .get(root)
                    .is_none_or(|expression| expression.result_type.is_none())
                {
                    return Err(bad("checked field expression has no value result"));
                }
            }
            let roots = facets
                .defaults
                .iter()
                .chain(&facets.policies)
                .copied()
                .collect::<Vec<_>>();
            self.validate_local_roots(nodes, expressions, canonical, &roots)?;
        }
        Ok(())
    }

    fn validate_local_roots(
        &self,
        nodes: &[Node],
        expressions: &[ExpressionNode],
        owner: usize,
        roots: &[usize],
    ) -> Result<(), Error> {
        if roots.is_empty() {
            return Ok(());
        }
        let mut ancestors = BTreeSet::new();
        let mut enclosing = Some(owner);
        while let Some(scope) = enclosing {
            if !ancestors.insert(scope) {
                return Err(bad("cyclic lexical binder ownership"));
            }
            enclosing = self
                .owners
                .get(scope)
                .copied()
                .ok_or_else(|| bad("dangling lexical binder owner"))?;
        }
        let mut pending = roots.to_vec();
        let mut seen = BTreeSet::new();
        while let Some(index) = pending.pop() {
            if !seen.insert(index) {
                continue;
            }
            let expression = expressions
                .get(index)
                .ok_or_else(|| bad("dangling checked expression root/child"))?;
            if expression
                .identity_owner
                .is_some_and(|actual| self.canonical_reference(actual) != owner)
            {
                return Err(bad(
                    "checked expression has an inconsistent declaration owner",
                ));
            }
            pending.extend(expression.children.iter().copied());
            if let ExpressionDetails::ValidationInput(reference) = expression.details {
                if self.canonical_reference(reference) != owner {
                    return Err(bad(
                        "validation input references another checked contract owner",
                    ));
                }
            }
            if let ExpressionDetails::Name(reference) = expression.details {
                let declaration = nodes
                    .get(self.canonical_reference(reference))
                    .ok_or_else(|| bad("dangling runtime local reference"))?;
                if declaration.kind == Kind::Local
                    || (declaration.kind == Kind::Parameter
                        && matches!(declaration.view, View::Field { .. }))
                {
                    if !self
                        .owners
                        .get(self.canonical_reference(reference))
                        .copied()
                        .flatten()
                        .is_some_and(|scope| ancestors.contains(&scope))
                    {
                        return Err(bad(
                            "runtime local reference belongs to another lexical callable/data scope",
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}
