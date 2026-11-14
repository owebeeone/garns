//! Semantic declaration references and per-use immutable observations.
//! These checks compare supplied graph links; they never resolve or evaluate.
use super::*;
use std::collections::BTreeSet;

mod comparison;
mod declaration_facets;
mod expressions;
mod formal_contexts;
use comparison::{actuals, declarations, optional, same_observations, values};
use expressions::{expressions, syntax};
use formal_contexts::validate_formal_contexts;

pub(super) fn equivalent(data: &Data, left: usize, right: usize) -> bool {
    let metadata = &data.metadata;
    let left = metadata.canonical_reference(left);
    let right = metadata.canonical_reference(right);
    if left == right {
        return left < data.nodes.len();
    }
    match (data.nodes.get(left), data.nodes.get(right)) {
        (
            Some(Node {
                view: View::Constant { value: a },
                ..
            }),
            Some(Node {
                view: View::Constant { value: b },
                ..
            }),
        ) => {
            matches!((data.values.get(*a), data.values.get(*b)), (Some(a), Some(b)) if a == b)
        }
        _ => false,
    }
}

pub(super) fn validate(data: &Data) -> Result<(), Error> {
    let metadata = &data.metadata;
    for expression in &data.expressions {
        super::expression::literal_string_value(data, expression)?;
    }
    metadata.validate_reference_links(&data.nodes)?;
    declaration_facets::validate(data)?;
    metadata.validate_contextual_fields(&data.nodes)?;
    validate_formal_contexts(data)?;
    for (index, links) in metadata.reference_links.iter().enumerate() {
        if let Some(referent) = links.referent {
            if data.nodes[index].origin != data.nodes[referent].origin
                || data.nodes[index].context.arguments != data.nodes[referent].context.arguments
                || !same_observations(data, index, referent)
                || data.field_expressions.get(&index).is_some_and(|routines| {
                    !routines.defaults.is_empty() || !routines.policies.is_empty()
                })
            {
                return Err(json_profile::bad(
                    "contextual field metadata differs from canonical referent",
                ));
            }
        }
        if let Some(canonical) = links.semantic_reference {
            if !same_observations(data, index, canonical) {
                return Err(json_profile::bad(
                    "occurrence facet differs from semantic reference",
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    include!("references/tests.rs");
}
