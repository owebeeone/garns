//! Compose a completed scalar child's witnesses without materializing its suffix
//! in every parent probe. Transient permission and canonical input causes differ.
use super::guard_projection::{InputPath, ProjectionCaller};
use super::guard_proofs::{Composition, Recipe, RecipeId, Summary};
use super::recipe_sets::Atom;
use super::recipe_sets::SetId;
use super::resolve::Answer;
use super::retained_support::PreparedSupport;
use super::*;
use crate::declarations::model::SymbolId;
use crate::intern::map;
pub(super) mod exact;

impl<'a> Session<'a> {
    pub(super) fn composition_formals(&self, composition: Composition) -> Vec<SymbolId> {
        composition
            .inputs
            .map(|id| self.guard_proofs.composition_inputs.get(id).clone())
            .unwrap_or_else(|| self.core.symbol(composition.primary).formals.clone())
    }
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
        let composition = Composition {
            inputs: None,
            inner: recipe,
            primary: prepared.primary,
            token: prepared.context.token,
            environment: prepared.context.environment,
            semantic: prepared.environment,
            site: self.use_site(prepared.source, prepared.scope),
            parent_seed: prepared.parent_seed,
        };
        self.retained_compose(composition, depth, token)
            .map_err(|failure| self.diagnostic(failure, prepared.source, prepared.scope))
    }

    /// One composition rule, three representations. A Root-only child recipe
    /// is rebased eagerly over formals x facets (the existing fast path). A
    /// recipe whose child-formal roots are all bound to projected arguments of
    /// the parent seed is deferred: one shared `Composed` node per probe, with
    /// permission dependence read from root summaries (X-12). Anything else is
    /// composed eagerly by `retained_compose_eager`, which also defines what a
    /// deferred node denotes when a consumer materializes it.
    pub(super) fn retained_compose(
        &mut self,
        composition: Composition,
        depth: usize,
        token: super::uses::Token,
    ) -> Result<(RecipeId, bool)> {
        let recipe = composition.inner;
        if self.guard_proofs.recipe_root_only(recipe) {
            return self.retained_compose_roots(composition, depth, token);
        }
        let summary = self.retained_recipe_summary(recipe)?;
        let formals = self.composition_formals(composition);
        let mut anchors = map();
        for &(region, _) in &summary.structural {
            let root = self.guard_proofs.path_root(region).0;
            if formals.contains(&root) {
                let Some(anchor) =
                    self.retained_projected_region(composition, region, depth + 1)?
                else {
                    return self.retained_compose_eager(composition, depth, token);
                };

                anchors.insert(region, anchor);
            }
        }
        let caller = ProjectionCaller {
            context: super::reference_uses::UseContext {
                token: composition.token,
                environment: composition.environment,
            },
            semantic: composition.semantic,
            site: composition.site,
        };
        let mut dependent = false;
        let mut matched = false;
        let mut kept = Summary::default();
        let mut images = Vec::new();
        // Exact atoms include structural-anchor facets; each is composed exactly.
        for &atom in &summary.roots {
            let root = self.guard_proofs.path_root(atom.path).0;
            if !formals.contains(&root) {
                dependent = true;
                kept = kept.merge(&self.guard_proofs.atom_summary(atom));
                continue;
            }
            matched = true;
            if self.guard_proofs.path_root(atom.path).1 {
                self.store.counters.support_structural_atoms += 1;
            }
            let argument = self.guard_projected_input(atom.path, caller, depth + 1)?;
            let evidence = atom.facet.project(&self.uses.get(argument));
            dependent |= self.uses.contains(evidence, token, &mut self.store)?;
            let anchor =
                self.retained_region_image_anchor(composition, atom.path, caller, depth + 1)?;
            images.push((evidence, anchor));
        }
        // Only strict descendants of a certified whole region share permission.
        // The anchor's own aggregate facets remain on the exact path above.
        for &(region, atom) in &summary.structural {
            let root = self.guard_proofs.path_root(region).0;
            if !formals.contains(&root) {
                dependent = true;
                kept = kept.merge(&self.guard_proofs.atom_summary(atom));
                continue;
            }
            matched = true;
            self.store.counters.support_structural_atoms += 1;
            let argument = self.guard_projected_input(atom.path, caller, depth + 1)?;
            let evidence = atom.facet.project(&self.uses.get(argument));
            dependent |= self.uses.contains(evidence, token, &mut self.store)?;
            images.push((evidence, anchors[&region]));
        }
        if !matched {
            return Ok((recipe, dependent));
        }
        let seed = composition.parent_seed as usize;
        let markers = std::mem::take(&mut self.guard_proofs.seeds[seed].markers);
        let mut memo = map();
        let mapped = images
            .into_iter()
            .map(|(evidence, anchor)| {
                self.abstract_guard_proof(evidence, &markers, &mut memo, depth + 1)
                    .map(|image| (image, anchor))
            })
            .collect::<std::result::Result<Vec<_>, _>>();
        self.guard_proofs.seeds[seed].markers = markers;
        for (image, anchor) in mapped? {
            let mut image = (*self.retained_recipe_summary(image)?).clone();
            if let Some(anchor) = anchor {
                let mut exact = Vec::new();
                for atom in image.roots {
                    if atom.path != anchor && self.guard_proofs.path_covers(anchor, atom.path) {
                        image.structural.push((anchor, atom));
                    } else {
                        exact.push(atom);
                    }
                }
                image.roots = exact;
                for (region, atom) in &mut image.structural {
                    if atom.path != anchor && self.guard_proofs.path_covers(anchor, atom.path) {
                        *region = anchor;
                    }
                }
            }
            kept = kept.merge(&image);
            self.guard_proofs.compact_summary(&mut kept);
        }
        self.store.counters.composition_deferred += 1;
        let result = self.guard_proofs.composed(composition);
        self.guard_proofs
            .recipe_summaries
            .insert(result, std::rc::Rc::new(kept));
        if self.verify_deferred_composition {
            let (eager, eager_dependent) =
                self.retained_compose_eager(composition, depth, token)?;
            let deferred = self.retained_materialize(result)?;
            let eager_set = self.retained_materialize(eager)?;
            let mut visits = 0;
            self.guard_proofs.set_summary(deferred, &mut visits);
            let recorded = self.guard_proofs.recipe_summaries[&result].clone();
            let atoms = self.guard_proofs.set_atoms(deferred);
            let covered = atoms.iter().all(|atom| {
                recorded.roots.contains(atom)
                    || recorded
                        .structural
                        .iter()
                        .any(|(anchor, _)| self.guard_proofs.path_covers(*anchor, atom.path))
            });
            let members = recorded
                .structural
                .iter()
                .map(|&(_, atom)| atom)
                .chain(recorded.roots.iter().copied())
                .all(|atom| self.guard_proofs.set_contains(deferred, atom));
            if deferred != eager_set || eager_dependent != dependent || !covered || !members {
                return Err(Failure::new(
                    "E_INTERNAL",
                    "deferred composition differs from eager composition",
                ));
            }
        }
        Ok((result, dependent))
    }

    /// A child formal bound to a projected argument of the parent seed, seen
    /// through probe decorations and reference copies: every structural
    /// sub-use is projected from that seed with the same decorations.
    fn retained_region_image_anchor(
        &mut self,
        composition: Composition,
        path: u32,
        caller: ProjectionCaller,
        depth: usize,
    ) -> Result<Option<u32>> {
        // A selected element keeps the provenance of its entire input segment;
        // this is a coverage bound, never a representative-facet permission.
        let selected = match *self.guard_proofs.paths.get(path) {
            InputPath::Element(parent, index) => Some((parent, index, index + 1)),
            InputPath::Slice(parent, start, end) => Some((parent, start, end)),
            _ => None,
        };
        if let Some((parent, start, end)) = selected {
            let id = self.guard_projected_input(parent, caller, depth + 1)?;
            if let Some(pack) = self.uses.get(id).pack {
                let pack = self.uses.slice(pack, start, end);
                if let Some(anchor) = self.projected_pack_anchor(pack, composition.parent_seed) {
                    return Ok(Some(anchor));
                }
            }
        }
        let argument = self.guard_projected_input(path, caller, depth + 1)?;
        let base = self.uses.undecorated(argument);
        Ok(self.guard_proofs.seeds[composition.parent_seed as usize]
            .origins
            .get(&base)
            .copied())
    }

    /// Some(None) certifies closed descendants; Some(Some(path)) certifies
    /// every descendant belongs to that whole immutable parent provenance.
    /// Mixed/unknown views decline. The representative is never the premise.
    fn retained_projected_region(
        &mut self,
        composition: Composition,
        region: u32,
        depth: usize,
    ) -> Result<Option<Option<u32>>> {
        let caller = ProjectionCaller {
            context: super::reference_uses::UseContext {
                token: composition.token,
                environment: composition.environment,
            },
            semantic: composition.semantic,
            site: composition.site,
        };
        let argument = self.guard_projected_input(region, caller, depth + 1)?;
        if self.uses.closed_projector(argument) {
            return Ok(Some(None));
        }
        let base = self.uses.undecorated(argument);
        if let Some(&path) = self.guard_proofs.seeds[composition.parent_seed as usize]
            .origins
            .get(&base)
        {
            return Ok(Some(Some(path)));
        }
        Ok(self
            .uses
            .get(argument)
            .pack
            .and_then(|pack| self.projected_pack_anchor(pack, composition.parent_seed))
            .map(Some))
    }

    /// A recipe's composition summary. Deferred nodes record theirs when
    /// created; sets are summarized once per shared node.
    pub(super) fn retained_recipe_summary(
        &mut self,
        recipe: RecipeId,
    ) -> Result<std::rc::Rc<Summary>> {
        let mut pending = vec![(recipe, false)];
        while let Some((current, ready)) = pending.pop() {
            if self.guard_proofs.recipe_summaries.contains_key(&current) {
                continue;
            }
            self.store.counters.composition_root_visits += 1;
            let summary = match self.guard_proofs.recipe_node(current) {
                Recipe::Closed => std::rc::Rc::new(Summary::default()),
                Recipe::Input(path, facet) => std::rc::Rc::new(
                    self.guard_proofs
                        .atom_summary(super::recipe_sets::Atom { path, facet }),
                ),
                Recipe::Set(set) => {
                    let mut visits = 0;
                    let summary = self.guard_proofs.set_summary(set, &mut visits);
                    self.store.counters.composition_root_visits += visits;
                    summary
                }
                Recipe::Composed(_) => {
                    return Err(Failure::new(
                        "E_INTERNAL",
                        "deferred composition lost its summary",
                    ));
                }
                Recipe::Join(left, right) => {
                    if !ready {
                        pending.push((current, true));
                        pending.push((right, false));
                        pending.push((left, false));
                        continue;
                    }
                    std::rc::Rc::new(
                        self.guard_proofs.recipe_summaries[&left]
                            .merge(&self.guard_proofs.recipe_summaries[&right]),
                    )
                }
            };
            self.guard_proofs.recipe_summaries.insert(current, summary);
        }
        Ok(self.guard_proofs.recipe_summaries[&recipe].clone())
    }

    /// Materialize every deferred composition in a recipe bottom-up, each once,
    /// then return the recipe's set. Work is counted as consumer work.
    pub(super) fn retained_materialize(&mut self, recipe: RecipeId) -> Result<SetId> {
        let mut pending = vec![(recipe, false)];
        let mut seen = map();
        while let Some((current, ready)) = pending.pop() {
            if self.guard_proofs.materialized_set(current).is_some() {
                continue;
            }
            match self.guard_proofs.recipe_node(current) {
                Recipe::Join(left, right) if !ready => {
                    if seen.insert(current, ()).is_none() {
                        pending.push((current, true));
                        pending.push((right, false));
                        pending.push((left, false));
                    }
                }
                Recipe::Composed(id) if !ready => {
                    if seen.insert(current, ()).is_none() {
                        pending.push((current, true));
                        pending.push((self.guard_proofs.composition(id).inner, false));
                    }
                }
                Recipe::Composed(id) => {
                    let composition = self.guard_proofs.composition(id);
                    self.store.counters.composition_materializations += 1;
                    let set = self.retained_compose_exact_set(composition)?;
                    self.guard_proofs.materialized(current, set);
                }
                _ => {}
            }
        }
        let set = self.guard_proofs.recipe_set(recipe);
        self.sync_retained_set_metrics();
        Ok(set)
    }

    /// The existing Root fast path: formals x facets probes, no atom scan.
    fn retained_compose_roots(
        &mut self,
        composition: Composition,
        depth: usize,
        token: super::uses::Token,
    ) -> Result<(RecipeId, bool)> {
        let recipe = composition.inner;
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
        let formals = self.composition_formals(composition);
        for symbol in formals {
            let path = self.guard_proofs.intern_path(InputPath::Root(symbol)).0;
            for facet in rules::ALL_FACETS {
                self.store.counters.support_rebase_slots += 1;
                let atom = Atom { path, facet };
                if !self.guard_proofs.set_contains(original, atom) {
                    continue;
                }
                matched += 1;
                let argument = self
                    .use_binding(composition.environment, symbol)?
                    .ok_or_else(|| Failure::new("E_INTERNAL", "bound support input has no use"))?;
                let evidence = facet.project(&self.uses.get(argument));
                dependent |= self.uses.contains(evidence, token, &mut self.store)?;
                inputs.push((atom, evidence));
            }
        }
        // Every remaining Root was produced from the child's actual immutable
        // lexical input environment. Preparation decorates that inherited use
        // environment with this inner probe token. No absent binding produces a
        // Root proof; unresolved source obligations are recorded separately.
        dependent |= count > matched;
        let rebased = self.retained_rebase(composition, recipe, inputs, depth)?;
        Ok((rebased, dependent))
    }

    /// Eager composition of any recipe: every atom rooted at a child formal is
    /// rebased through `guard_projected_input`, the projector candidate
    /// projection uses; other atoms are ambient. This is the semantic owner
    /// of composition; deferred nodes denote its result.
    fn retained_compose_eager(
        &mut self,
        composition: Composition,
        depth: usize,
        token: super::uses::Token,
    ) -> Result<(RecipeId, bool)> {
        let recipe = composition.inner;
        let original = self.retained_materialize(recipe)?;
        let count = self.guard_proofs.set_len(original);
        let formals = self.composition_formals(composition);
        let caller = ProjectionCaller {
            context: super::reference_uses::UseContext {
                token: composition.token,
                environment: composition.environment,
            },
            semantic: composition.semantic,
            site: composition.site,
        };
        let atoms = self.guard_proofs.set_atoms(original);
        self.store.counters.support_rebase_slots += atoms.len() as u64;
        let mut matched = 0;
        let mut dependent = false;
        let mut inputs = Vec::new();
        for atom in atoms {
            let (root, structural) = self.guard_proofs.path_root(atom.path);
            if !formals.contains(&root) {
                continue;
            }
            matched += 1;
            // Every child formal is bound by preparation. Require that binding for
            // structural atoms too, so neither kind can fall back to a probe token.
            let bound = self
                .use_binding(composition.environment, root)?
                .ok_or_else(|| Failure::new("E_INTERNAL", "bound support input has no use"))?;
            let argument = if structural {
                self.store.counters.support_structural_atoms += 1;
                self.guard_projected_input(atom.path, caller, depth + 1)?
            } else {
                bound
            };
            let evidence = atom.facet.project(&self.uses.get(argument));
            dependent |= self.uses.contains(evidence, token, &mut self.store)?;
            inputs.push((atom, evidence));
        }
        dependent |= count > matched;
        let rebased = self.retained_rebase(composition, recipe, inputs, depth)?;
        Ok((rebased, dependent))
    }

    fn retained_rebase(
        &mut self,
        composition: Composition,
        recipe: RecipeId,
        inputs: Vec<(Atom, super::uses::EvidenceId)>,
        depth: usize,
    ) -> Result<RecipeId> {
        // Binding lookups above may lazily add markers. Move the completed map
        // for this abstraction instead of copying its growing prefix per call.
        let seed = composition.parent_seed as usize;
        let markers = std::mem::take(&mut self.guard_proofs.seeds[seed].markers);
        let mut memo = map();
        let replacements = inputs
            .into_iter()
            .map(|(atom, evidence)| {
                self.abstract_guard_proof(evidence, &markers, &mut memo, depth + 1)
                    .map(|mapped| (atom, mapped))
            })
            .collect::<std::result::Result<Vec<_>, _>>();
        self.guard_proofs.seeds[seed].markers = markers;
        let rebased = self.guard_proofs.rebase_recipe(recipe, &replacements?);
        self.sync_retained_set_metrics();
        Ok(rebased)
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
