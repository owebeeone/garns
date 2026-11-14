//! Provider data contracts exclude nonlowered policies, rules and host conformance.
use super::*;
use crate::cst::{child_tokens, has_token};

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn relation_record_contracts(
        &mut self,
        owner: SymbolId,
        owner_env: EnvironmentId,
        record: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        seen: &mut HashSet<TermId>,
    ) {
        let view = self.session.core.symbol(record);
        let Some(node) = view.origin.node() else {
            return;
        };
        let scope = view.members().unwrap_or(view.scope);
        let g = self.session.core.grammar();
        let extent = g.first(node, "record_extent");
        let body = g.first(node, "record_body").or_else(|| {
            extent.and_then(|extent| {
                g.first(extent, "record_body").or_else(|| {
                    g.first(extent, "conformed_record_extent")
                        .and_then(|extent| g.first(extent, "record_body"))
                })
            })
        });
        let mut conformances = extent
            .into_iter()
            .flat_map(|extent| g.named(extent, "type_ref"))
            .collect::<Vec<_>>();
        if let Some(body) = body {
            if nodes(body).any(|clause| {
                matches!(
                    g.rule(clause),
                    "rule_decl" | "derived_decl" | "change_handler"
                )
            }) {
                self.resource_error(
                    owner,
                    at,
                    "E_COLLECTION_CONTRACT",
                    "derived fields and record rules or handlers are not lowered",
                );
            }
            for conformance in g.named(body, "conformance") {
                conformances.extend(g.named(conformance, "type_ref"));
            }
        }
        for conformance in conformances {
            if let Some(ty) = self.resolve_type(conformance, scope, env) {
                self.relation_data(owner, owner_env, ty, env, at, seen);
            }
        }
    }

    pub(super) fn relation_field_contract(&mut self, owner: SymbolId, field: SymbolId, at: &Value) {
        let Some(node) = self.session.core.symbol(field).origin.node() else {
            return;
        };
        let g = self.session.core.grammar();
        let nonoptional = has_token(node, "requires")
            || child_tokens(node).any(|token| {
                matches!(
                    token.text.as_str(),
                    "key"
                        | "immutable"
                        | "default"
                        | "deletion"
                        | "repair"
                        | "inverse"
                        | "assigned"
                        | "link"
                )
            })
            || nodes(node)
                .filter(|part| {
                    matches!(
                        g.rule(part),
                        "field_modifier" | "field_block" | "assignment_policy"
                    )
                })
                .any(|part| {
                    descendant_tokens(part)
                        .any(|token| !matches!(token.text.as_str(), "optional" | "{" | "}" | ";"))
                });
        if nonoptional {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_CONTRACT",
                "field refinements beyond optional are not lowered",
            );
        }
    }
}
