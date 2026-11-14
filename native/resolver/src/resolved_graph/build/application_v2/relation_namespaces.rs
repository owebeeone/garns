//! Resource/relation namespace inputs come from the retained checked field
//! domain. Row fields stay borrowed; only actual source-owned members own slots.
use super::*;

impl<'a> Builder<'_, 'a> {
    pub(super) fn relation_namespace(
        &mut self,
        term: TermId,
        symbol: SymbolId,
        environment: EnvironmentId,
        facade: usize,
    ) -> Result<usize, Error> {
        if let Some(view) = self.v2_state.metadata.namespace_view(facade) {
            return Ok(view);
        }
        if !matches!(
            self.nodes[facade].view,
            View::Relation { .. } | View::CheckedResource { .. }
        ) {
            return Err(
                self.unsupported(symbol, "relation namespace lacks its checked public facet")
            );
        }
        let definition = self.definition(symbol);
        let view = self.v2_state.metadata.views.len();
        self.v2_state.metadata.views.push(ComponentView {
            role: "definition",
            component: None,
            facade,
            definition,
            bindings: Vec::new(),
            members: Vec::new(),
            edges: Vec::new(),
            lexical_scopes: Vec::new(),
            member_lookup_status: "complete",
            projection_of: None,
            projection_members: Vec::new(),
        });
        self.v2_state.contexts.push((symbol, environment, term));
        self.v2_sync();
        let bindings = self.v2_bindings(environment, symbol)?;
        self.v2_state.metadata.views[view].bindings = bindings;
        Ok(view)
    }

    pub(super) fn relation_namespace_members(&mut self, view: usize) -> Result<(), Error> {
        let (symbol, environment, _) = self.v2_state.contexts[view];
        let facade = self.v2_state.metadata.views[view].facade;
        let facts = self
            .checked_facts
            .get(&(symbol, environment))
            .cloned()
            .ok_or_else(|| {
                self.unsupported(
                    symbol,
                    "relation namespace has no retained checked member facts",
                )
            })?;
        let (own_fields, selected) = match &self.nodes[facade].view {
            View::CheckedResource { .. } => {
                let fact = facts.resources.get(&(symbol, environment)).ok_or_else(|| {
                    self.unsupported(
                        symbol,
                        "resource namespace has no retained canonical field domain",
                    )
                })?;
                (fact.own_fields.clone(), fact.selectable_fields.clone())
            }
            View::Relation { .. } => {
                let fact = facts.relations.get(&(symbol, environment)).ok_or_else(|| {
                    self.unsupported(
                        symbol,
                        "relation namespace has no retained selected-field domain",
                    )
                })?;
                (Vec::new(), fact.forwarded_fields.clone())
            }
            _ => {
                return Err(self.unsupported(
                    symbol,
                    "namespace facade has no checked relation/resource facet",
                ));
            }
        };
        let mut canonical_members = BTreeMap::new();
        for field in own_fields {
            let (source, _) = self.v2_term_symbol(field.declaration).ok_or_else(|| {
                self.unsupported(
                    symbol,
                    "checked resource-owned field has no source identity",
                )
            })?;
            let node = self.v2_target(field.declaration, symbol, environment)?;
            if self.nodes[node].kind != Kind::Field
                || self.nodes[node].context.identity_owner != Some(facade)
            {
                return Err(
                    self.unsupported(symbol, "resource-owned field changed its canonical owner")
                );
            }
            canonical_members.insert(source, node);
        }
        let mut members = Vec::new();
        if let Some(scope) = self.session.core.symbol(symbol).members() {
            let sources = self
                .session
                .core
                .names(scope)
                .iter()
                .map(|(_, source)| source)
                .collect::<Vec<_>>();
            for source in sources {
                let member = if self.session.core.symbol(source).kind() == Kind::Field {
                    *canonical_members.get(&source).ok_or_else(|| {
                        self.unsupported(
                            source,
                            "source-owned field is missing its checked namespace fact",
                        )
                    })?
                } else {
                    self.v2_symbol(source, environment, Some(facade), true)?
                };
                members.push(member);
            }
        }
        if canonical_members
            .values()
            .any(|member| !members.contains(member))
        {
            return Err(self.unsupported(
                symbol,
                "checked owned field is absent from its actual source namespace",
            ));
        }
        self.v2_state.metadata.views[view].members = members;
        let mut forwarded = Vec::new();
        for field in selected {
            let node = self
                .contextual_field_view(field, symbol, environment)?
                .ok_or_else(|| {
                    self.unsupported(
                        symbol,
                        "checked selectable field lost its actual role owner",
                    )
                })?;
            if self.v2_state.metadata.reference_links[node].role_owner != Some(facade) {
                return Err(self.unsupported(
                    symbol,
                    "checked selected field refers to a different resource/relation",
                ));
            }
            forwarded.push(node);
        }
        if let View::Relation {
            forwarded_fields, ..
        } = &mut self.nodes[facade].view
        {
            *forwarded_fields = forwarded;
        }
        self.v2_sync();
        Ok(())
    }
}
