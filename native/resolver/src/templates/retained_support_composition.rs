//! Compose a completed scalar child's witnesses without materializing its suffix
//! in every parent probe. Transient permission and canonical input causes differ.
use super::guard_projection::InputPath;
use super::guard_proofs::RecipeId;
use super::recipe_sets::Atom;
use super::resolve::Answer;
use super::retained_support::PreparedSupport;
use super::*;
use crate::intern::map;

impl<'a> Session<'a> {
    pub(super) fn retained_support_compose(
        &mut self,
        prepared: &PreparedSupport<'a>,
        recipe: RecipeId,
        depth: usize,
    ) -> Answer<(RecipeId, bool)> {
        self.retained_support_compose_token(prepared, recipe, depth, prepared.context.token)
    }
    pub(super) fn retained_support_compose_token(
        &mut self,
        prepared: &PreparedSupport<'a>,
        recipe: RecipeId,
        depth: usize,
        token: super::uses::Token,
    ) -> Answer<(RecipeId, bool)> {
        if !self.guard_proofs.recipe_root_only(recipe) {
            return self.fail(
                "E_INTERNAL",
                "atomic support proof contains a structural input path",
                prepared.source,
                prepared.scope,
            );
        }
        let original = self.guard_proofs.recipe_set(recipe);
        let count = self.guard_proofs.set_len(original);
        if count == 0 {
            self.sync_retained_set_metrics();
            return Ok((self.guard_proofs.closed_recipe(), false));
        }
        let mut matched = 0;
        let mut dependent = false;
        let mut inputs = Vec::new();
        // Include defaulted child formals: only true enclosing bindings may pass
        // through unchanged as ambient roots. Rebase all facets simultaneously.
        let formals = self.core.symbol(prepared.primary).formals.clone();
        for symbol in formals {
            let path = self.guard_proofs.paths.intern(InputPath::Root(symbol)).0;
            for facet in rules::ALL_FACETS {
                self.store.counters.support_rebase_slots += 1;
                let atom = Atom { path, facet };
                if !self.guard_proofs.set_contains(original, atom) {
                    continue;
                }
                matched += 1;
                let argument = self
                    .use_binding(prepared.context.environment, symbol)
                    .ok_or_else(|| {
                        self.diagnostic(
                            Failure::new("E_INTERNAL", "bound support input has no use"),
                            prepared.source,
                            prepared.scope,
                        )
                    })?;
                let evidence = facet.project(&self.uses.get(argument));
                dependent |= self
                    .uses
                    .contains(evidence, token, &mut self.store)
                    .map_err(|failure| self.diagnostic(failure, prepared.source, prepared.scope))?;
                inputs.push((atom, evidence));
            }
        }
        // Binding lookups above may lazily add markers. Move the completed map
        // for this abstraction instead of copying its growing prefix per call.
        let markers =
            std::mem::take(&mut self.guard_proofs.seeds[prepared.parent_seed as usize].markers);
        let mut memo = map();
        let replacements = inputs
            .into_iter()
            .map(|(atom, evidence)| {
                self.abstract_guard_proof(evidence, &markers, &mut memo, depth + 1)
                    .map(|mapped| (atom, mapped))
            })
            .collect::<std::result::Result<Vec<_>, _>>();
        self.guard_proofs.seeds[prepared.parent_seed as usize].markers = markers;
        let replacements = replacements
            .map_err(|failure| self.diagnostic(failure, prepared.source, prepared.scope))?;
        // Every remaining Root was produced from the child's actual immutable
        // lexical input environment. Preparation decorates that inherited use
        // environment with this inner probe token. No absent binding produces a
        // Root proof; unresolved source obligations are recorded separately.
        dependent |= count > matched;
        let rebased = self.guard_proofs.rebase_recipe(recipe, &replacements);
        self.sync_retained_set_metrics();
        Ok((rebased, dependent))
    }

    pub(super) fn retained_support_formation_recipe(
        &mut self,
        prepared: &PreparedSupport<'a>,
        depth: usize,
    ) -> Answer<RecipeId> {
        let markers =
            std::mem::take(&mut self.guard_proofs.seeds[prepared.parent_seed as usize].markers);
        let result = self.abstract_guard_proof(prepared.formation, &markers, &mut map(), depth + 1);
        self.guard_proofs.seeds[prepared.parent_seed as usize].markers = markers;
        result.map_err(|failure| self.diagnostic(failure, prepared.source, prepared.scope))
    }
}
