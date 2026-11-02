//! Exact materialization over the shared set DAG. Only context-independent
//! direct-element subtrees are cached. Interface/nested atoms retain the eager
//! projector and are excluded from every globally cached ancestor.
use super::super::recipe_sets::SetNode;
use super::super::uses::{EvidenceId, UsePackId};
use super::*;
use crate::declarations::model::SymbolId;
use crate::intern::Map;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

#[derive(Clone, PartialEq, Eq, Hash)]
struct Segment {
    start: usize,
    // The final affine tail has no cutoff; required input length is validated
    // separately on every cache hit. Earlier cutoffs are part of the function.
    end: Option<usize>,
    image: Image,
}
#[derive(Clone, PartialEq, Eq, Hash)]
enum Image {
    Closed,
    Projected {
        parent: u32,
        offset: usize,
        decoration: RecipeId,
    },
}
#[derive(Clone, PartialEq, Eq, Hash)]
struct Transform {
    symbol: SymbolId,
    segments: Vec<Segment>,
}
#[derive(Default)]
pub(crate) struct State {
    transforms: Vec<Rc<Transform>>,
    transform_hashes: Map<u64, Vec<u32>>,
    // Descriptor storage is counted separately from reusable subtree entries.
    images: Map<(u32, SetId), (SetId, usize)>,
}
#[derive(Clone, Copy)]
struct Mapped {
    set: SetId,
    required: usize,
    reusable: bool,
}

