//! Read-only normalized proof DAG. Recipe and persistent input-set nodes share
//! one snapshot table. Each canonical SetId is visited once across all roots;
//! no per-application set flattening or semantic set operation occurs here.
use super::*;
use crate::templates::guard_proofs::{Recipe, RecipeId};
use crate::templates::recipe_sets::{SetId, SetNode};
use std::collections::BTreeMap;

pub(super) struct Recipes {
    ids: BTreeMap<RecipeId, usize>,
    sets: BTreeMap<SetId, usize>,
    pub(super) nodes: Vec<Json>,
}

impl Recipes {
    pub(super) fn new() -> Self {
        Self {
            ids: BTreeMap::new(),
            sets: BTreeMap::new(),
            nodes: Vec::new(),
        }
    }

    pub(super) fn insert(
        &mut self,
        session: &Session<'_>,
        recipe: RecipeId,
        uids: &Map<SymbolId, String>,
    ) -> usize {
        let mut pending = vec![(recipe, false)];
        while let Some((current, ready)) = pending.pop() {
            if self.ids.contains_key(&current) {
                continue;
            }
            let node = match session.guard_proofs.recipe_node(current) {
                Recipe::Set(set) => {
                    let index = self.insert_set(session, set, uids);
                    self.ids.insert(current, index);
                    continue;
                }
                // A deferred composition is observed through its materialized
                // set; an unmaterialized one is reported as deferred, never
                // materialized by this read-only observer.
                Recipe::Composed(_) => match session.guard_proofs.materialized_set(current) {
                    Some(set) => {
                        let index = self.insert_set(session, set, uids);
                        self.ids.insert(current, index);
                        continue;
                    }
                    None => json!({"kind": "deferred"}),
                },
                Recipe::Closed => json!({"kind": "closed"}),
                Recipe::Input(path, facet) => {
                    json!({"kind": "input", "path": input_path(session, path, uids), "facet": format!("{facet:?}").to_lowercase()})
                }
                Recipe::Join(left, right) => {
                    if !ready {
                        pending.push((current, true));
                        pending.push((right, false));
                        pending.push((left, false));
                        continue;
                    }
                    json!({"kind": "join", "left": self.ids[&left], "right": self.ids[&right]})
                }
            };
            self.ids.insert(current, self.nodes.len());
            self.nodes.push(node);
        }
        self.ids[&recipe]
    }

    fn insert_set(
        &mut self,
        session: &Session<'_>,
        root: SetId,
        uids: &Map<SymbolId, String>,
    ) -> usize {
        let mut pending = vec![(root, false)];
        while let Some((current, ready)) = pending.pop() {
            if self.sets.contains_key(&current) {
                continue;
            }
            let node = match session.guard_proofs.set_node(current) {
                SetNode::Empty => json!({"kind": "closed"}),
                SetNode::Atom(atom) => {
                    json!({"kind": "input", "path": input_path(session, atom.path, uids), "facet": format!("{:?}", atom.facet).to_lowercase()})
                }
                SetNode::Branch { left, right, .. } => {
                    if !ready {
                        pending.push((current, true));
                        pending.push((right, false));
                        pending.push((left, false));
                        continue;
                    }
                    json!({"kind": "join", "left": self.sets[&left], "right": self.sets[&right]})
                }
            };
            self.sets.insert(current, self.nodes.len());
            self.nodes.push(node);
        }
        self.sets[&root]
    }
}
