//! M4b: binder inputs a graph driver forms beyond M4's fixed value slots.
//!
//! - A written value element of a pack slot (`2`, `K + 1`, a value formal `K`)
//!   is a graph value, like a fixed value argument.
//! - A written constructor argument of a guard's support call (`Tuple[K, 2]` in
//!   `supports(Len[Tuple[K, 2]])`) is bound through the one resumable binder
//!   schedule: its signature is a graph signature node and its value inputs are
//!   graph values. Only the application completion that follows binding
//!   (`complete_application_use`, M5b) stays on the existing route and visible.
//!
//! Begin and finish mirror `reference_segment_use` (a non-formal head name)
//! followed by `bracket_use` and `form_actual_use`, so the formed term, its use
//! and every diagnostic anchor are the ones the binder's own formation produces.
use super::*;
use crate::declarations::kinds::Kind;
use crate::declarations::model::SymbolId;

impl<'a> Session<'a> {
    /// The preflight's admitted constructor family: a plain lexical module
    /// family with formals, no specializations and no requirement clauses, so
    /// its selection is its primary body and starts no nested retained run.
    pub(super) fn retained_plain_constructor(&self, family: SymbolId) -> bool {
        let view = self.core.symbol(family);
        if view.kind() != Kind::Module
            || view.formals.is_empty()
            || self
                .registries
                .get(&family)
                .is_some_and(|registry| !registry.candidates().is_empty())
        {
            return false;
        }
        let Some(syntax) = view.origin.node() else {
            return false;
        };
        let grammar = self.core.grammar();
        !crate::cst::nodes(syntax).any(|node| {
            grammar.is(node, "template_requires_clause")
                || grammar.is(node, "template_requires_all_clause")
        })
    }
}
