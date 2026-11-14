use super::*;

pub(super) fn actuals(data: &Data, left: &[Target], right: &[Target]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut pending: Vec<_> = left.iter().copied().zip(right.iter().copied()).collect();
    let mut seen = BTreeSet::new();
    while let Some((a, b)) = pending.pop() {
        if !seen.insert((a, b)) {
            continue;
        }
        match (a, b) {
            (Target::Declaration(a), Target::Declaration(b)) if equivalent(data, a, b) => {}
            (Target::Value(a), Target::Value(b)) if matches!((data.values.get(a), data.values.get(b)), (Some(a), Some(b)) if a == b) =>
                {}
            (Target::Pack(a), Target::Pack(b)) => {
                let (Some(a), Some(b)) = (data.packs.get(a), data.packs.get(b)) else {
                    return false;
                };
                if a.len() != b.len() {
                    return false;
                }
                pending.extend(a.iter().copied().zip(b.iter().copied()));
            }
            _ => return false,
        }
    }
    true
}

pub(super) fn declarations(data: &Data, left: &[usize], right: &[usize]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .all(|(&a, &b)| equivalent(data, a, b))
}
pub(super) fn optional(data: &Data, left: Option<usize>, right: Option<usize>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(a), Some(b)) => equivalent(data, a, b),
        _ => false,
    }
}
pub(super) fn same_observations(data: &Data, occurrence: usize, canonical: usize) -> bool {
    let (a, b) = (&data.nodes[occurrence], &data.nodes[canonical]);
    if a.name != b.name
        || a.path != b.path
        || a.kind != b.kind
        || a.context.definition != b.context.definition
        || std::mem::discriminant(&a.view) != std::mem::discriminant(&b.view)
        || !actuals(data, &a.context.arguments, &b.context.arguments)
    {
        return false;
    }
    let a_context = binding_context(data, occurrence);
    let b_context = binding_context(data, canonical);
    let a_bindings: std::collections::BTreeMap<_, _> = a_context.bindings.iter().copied().collect();
    let b_bindings: std::collections::BTreeMap<_, _> = b_context.bindings.iter().copied().collect();
    if a_bindings.len() != a_context.bindings.len()
        || b_bindings.len() != b_context.bindings.len()
        || a_bindings.keys().ne(b_bindings.keys())
        || a_bindings
            .iter()
            .any(|(formal, &actual)| !actuals(data, &[actual], &[b_bindings[formal]]))
    {
        return false;
    }
    let same = match (&a.view, &b.view) {
        (View::Base, View::Base) => true,
        (View::Alias { target: a }, View::Alias { target: b }) => equivalent(data, *a, *b),
        (View::Field { declared_type: a }, View::Field { declared_type: b }) => {
            equivalent(data, *a, *b)
        }
        (View::Type { fields: a }, View::Type { fields: b }) => declarations(data, a, b),
        (View::World { declarations: a }, View::World { declarations: b }) => {
            declarations(data, a, b)
        }
        (
            View::CheckedType {
                fields: a,
                base_type: at,
                requires: ar,
            },
            View::CheckedType {
                fields: b,
                base_type: bt,
                requires: br,
            },
        ) => declarations(data, a, b) && equivalent(data, *at, *bt) && expressions(data, ar, br),
        (
            View::Callable {
                parameters: a,
                body: ab,
                implementation_kind: ak,
            },
            View::Callable {
                parameters: b,
                body: bb,
                implementation_kind: bk,
            },
        ) => {
            declarations(data, a, b)
                && ak == bk
                && match (ab, bb) {
                    (Some(a), Some(b)) => expressions(data, &[*a], &[*b]),
                    (None, None) => true,
                    _ => false,
                }
        }
        (
            View::Concept {
                condition: a,
                constant_value: av,
            },
            View::Concept {
                condition: b,
                constant_value: bv,
            },
        ) => expressions(data, &[*a], &[*b]) && values(data, *av, *bv),
        (
            View::Relation {
                declared_row: a,
                key_paths: ak,
                query: aq,
                forwarded_fields: af,
            },
            View::Relation {
                declared_row: b,
                key_paths: bk,
                query: bq,
                forwarded_fields: bf,
            },
        ) => {
            equivalent(data, *a, *b)
                && ak == bk
                && declarations(data, af, bf)
                && match (aq, bq) {
                    (Some(a), Some(b)) => expressions(data, &[*a], &[*b]),
                    (None, None) => true,
                    _ => false,
                }
        }
        (
            View::Resource {
                row_type: a,
                identity_paths: ap,
            },
            View::Resource {
                row_type: b,
                identity_paths: bp,
            },
        ) => optional(data, *a, *b) && ap == bp,
        (
            View::CheckedResource {
                row_type: a,
                fields: af,
                identity_paths: ap,
                constraints: ac,
                target_name: at,
            },
            View::CheckedResource {
                row_type: b,
                fields: bf,
                identity_paths: bp,
                constraints: bc,
                target_name: bt,
            },
        ) => {
            optional(data, *a, *b)
                && declarations(data, af, bf)
                && ap == bp
                && syntax(data, ac, bc)
                && match (at, bt) {
                    (None, None) => true,
                    (Some(a), Some(b)) => {
                        equivalent(data, a.module, b.module) && a.owner_path == b.owner_path
                    }
                    _ => false,
                }
        }
        (View::ValueAlias { value: a }, View::ValueAlias { value: b }) => {
            values(data, Some(*a), Some(*b))
        }
        _ => false,
    };
    if !same || !super::declaration_facets::equivalent_facets(data, occurrence, canonical) {
        return false;
    }
    if data.metadata.contextual_referent(occurrence).is_some() {
        return true;
    }
    let a = data.field_expressions.get(&occurrence);
    if a.is_none_or(|a| a.defaults.is_empty() && a.policies.is_empty()) {
        return true;
    }
    let b = data.field_expressions.get(&canonical);
    expressions(
        data,
        a.map_or(&[], |a| a.defaults.as_slice()),
        b.map_or(&[], |b| b.defaults.as_slice()),
    ) && expressions(
        data,
        a.map_or(&[], |a| a.policies.as_slice()),
        b.map_or(&[], |b| b.policies.as_slice()),
    )
}
pub(super) fn values(data: &Data, a: Option<usize>, b: Option<usize>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            matches!((data.values.get(a), data.values.get(b)), (Some(a), Some(b)) if a == b)
        }
        _ => false,
    }
}
