//! Structural checks for retained requirement and attachment observations.
use super::*;

pub(super) fn validate(data: &Data) -> Result<(), Error> {
    let fail = json_profile::bad;
    for requirement in &data.requirements {
        if !matches!(requirement.role, "family" | "local")
            || requirement.expression >= data.expressions.len()
        {
            return Err(fail("invalid declaration requirement role/expression"));
        }
    }
    for (&declaration, indices) in &data.declaration_requirements {
        if declaration >= data.nodes.len()
            || indices.iter().collect::<BTreeSet<_>>().len() != indices.len()
        {
            return Err(fail("invalid declaration requirement membership"));
        }
        let mut local = false;
        for &index in indices {
            let requirement = data
                .requirements
                .get(index)
                .ok_or_else(|| fail("dangling declaration requirement"))?;
            if local && requirement.role == "family" {
                return Err(fail(
                    "family requirements must precede selected local requirements",
                ));
            }
            local |= requirement.role == "local";
            let mut ancestors = BTreeSet::new();
            let mut owner = Some(data.metadata.canonical_reference(declaration));
            while let Some(current) = owner {
                if !ancestors.insert(current) {
                    return Err(fail("cyclic requirement lexical ownership"));
                }
                owner = data.metadata.owners[current];
            }
            let mut pending = vec![requirement.expression];
            let mut seen = BTreeSet::new();
            while let Some(index) = pending.pop() {
                if !seen.insert(index) {
                    continue;
                }
                let expression = data
                    .expressions
                    .get(index)
                    .ok_or_else(|| fail("dangling requirement expression child"))?;
                if expression
                    .identity_owner
                    .is_some_and(|owner| !equivalent(data, owner, declaration))
                {
                    return Err(fail("requirement expression has another declaration owner"));
                }
                if let ExpressionDetails::Name(reference) = expression.details {
                    let reference = data.metadata.canonical_reference(reference);
                    let node = data
                        .nodes
                        .get(reference)
                        .ok_or_else(|| fail("dangling requirement name reference"))?;
                    if node.kind == Kind::Local
                        && !data.metadata.owners[reference]
                            .is_some_and(|owner| ancestors.contains(&owner))
                    {
                        return Err(fail(
                            "requirement borrows another declaration's runtime binder",
                        ));
                    }
                }
                pending.extend(expression.children.iter().copied());
            }
        }
    }
    for (&declaration, scopes) in &data.declaration_target_scopes {
        if declaration >= data.nodes.len() {
            return Err(fail("dangling attachment declaration"));
        }
        let mut previous: Option<&[String]> = None;
        for scope in scopes {
            if !data
                .nodes
                .get(scope.module)
                .is_some_and(|node| node.kind == Kind::Module)
                || data
                    .metadata
                    .namespace_view(scope.module)
                    .is_some_and(|view| data.metadata.views[view].component.is_some())
                || scope.owner_path.is_empty()
                || scope.owner_path.iter().any(String::is_empty)
            {
                return Err(fail("invalid creation target-scope attachment"));
            }
            if previous.is_some_and(|previous| {
                scope.owner_path.len() <= previous.len() || !scope.owner_path.starts_with(previous)
            }) {
                return Err(fail(
                    "target scopes must preserve outer-to-inner creation ancestry",
                ));
            }
            previous = Some(&scope.owner_path);
        }
    }
    Ok(())
}

pub(super) fn equivalent_facets(data: &Data, occurrence: usize, canonical: usize) -> bool {
    let own_requirements = data
        .declaration_requirements
        .get(&occurrence)
        .filter(|items| !items.is_empty());
    let canonical_requirements = data
        .declaration_requirements
        .get(&canonical)
        .map_or(&[][..], Vec::as_slice);
    if let Some(own) = own_requirements {
        if own.len() != canonical_requirements.len() {
            return false;
        }
        for (&a, &b) in own.iter().zip(canonical_requirements) {
            let (Some(a), Some(b)) = (data.requirements.get(a), data.requirements.get(b)) else {
                return false;
            };
            if a.role != b.role || !expressions(data, &[a.expression], &[b.expression]) {
                return false;
            }
            if data.metadata.contextual_referent(occurrence).is_some() && a.origin != b.origin {
                return false;
            }
        }
    }
    let own_scopes = data
        .declaration_target_scopes
        .get(&occurrence)
        .filter(|items| !items.is_empty());
    let canonical_scopes = data
        .declaration_target_scopes
        .get(&canonical)
        .map_or(&[][..], Vec::as_slice);
    if let Some(own) = own_scopes {
        if own.len() != canonical_scopes.len() {
            return false;
        }
        for (a, b) in own.iter().zip(canonical_scopes) {
            if !equivalent(data, a.module, b.module) || a.owner_path != b.owner_path {
                return false;
            }
            if data.metadata.contextual_referent(occurrence).is_some() && a.origin != b.origin {
                return false;
            }
        }
    }
    true
}