impl Session<'_> {
    fn exact_abstract(&mut self, proof: EvidenceId, composition: Composition) -> Result<RecipeId> {
        let index = composition.parent_seed as usize;
        let markers = std::mem::take(&mut self.guard_proofs.seeds[index].markers);
        let result = self.abstract_guard_proof(proof, &markers, &mut map(), 0);
        self.guard_proofs.seeds[index].markers = markers;
        result
    }
    fn exact_segments(
        &mut self,
        pack: UsePackId,
        composition: Composition,
        start: usize,
        segments: &mut Vec<Segment>,
    ) -> Result<bool> {
        self.store.counters.composition_map_steps += 1;
        if let Some((a, b)) = self.uses.pack_parts(pack) {
            let split = start
                .checked_add(self.uses.len(a))
                .ok_or_else(|| Failure::new("E_INTERNAL", "projection length overflow"))?;
            return Ok(self.exact_segments(a, composition, start, segments)?
                && self.exact_segments(b, composition, split, segments)?);
        }
        let image = if self.uses.closed_pack_projector(pack) {
            Image::Closed
        } else if let Some((mut parent, mut offset, decoration)) =
            self.pack_element_origin(pack, composition.parent_seed)
        {
            // Element(Slice(p,a,b),i) normalizes to Element(p,a+i).
            while let InputPath::Slice(base, at, _) = *self.guard_proofs.paths.get(parent) {
                self.store.counters.composition_map_steps += 1;
                offset = offset
                    .checked_add(at)
                    .ok_or_else(|| Failure::new("E_INTERNAL", "projection offset overflow"))?;
                parent = base;
            }
            Image::Projected {
                parent,
                offset,
                decoration: self.exact_abstract(decoration, composition)?,
            }
        } else {
            return Ok(false);
        };
        let end = start
            .checked_add(self.uses.len(pack))
            .ok_or_else(|| Failure::new("E_INTERNAL", "projection length overflow"))?;
        segments.push(Segment {
            start,
            end: Some(end),
            image,
        });
        Ok(true)
    }
    fn exact_transform(
        &mut self,
        composition: Composition,
    ) -> Result<Option<(u32, Rc<Transform>, usize)>> {
        self.store.counters.composition_map_steps += 1;
        let formals = self.composition_formals(composition);
        // Fixed formals are projected by exact_leaf in the current caller.
        // Only direct elements of this pack participate in cached images;
        // mixed ancestors remain nonreusable. A fixed prefix must not force
        // every shared pack subtree back through eager materialization.
        let mut pack_formal = None;
        for &symbol in &formals {
            self.store.counters.composition_map_steps += 1;
            if matches!(&self.core.symbol(symbol).entity, crate::declarations::model::Entity::Formal(view) if view.role == crate::declarations::model::FormalRole::Pack)
            {
                if pack_formal.replace(symbol).is_some() {
                    return Ok(None);
                }
            }
        }
        let Some(symbol) = pack_formal else {
            return Ok(None);
        };
        let Some(argument) = self.use_binding(composition.environment, symbol)? else {
            return Ok(None);
        };
        let argument = self.uses.get(argument);
        if !matches!(
            self.store.term(self.store.unalias(argument.term)),
            Term::Pack(_)
        ) {
            return Ok(None);
        }
        let Some(pack) = argument.pack else {
            return Ok(None);
        };
        let length = self.uses.len(pack);
        let mut segments = Vec::new();
        if !self.exact_segments(pack, composition, 0, &mut segments)? {
            return Ok(None);
        }
        if let Some(last) = segments.last_mut() {
            last.end = None;
        }
        self.store.counters.composition_map_steps += segments.len() as u64;
        let transform = Transform { symbol, segments };
        let mut hasher = DefaultHasher::new();
        transform.symbol.hash(&mut hasher);
        transform.segments.len().hash(&mut hasher);
        for segment in &transform.segments {
            self.store.counters.composition_map_hashing += 1;
            segment.hash(&mut hasher);
        }
        let hash = hasher.finish();
        if let Some(candidates) = self.guard_proofs.exact_maps.transform_hashes.get(&hash) {
            for &id in candidates {
                self.store.counters.composition_map_comparisons += 1;
                let found = &self.guard_proofs.exact_maps.transforms[id as usize];
                if found.symbol != transform.symbol
                    || found.segments.len() != transform.segments.len()
                {
                    continue;
                }
                let mut same = true;
                for (a, b) in found.segments.iter().zip(&transform.segments) {
                    self.store.counters.composition_map_comparisons += 1;
                    if a != b {
                        same = false;
                        break;
                    }
                }
                if same {
                    return Ok(Some((id, found.clone(), length)));
                }
            }
        }
        let id = u32::try_from(self.guard_proofs.exact_maps.transforms.len())
            .expect("projection transform capacity");
        let transform = Rc::new(transform);
        self.store.counters.composition_map_descriptors += 1;
        self.store.counters.composition_map_segments += transform.segments.len() as u64;
        self.guard_proofs
            .exact_maps
            .transforms
            .push(transform.clone());
        self.guard_proofs
            .exact_maps
            .transform_hashes
            .entry(hash)
            .or_default()
            .push(id);
        Ok(Some((id, transform, length)))
    }

    fn exact_leaf(&mut self, atom: Atom, composition: Composition) -> Result<SetId> {
        self.store.counters.composition_materialized_atoms += 1;
        self.store.counters.support_rebase_slots += 1;
        let (root, structural) = self.guard_proofs.path_root(atom.path);
        if !self.composition_formals(composition).contains(&root) {
            return Ok(self.guard_proofs.atom_set(atom));
        }
        if structural {
            self.store.counters.support_structural_atoms += 1;
        }
        let caller = ProjectionCaller {
            context: super::super::reference_uses::UseContext {
                token: composition.token,
                environment: composition.environment,
            },
            semantic: composition.semantic,
            site: composition.site,
        };
        let argument = self.guard_projected_input(atom.path, caller, 0)?;
        let evidence = atom.facet.project(&self.uses.get(argument));
        let recipe = self.exact_abstract(evidence, composition)?;
        self.retained_materialize(recipe)
    }
    fn exact_element(
        &mut self,
        atom: Atom,
        transform: &Transform,
    ) -> Result<Option<(SetId, usize)>> {
        let InputPath::Element(root, index) = *self.guard_proofs.paths.get(atom.path) else {
            return Ok(None);
        };
        if *self.guard_proofs.paths.get(root) != InputPath::Root(transform.symbol) {
            return Ok(None);
        }
        let required = index
            .checked_add(1)
            .ok_or_else(|| Failure::new("E_INTERNAL", "projection index overflow"))?;
        self.store.counters.composition_map_steps += 1;
        let segment = transform.segments.iter().find(|s| {
            self.store.counters.composition_map_steps += 1;
            index >= s.start && s.end.is_none_or(|end| index < end)
        });
        let Some(segment) = segment else {
            return Ok(None);
        };
        self.store.counters.composition_materialized_atoms += 1;
        let set = match segment.image {
            Image::Closed => self.guard_proofs.empty_set(),
            Image::Projected {
                parent,
                offset,
                decoration,
            } => {
                let at = offset
                    .checked_add(index - segment.start)
                    .ok_or_else(|| Failure::new("E_INTERNAL", "projection index overflow"))?;
                let path = self
                    .guard_proofs
                    .intern_path(InputPath::Element(parent, at))
                    .0;
                let atom = self.guard_proofs.atom_set(Atom {
                    path,
                    facet: atom.facet,
                });
                let decoration = self.retained_materialize(decoration)?;
                self.guard_proofs.union_sets(atom, decoration)
            }
        };
        Ok(Some((set, required)))
    }
    pub(super) fn retained_compose_exact_set(&mut self, composition: Composition) -> Result<SetId> {
        let original = self.guard_proofs.recipe_set(composition.inner);
        let Some((id, transform, length)) = self.exact_transform(composition)? else {
            self.store.counters.composition_materialized_atoms +=
                u64::from(self.guard_proofs.set_len(original));
            let (recipe, _) = self.retained_compose_eager(composition, 0, composition.token)?;
            return self.retained_materialize(recipe);
        };
        let mut local = map();
        let mut pending = vec![(original, false)];
        while let Some((current, ready)) = pending.pop() {
            self.store.counters.composition_map_steps += 1;
            if local.contains_key(&current) {
                continue;
            }
            if let Some(&(set, required)) = self.guard_proofs.exact_maps.images.get(&(id, current))
            {
                self.store.counters.composition_map_steps += 1;
                if required <= length {
                    self.store.counters.composition_map_hits += 1;
                    local.insert(
                        current,
                        Mapped {
                            set,
                            required,
                            reusable: true,
                        },
                    );
                    continue;
                }
            }
            let node = self.guard_proofs.set_node(current);
            let cache_here = match node {
                SetNode::Empty => false,
                SetNode::Branch { left, right, .. } => {
                    self.guard_proofs.set_len(left) != 0 && self.guard_proofs.set_len(right) != 0
                }
                _ => true,
            };
            let mapped = match node {
                SetNode::Empty => Mapped {
                    set: current,
                    required: 0,
                    reusable: true,
                },
                SetNode::Atom(atom) => {
                    if let Some((set, required)) = self.exact_element(atom, &transform)? {
                        if required > length {
                            return Err(Failure::new(
                                "E_INTERNAL",
                                "proof element exceeds input length",
                            ));
                        }
                        Mapped {
                            set,
                            required,
                            reusable: true,
                        }
                    } else {
                        Mapped {
                            set: self.exact_leaf(atom, composition)?,
                            required: 0,
                            reusable: false,
                        }
                    }
                }
                SetNode::Branch { left, right, .. } => {
                    if !ready {
                        pending.push((current, true));
                        pending.push((right, false));
                        pending.push((left, false));
                        continue;
                    }
                    let a: Mapped = local[&left];
                    let b: Mapped = local[&right];
                    Mapped {
                        set: self.guard_proofs.union_sets(a.set, b.set),
                        required: a.required.max(b.required),
                        reusable: a.reusable && b.reusable,
                    }
                }
            };
            if mapped.reusable && cache_here {
                if self
                    .guard_proofs
                    .exact_maps
                    .images
                    .insert((id, current), (mapped.set, mapped.required))
                    .is_none()
                {
                    self.store.counters.composition_map_entries += 1;
                }
            }
            local.insert(current, mapped);
        }
        Ok(local[&original].set)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::uses::ArgumentUse;
    use super::*;
    #[test]
    fn exact_element_cache_keeps_root_context_and_validates_shortened_inputs() {
        check_exact_element_cache(false);
        check_exact_element_cache(true);
    }

    fn check_exact_element_cache(fixed: bool) {
        crate::stack::run(8192, || {
            let parser = garns_syntax::Parser::embedded().unwrap();
            let (source, _) = parser
                .parse(if fixed {
                    "module Parent[...Ts]{} module Child[value K:Integer,...Xs]{} module Test{}"
                } else {
                    "module Parent[...Ts]{} module Child[...Xs]{} module Test{}"
                })
                .unwrap_or_else(|_| panic!("parse"));
            let docs = vec![("/p/test.garns".into(), source)];
            let mut core = crate::declarations::Core::new(&parser, &docs).unwrap();
            core.link_all();
            let file = core.file_scopes().next().unwrap().1;
            let parent = core.lookup("Parent", file).unwrap();
            let child = core.lookup("Child", file).unwrap();
            let ts = core.symbol(parent).formals[0];
            let xs = *core.symbol(child).formals.last().unwrap();
            let fixed_formal = fixed.then(|| core.symbol(child).formals[0]);
            let at = core.symbol(child).origin.node().unwrap();
            let mut s = Session::new(core, 4096).unwrap();
            let integer = s.core.intrinsic("Integer").unwrap();
            let integer = s.store.intern(Term::Nominal {
                symbol: integer,
                category: Category::Type,
            });
            let values = s.store.pack([integer, integer]);
            let term = s.store.intern(Term::Pack(values));
            let parent_env =
                s.store
                    .owned_environment(s.store.empty_environment(), parent, vec![(ts, term)]);
            let frame = s.retained_evaluation_frame(parent_env, at, file, None);
            let input = s
                .use_binding(frame.context.environment, ts)
                .unwrap()
                .unwrap();
            let view = s.uses.get(input);
            let closed = s.uses.closed();
            let root = s.guard_proofs.intern_path(InputPath::Root(xs)).0;
            let element = s.guard_proofs.intern_path(InputPath::Element(root, 1)).0;
            let a = s.guard_proofs.atom_set(Atom {
                path: element,
                facet: super::super::super::guard_proofs::Facet::Value,
            });
            let b = s.guard_proofs.atom_set(Atom {
                path: root,
                facet: super::super::super::guard_proofs::Facet::Validity,
            });
            let mut set = s.guard_proofs.union_sets(a, b);
            if let Some(formal) = fixed_formal {
                let path = s.guard_proofs.intern_path(InputPath::Root(formal)).0;
                let atom = s.guard_proofs.atom_set(Atom {
                    path,
                    facet: super::super::super::guard_proofs::Facet::Value,
                });
                set = s.guard_proofs.union_sets(set, atom);
            }
            let recipe = s.guard_proofs.recipe_from_set(set);
            let semantic =
                s.store
                    .owned_environment(s.store.empty_environment(), child, vec![(xs, term)]);
            let mut results = Vec::new();
            for validity_evidence in [closed, view.validity_evidence, closed] {
                let input = s.uses.derived(ArgumentUse {
                    validity_evidence,
                    ..view
                });
                let mut bindings = vec![(xs, input)];
                if let Some(formal) = fixed_formal {
                    let fixed = s.uses.derived(ArgumentUse {
                        evidence: validity_evidence,
                        ..view
                    });
                    bindings.push((formal, fixed));
                }
                let environment = s
                    .uses
                    .extend_environment(s.uses.empty_environment(), bindings);
                let composition = Composition {
                    inputs: None,
                    inner: recipe,
                    primary: child,
                    token: frame.context.token,
                    environment,
                    semantic,
                    site: s.use_site(at, file),
                    parent_seed: frame.seed,
                };
                let mapped = s.retained_compose_exact_set(composition).unwrap();
                let (eager, _) = s
                    .retained_compose_eager(composition, 0, frame.context.token)
                    .unwrap();
                let eager = s.guard_proofs.recipe_set(eager);
                assert_eq!(mapped, eager);
                results.push(mapped);
            }
            assert_ne!(
                results[0], results[1],
                "root context must not be borrowed from cached element images"
            );
            assert_eq!(results[0], results[2]);
            assert!(s.store.counters.composition_map_hits > 0);
            // Empty formation folds no element validity, even on a projected
            // source whose independent validity facet carries a marker.
            let empty = s.uses.slice(view.pack.unwrap(), 1, 1);
            assert_eq!(s.use_pack_validity(empty).unwrap(), closed);
            let decorated = s.uses.decorate_pack(empty, view.validity_evidence);
            assert_eq!(s.use_pack_validity(decorated).unwrap(), closed);
            // Payload Kind/Member/Value causes survive element consumption but
            // do not become the validity of a successfully formed pack.
            let element = s.uses.argument(integer, view.site, view.evidence);
            let element_view = s.uses.get(element);
            let element = s.uses.derived(ArgumentUse {
                validity_evidence: closed,
                ..element_view
            });
            let raw = s.uses.pack([element]);
            assert_eq!(s.use_pack_validity(raw).unwrap(), closed);
            assert_eq!(s.use_pack_evidence(raw).unwrap(), view.evidence);
            let retained = s.use_element(raw, 0).unwrap();
            assert_eq!(
                s.uses.get(retained).kind_evidence,
                element_view.kind_evidence
            );
            assert_eq!(
                s.uses.get(retained).member_evidence,
                element_view.member_evidence
            );
            let decorated = s.uses.decorate_pack(raw, view.validity_evidence);
            assert_eq!(
                s.use_pack_validity(decorated).unwrap(),
                view.validity_evidence
            );
            // Raw construction proves selected children. An opaque projected
            // pack instead requires its supplied parent's formation interface;
            // this remains true when a proper slice excludes a child cause.
            let (boundary, token) = s.substitution.interface();
            let v = s.uses.token(token);
            let a = s.uses.argument(integer, view.site, closed);
            let av = s.uses.get(a);
            let a = s.uses.derived(ArgumentUse {
                validity_evidence: v,
                ..av
            });
            let b = s.uses.argument(integer, view.site, closed);
            let raw_parent = s.uses.pack([a, b]);
            let raw_tail = s.uses.slice(raw_parent, 1, 2);
            let raw_proof = s.use_pack_validity(raw_tail).unwrap();
            assert_eq!(raw_proof, closed);
            let supplied = s.uses.argument(term, view.site, closed);
            let supplied_view = s.uses.get(supplied);
            let supplied = s.uses.derived(ArgumentUse {
                validity_evidence: v,
                pack: Some(raw_parent),
                ..supplied_view
            });
            let actual_env = s
                .uses
                .extend_environment(s.uses.empty_environment(), vec![(ts, supplied)]);
            let projected_tail = s.uses.slice(view.pack.unwrap(), 1, 2);
            let projected = s.use_pack_validity(projected_tail).unwrap();
            let composition = Composition {
                inputs: None,
                inner: recipe,
                primary: child,
                token,
                environment: actual_env,
                semantic: parent_env,
                site: view.site,
                parent_seed: frame.seed,
            };
            let validity_recipe = s.exact_abstract(projected, composition).unwrap();
            let caller = ProjectionCaller {
                context: super::super::super::reference_uses::UseContext {
                    token,
                    environment: actual_env,
                },
                semantic: parent_env,
                site: view.site,
            };
            let projected = s
                .instantiate_guard_proof(validity_recipe, caller, &mut map(), 0)
                .unwrap();
            assert_eq!(projected, v);
            let soft = Failure::new("E_CONSTRAINT", "supplied formation interface");
            assert!(
                !s.substitution
                    .can_reject(&soft, raw_proof, &mut s.uses, &mut s.store)
                    .unwrap()
            );
            assert!(
                s.substitution
                    .can_reject(&soft, projected, &mut s.uses, &mut s.store)
                    .unwrap()
            );
            let hard = Failure::new("E_INTERNAL", "independent failure");
            assert!(
                !s.substitution
                    .can_reject(&hard, projected, &mut s.uses, &mut s.store)
                    .unwrap()
            );
            s.substitution.leave(boundary);
            let short_pack = s.uses.slice(view.pack.unwrap(), 0, 1);
            let short_values = s.store.slice(values, 0, 1);
            let short_term = s.store.intern(Term::Pack(short_values));
            let short = s.uses.derived(ArgumentUse {
                term: short_term,
                pack: Some(short_pack),
                ..view
            });
            let environment = s
                .uses
                .extend_environment(s.uses.empty_environment(), vec![(xs, short)]);
            let composition = Composition {
                inputs: None,
                inner: recipe,
                primary: child,
                token: frame.context.token,
                environment,
                semantic,
                site: s.use_site(at, file),
                parent_seed: frame.seed,
            };
            assert!(
                s.retained_compose_exact_set(composition).is_err(),
                "cached element 1 must not fit a one-element input"
            );
            assert!(
                s.retained_compose_eager(composition, 0, frame.context.token)
                    .is_err()
            );
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        })
        .unwrap();
    }
}
