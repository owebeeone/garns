//! Publish interface fields from retained checked contracts. Inventory traversal
//! preserves authored member order; it performs no resolution or type checking.
use super::*;
use crate::application_report::{CheckedFacts, FieldFact};

impl<'a> Builder<'_, 'a> {
    pub(super) fn owned_checked_signature(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
    ) -> Result<usize, Error> {
        let environment = self.publication_environment(symbol, environment);
        if let Some(&node) = self.checked_declarations.get(&(symbol, environment)) {
            return Ok(node);
        }
        let declaration = self.session.core.symbol(symbol);
        if !matches!(declaration.kind(), Kind::Signature | Kind::Context | Kind::Trait | Kind::ValueType) {
            return Err(
                self.unsupported(symbol, "interface publication requires a checked signature")
            );
        }
        let members = declaration
            .members()
            .ok_or_else(|| self.unsupported(symbol, "checked signature has no member scope"))?;
        let members = self
            .session
            .core
            .names(members)
            .iter()
            .map(|(_, member)| member)
            .collect::<Vec<_>>();
        let signature = self.reserve_checked(symbol, environment, owner, "owned_signature");
        let facts = self.checked_publication_facts(symbol, environment)?;
        if self.session.core.symbol(symbol).kind() != Kind::Signature
            && !facts.interface_types.contains(&(symbol, environment)) {
            return Err(self.unsupported(symbol, "interface has no retained checked body fact"));
        }
        let mut fields = Vec::new();
        for member in members {
            match self.session.core.symbol(member).kind() {
                Kind::Field => {
                    let fact = facts
                        .fields
                        .get(&(member, environment))
                        .cloned()
                        .ok_or_else(|| {
                            self.unsupported(
                                member,
                                "signature field has no checked publication fact",
                            )
                        })?;
                    // Allocate all fields before following their types/defaults,
                    // so references reuse the actual enclosing signature member.
                    let node = self.append(member, View::Base);
                    let mut path = self.nodes[signature].path.clone();
                    path.push(self.nodes[node].name.clone());
                    self.nodes[node].path = path;
                    self.nodes[node].context = Context {
                        role: "owned_field",
                        identity_owner: Some(signature),
                        definition: self.header(member),
                        ..Context::default()
                    };
                    self.v2_register_checked_field(member, environment, node);
                    self.expression_owners.insert((member, environment), node);
                    fields.push((member, node, fact));
                }
                Kind::Method => {
                    if !facts.callables.contains_key(&(member, environment)) {
                        return Err(self
                            .unsupported(member, "signature method has no checked callable fact"));
                    }
                }
                _ => {
                    return Err(
                        self.unsupported(member, "signature member has no supported checked view")
                    );
                }
            }
        }
        self.nodes[signature].view = View::Type {
            fields: fields.iter().map(|(_, node, _)| *node).collect(),
        };
        for (member, node, fact) in &fields {
            let declared_type =
                self.expression_declaration(fact.declared_type, *member, environment, signature)?;
            self.nodes[*node].view = View::Field { declared_type };
        }
        for (_, node, fact) in fields {
            self.publish_checked_field_facets(node, &fact, &facts)?;
        }
        Ok(signature)
    }

    pub(super) fn publish_checked_field_facets(
        &mut self,
        node: usize,
        fact: &FieldFact,
        facts: &CheckedFacts<'a>,
    ) -> Result<(), Error> {
        let mut roots = FieldExpressions::default();
        for (role, source_roots) in [
            ("field_default", fact.default_roots.as_slice()),
            ("field_policy", fact.policy_roots.as_slice()),
        ] {
            for (ordinal, &root) in source_roots.iter().enumerate() {
                let expression = self.publish_expression_facet(
                    root,
                    facts,
                    &mut map(),
                    &mut map(),
                    node,
                    SyntaxIdentity::Facet {
                        owner: node,
                        role,
                        ordinal,
                    },
                )?;
                if role == "field_default" {
                    roots.defaults.push(expression);
                } else {
                    roots.policies.push(expression);
                }
            }
        }
        self.field_expressions.insert(node, roots);
        Ok(())
    }
}
