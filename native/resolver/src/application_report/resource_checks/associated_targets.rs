//! Associated external targets describe an abstract extent, not an authored row.
use super::*;
use crate::declarations::kinds::Modifier;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_associated_target(&mut self, symbol: SymbolId, env: EnvironmentId) -> bool {
        let view = self.session.core.symbol(symbol);
        if view.kind() != Kind::Target {
            return false;
        }
        let Some(declaration) = view.declaration() else {
            return false;
        };
        if !declaration.modifiers.contains(Modifier::Associated)
            || !declaration.modifiers.contains(Modifier::Extern)
        {
            return false;
        }
        let Some(constraint) = declaration.declared_type else {
            return false;
        };
        if self.session.core.grammar().rule(constraint) != "external_resource_type" {
            return false;
        }
        let Some(at) = view.origin.node() else {
            return false;
        };
        // Core.declaration_only currently describes bodyless Module/World only.
        // The associated target signature-member production itself has no body.
        if self.session.core.grammar().rule(at) != "signature_member" {
            return false;
        }
        let members = view.members();
        let before = self.diagnostics.attempted_epoch();
        let pending = self.defer_epoch;
        self.check_members(members, env);
        if self.diagnostics.attempted_epoch() == before && self.defer_epoch == pending {
            if let Some(fields) = self.checked_relation_fields(symbol, env, None, at) {
                self.resource_facts.insert(
                    (symbol, env),
                    ResourceFact {
                        resource: fields.receiver,
                        row_type: None,
                        identity_paths: None,
                        constraints: Vec::new(),
                        target_name: None,
                        row_fields: fields.row,
                        own_fields: fields.own,
                        selectable_fields: fields.selected,
                    },
                );
            }
        }
        true
    }
}
