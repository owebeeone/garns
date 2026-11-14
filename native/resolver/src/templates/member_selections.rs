//! Typed observations come from actual member operations, before type projection.
use super::*;
use crate::declarations::model::SymbolId;

#[derive(Clone, Copy, Debug)]
pub(crate) struct MemberSelection {
    pub receiver: TermId,
    pub raw_source: TermId,
    pub canonical_field: TermId,
    pub role_owner: Option<TermId>,
    pub result_type: TermId,
    pub selected_environment: EnvironmentId,
    pub name: u32,
    pub site: u32,
    pub caller_environment: EnvironmentId,
    pub effects: bool,
}

impl<'a> Session<'a> {
    /// A formed dependent concept still has its declared Boolean interface;
    /// this does not publish a selected body or a constant truth value.
    pub(crate) fn pending_concept_result_type(&mut self, term: TermId) -> Option<TermId> {
        let term = self.store.unalias(term);
        let (_, primary, _, _) = *self.pending_applications.get(&term)?;
        if self.core.symbol(primary).kind() != crate::declarations::kinds::Kind::Concept {
            return None;
        }
        let symbol = self.core.intrinsic("Boolean")?;
        Some(self.store.intern(Term::Nominal {
            symbol,
            category: Category::Type,
        }))
    }
    pub(crate) fn component_application_frame(
        &self,
        instance: InstanceId,
    ) -> Option<SourceApplicationId> {
        let mut argument = *self.creation_uses.get(&instance)?;
        let mut seen = crate::intern::map();
        loop {
            if seen.insert(argument, ()).is_some() {
                return None;
            }
            if let Some((id, _)) = self.occurrence_frame(argument) {
                return Some(id);
            }
            if let Term::Component { instance, .. } = *self
                .store
                .term(self.store.unalias(self.uses.get(argument).term))
            {
                argument = *self.creation_uses.get(&instance)?;
            } else {
                argument = self.uses.source_base(argument)?;
            }
        }
    }
    pub(crate) fn component_creation_use(&self, instance: InstanceId) -> Option<uses::UseId> {
        self.creation_uses.get(&instance).copied()
    }
    /// Formed source constraint calls have no template-selected body.
    pub(crate) fn constructed_constraint(&self, term: TermId) -> Option<(SymbolId, EnvironmentId)> {
        self.constructed_constraints
            .get(&self.store.unalias(term))
            .copied()
    }
    pub(crate) fn source_surface_edge_eligible(&self, edge: &CompositionEdge) -> bool {
        !edge.shared || edge.visibility == crate::declarations::kinds::Visibility::Public
    }
    pub(crate) fn source_surface_alias_eligible(&self, edge: &CompositionEdge) -> bool {
        edge.alias.is_some() && self.source_surface_edge_eligible(edge)
    }
    pub(crate) fn source_symbol_is_public(&self, symbol: SymbolId) -> bool {
        self.core.symbol(symbol).visibility == crate::declarations::kinds::Visibility::Public
    }
    /// Surface eligibility concerns the selected source, before dereference.
    pub(crate) fn raw_source_is_public(&self, term: TermId) -> Option<bool> {
        match *self.store.term(term) {
            Term::Bound { symbol, .. } | Term::Nominal { symbol, .. } => Some(
                self.core.symbol(symbol).visibility
                    == crate::declarations::kinds::Visibility::Public,
            ),
            _ => None,
        }
    }
    pub(crate) fn contextual_field(&self, term: TermId) -> Option<(TermId, TermId)> {
        match *self.store.term(self.store.unalias(term)) {
            Term::ContextualField { referent, owner } => Some((referent, owner)),
            _ => None,
        }
    }
    pub(crate) fn identity_role(&self, term: TermId) -> Option<TermId> {
        match *self.store.term(self.store.unalias(term)) {
            Term::IdentityRole { owner } => Some(owner),
            _ => None,
        }
    }
    pub(crate) fn completed_member_selections(&self) -> impl Iterator<Item = &MemberSelection> {
        self.member_selections.values()
    }
    pub(crate) fn register_synthetic_row_carrier(
        &mut self,
        row: SymbolId,
        environment: EnvironmentId,
        carrier: TermId,
    ) {
        self.synthetic_row_carriers
            .insert((row, environment), carrier);
    }
    pub(crate) fn synthetic_row_carrier(
        &self,
        row: SymbolId,
        environment: EnvironmentId,
    ) -> Option<TermId> {
        self.synthetic_row_carriers
            .get(&(row, environment))
            .copied()
    }
    pub(crate) fn synthetic_reference_type(&mut self, term: TermId) -> Option<TermId> {
        let term = self
            .contextual_field(term)
            .map_or(self.store.unalias(term), |(field, _)| field);
        let (symbol, environment) = match *self.store.term(term) {
            Term::Bound {
                symbol,
                environment,
                ..
            } => (symbol, environment),
            Term::Nominal { symbol, .. } => (symbol, self.store.empty_environment()),
            _ => return None,
        };
        self.synthetic_field_type(symbol, environment)
    }
    pub(crate) fn register_synthetic_field_type(
        &mut self,
        field: SymbolId,
        environment: EnvironmentId,
        ty: TermId,
    ) {
        let environment = self.declaration_environment(field, environment);
        self.synthetic_field_types.insert((field, environment), ty);
    }
    pub(crate) fn synthetic_field_type(
        &mut self,
        field: SymbolId,
        environment: EnvironmentId,
    ) -> Option<TermId> {
        let environment = self.declaration_environment(field, environment);
        self.synthetic_field_types
            .get(&(field, environment))
            .copied()
    }
    pub(crate) fn creation_attachment(
        &self,
        instance: InstanceId,
    ) -> Option<&super::source_attachments::CreationAttachment<'a>> {
        self.creation_attachments.get(&instance)
    }
    pub(crate) fn creation_attachments(
        &self,
    ) -> impl Iterator<Item = &super::source_attachments::CreationAttachment<'a>> {
        self.creation_attachments.values()
    }
}
