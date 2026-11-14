//! One producer per alias declaration, immutable semantic environment and effect mode.
//! Caller permissions are projections of the completed producer, never keys
//! for another evaluation of its body.
use super::super::guard_projection::ProjectionCaller;
use super::super::guard_proofs::RecipeId;
use super::super::reference_uses::{UseContext, UseFailure};
use super::super::uses::{ArgumentUse, EvidenceId, UseEnvironmentId, UseId};
use super::source_task::{Source, term};
use super::source_uses::{UseAnswer, UseOp};
use super::*;
use crate::intern::{Map, map};
use crate::templates::reference_uses::FailureCause;

pub(in crate::templates) struct Record {
    seed: u32,
    inputs: u32,
    result: std::result::Result<UseId, CachedFailure>,
}

struct CachedFailure {
    diagnostic: Diagnostic,
    cause: CachedCause,
}

enum CachedCause {
    Ordinary(EvidenceId),
    Zip(super::super::zip_failures::ZipRecipeId),
}

impl<'a> Session<'a> {
    /// A selected owner's plain alias chain can transport an ordinary creation
    /// dependency. Expressions and unselected definitions keep the pure producer.
    pub(super) fn source_alias_effects(
        &mut self,
        mut symbol: SymbolId,
        environment: EnvironmentId,
    ) -> bool {
        if self.store.environment_instance(environment).is_none() {
            return false;
        }
        let mut seen = map();
        let result = loop {
            if let Some(&known) = self.alias_creation_paths.get(&symbol) {
                break known;
            }
            if seen.insert(symbol, ()).is_some() {
                break false;
            }
            let view = self.core.symbol(symbol);
            if view.kind() != Kind::NameAlias || !view.formals.is_empty() {
                break false;
            }
            let Some(at) = view.origin.node() else {
                break false;
            };
            let Ok((rhs, scope)) = self.alias_target(symbol, at, view.scope) else {
                break false;
            };
            let Some(reference) = crate::declarations::references::spine(self.core.grammar(), rhs)
                .ok()
                .flatten()
            else {
                break false;
            };
            if !reference.steps.is_empty() {
                break false;
            }
            let Some(target) = reference
                .name
                .and_then(|name| self.core.lookup(name, scope))
            else {
                break false;
            };
            match self.core.symbol(target).kind() {
                Kind::Instance => break true,
                Kind::NameAlias => symbol = target,
                _ => break false,
            }
        };
        for (symbol, _) in seen {
            self.alias_creation_paths.insert(symbol, result);
        }
        result
    }

    pub(in crate::templates::retained_selection) fn source_alias_key(
        &mut self,
        symbol: SymbolId,
        site: u32,
        environment: EnvironmentId,
    ) -> Answer<(Source, EnvironmentId)> {
        let (at, scope) = self.syntax_nodes[site as usize];
        let (rhs, local) = self.alias_target(symbol, at, scope)?;
        let environment = if self.core.symbol(symbol).formals.is_empty() {
            self.declaration_environment(symbol, environment)
        } else {
            environment
        };
        Ok((
            Source::Alias(symbol, self.source_site(rhs, local)),
            environment,
        ))
    }
}

pub(super) async fn produce<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    symbol: SymbolId,
    site: u32,
    depth: usize,
) -> Answer<TermId> {
    if let Some(record) = host
        .borrow()
        .source_aliases
        .get(&(symbol, key.environment, key.effects))
    {
        return record
            .result
            .as_ref()
            .map(|id| host.borrow().uses.get(*id).term)
            .map_err(|error| error.diagnostic.clone());
    }
    let (frame, child) = {
        let mut s = host.borrow_mut();
        let (at, scope) = s.syntax_nodes[site as usize];
        let (rhs, local) = s.alias_target(symbol, at, scope)?;
        let frame = s.retained_evaluation_frame(key.environment, rhs, local, None);
        s.record_source_frame_owner(
            frame.context.environment,
            super::super::SourceFrameOwner::Definition {
                symbol,
                environment: key.environment,
            },
        );
        s.guard_proofs.seeds[frame.seed as usize].zip_forwarding = true;
        let child = s.source_site(rhs, local);
        s.store.counters.source_alias_bodies += 1;
        (frame, child)
    };
    let result = super::source_uses::request(
        context,
        key,
        host,
        if host.borrow().core.symbol(symbol).kind() == Kind::Type {
            UseOp::TypeReference(child)
        } else {
            UseOp::Reference(child)
        },
        key.environment,
        frame.context,
        depth + 1,
    )
    .await;
    let mut s = host.borrow_mut();
    let answer = result
        .as_ref()
        .map(|id| s.uses.get(*id).term)
        .map_err(|error| error.diagnostic.clone());
    if answer.as_ref().err().is_none_or(|error| {
        !matches!(
            error.code,
            "E_ALIAS_LIMIT" | "E_CONCEPT_LIMIT" | "E_INTERNAL"
        )
    }) {
        let mut roots: Vec<_> = s.guard_proofs.seeds[frame.seed as usize]
            .markers
            .values()
            .map(|&(path, _)| s.guard_proofs.path_root(path).0)
            .collect();
        roots.sort_unstable();
        roots.dedup();
        let inputs = s.guard_proofs.composition_inputs.intern(roots).0;
        let result = match result {
            Ok(argument) => Ok(argument),
            Err(error) => {
                let cause = match error.cause {
                    super::super::reference_uses::FailureCause::Ordinary(evidence) => {
                        CachedCause::Ordinary(evidence)
                    }
                    super::super::reference_uses::FailureCause::Zip(id) => CachedCause::Zip(
                        s.abstract_zip_failure(id, frame.seed).map_err(|error| {
                            let (at, scope) = s.syntax_nodes[site as usize];
                            s.diagnostic(error, at, scope)
                        })?,
                    ),
                };
                Err(CachedFailure {
                    diagnostic: error.diagnostic,
                    cause,
                })
            }
        };
        s.source_aliases.insert(
            (symbol, key.environment, key.effects),
            Rc::new(Record {
                seed: frame.seed,
                inputs,
                result,
            }),
        );
    }
    answer
}

pub(super) async fn consume<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    symbol: SymbolId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (source, environment) = host
        .borrow_mut()
        .source_alias_key(symbol, site, key.environment)
        .map_err(|diagnostic| UseFailure {
            diagnostic,
            cause: FailureCause::Ordinary(host.borrow().uses.closed()),
        })?;
    let result = term(context, key, host, source, environment, depth + 1).await;
    let mut s = host.borrow_mut();
    let effects = key.effects && s.source_alias_effects(symbol, environment);
    let Some(record) = s
        .source_aliases
        .get(&(symbol, environment, effects))
        .cloned()
    else {
        return Err(UseFailure {
            diagnostic: result.expect_err("unfinished alias has no result"),
            cause: FailureCause::Ordinary(s.uses.closed()),
        });
    };
    let (at, scope) = s.syntax_nodes[site as usize];
    let caller = ProjectionCaller {
        context: uc,
        semantic: environment,
        site: s.use_site(at, scope),
    };
    let parent_seed = s
        .guard_proofs
        .context_seeds
        .get(&uc.token)
        .copied()
        .or_else(|| {
            s.uses.projection(uc.environment).and_then(|(source, _)| {
                let source = *s.guard_proofs.projections.get(source);
                if let Some((projection, _)) = source.rebase {
                    s.source_alias_projections[projection as usize]
                        .as_ref()
                        .and_then(|p| p.parent_seed)
                } else if source.uniform.is_none() {
                    Some(source.seed)
                } else {
                    None
                }
            })
        });
    let index = u32::try_from(s.source_alias_projections.len()).expect("alias projection capacity");
    let mut projection = Projection {
        index,
        seed: record.seed,
        inputs: record.inputs,
        primary: symbol,
        parent_seed,
        caller,
        arguments: map(),
        environments: map(),
        abstracted: map(),
        instantiated: map(),
    };
    s.source_alias_projections.push(None);
    s.store.counters.source_alias_projections += 1;
    let result = match &record.result {
        Ok(argument) => projection
            .argument(&mut s, *argument, depth + 1)
            .map_err(|error| UseFailure {
                diagnostic: s.diagnostic(error, at, scope),
                cause: FailureCause::Ordinary(s.uses.closed()),
            }),
        Err(CachedFailure {
            diagnostic,
            cause: CachedCause::Zip(recipe),
        }) => Err(UseFailure {
            diagnostic: diagnostic.clone(),
            cause: s.project_zip_failure(*recipe, caller),
        }),
        Err(CachedFailure {
            diagnostic,
            cause: CachedCause::Ordinary(original),
        }) => {
            let evidence = projection
                .proof(&mut s, *original, depth + 1)
                .map_err(|error| UseFailure {
                    diagnostic: s.diagnostic(error, at, scope),
                    cause: FailureCause::Ordinary(s.uses.closed()),
                })?;
            Err(UseFailure {
                diagnostic: diagnostic.clone(),
                cause: FailureCause::Ordinary(evidence),
            })
        }
    };
    s.source_alias_projections[index as usize] = Some(projection);
    result
}

pub(in crate::templates) struct Projection {
    index: u32,
    seed: u32,
    inputs: u32,
    primary: SymbolId,
    parent_seed: Option<u32>,
    caller: ProjectionCaller,
    arguments: Map<UseId, UseId>,
    environments: Map<UseEnvironmentId, UseEnvironmentId>,
    abstracted: Map<EvidenceId, RecipeId>,
    instantiated: Map<RecipeId, EvidenceId>,
}

impl Projection {
    fn proof(
        &mut self,
        s: &mut Session<'_>,
        evidence: EvidenceId,
        depth: usize,
    ) -> super::super::Result<EvidenceId> {
        let recipe = if let Some(&recipe) = self.abstracted.get(&evidence) {
            recipe
        } else {
            // Borrow the completed marker table without cloning its whole
            // prefix for each facet or caller. Restore it on failure too.
            let markers = std::mem::take(&mut s.guard_proofs.seeds[self.seed as usize].markers);
            let result =
                s.abstract_guard_proof(evidence, &markers, &mut self.abstracted, depth + 1);
            s.guard_proofs.seeds[self.seed as usize].markers = markers;
            result?
        };
        if let Some(&evidence) = self.instantiated.get(&recipe) {
            return Ok(evidence);
        }
        if let Some(parent_seed) = self.parent_seed {
            // Keep a shared recipe when this caller is another canonical
            // producer. Expanding a child suffix into fresh evidence at every
            // alias boundary would make a peeling chain quadratic.
            let composition = super::super::guard_proofs::Composition {
                inner: recipe,
                inputs: Some(self.inputs),
                primary: self.primary,
                token: self.caller.context.token,
                environment: self.caller.context.environment,
                semantic: self.caller.semantic,
                site: self.caller.site,
                parent_seed,
            };
            let (rebased, dependent) =
                s.retained_compose(composition, depth + 1, self.caller.context.token)?;
            let mut evidence = s.uses.closed();
            if rebased != s.guard_proofs.closed_recipe() {
                let marker = s.substitution.fresh_token();
                s.guard_proofs.recipe_markers.insert(marker, rebased);
                evidence = s.uses.token(marker);
                // A nonclosed recipe preserves canonical causes, but it does
                // not by itself grant this candidate rejection permission.
                // Test the existing composition against the parent's token.
                let parent_token = s.guard_proofs.seeds[parent_seed as usize].token;
                let (_, parent_dependent) = if parent_token == self.caller.context.token {
                    (rebased, dependent)
                } else {
                    s.retained_compose(composition, depth + 1, parent_token)?
                };
                if parent_dependent {
                    let parent = s.uses.token(parent_token);
                    evidence = s.uses.join(evidence, parent);
                }
            }
            if dependent {
                let permission = s.uses.token(self.caller.context.token);
                evidence = s.uses.join(evidence, permission);
            }
            self.instantiated.insert(recipe, evidence);
            return Ok(evidence);
        }
        s.instantiate_guard_proof(recipe, self.caller, &mut self.instantiated, depth + 1)
    }

    fn argument(
        &mut self,
        s: &mut Session<'_>,
        original: UseId,
        depth: usize,
    ) -> super::super::Result<UseId> {
        if let Some(&id) = self.arguments.get(&original) {
            return Ok(id);
        }
        s.store.frame(depth)?;
        s.store.counters.source_alias_projection_nodes += 1;
        let value = s.uses.get(original);
        if s.uses.closed_projector(original) {
            let id = s.uses.derived(ArgumentUse {
                site: self.caller.site,
                ..value
            });
            s.uses.record_base(id, original);
            self.arguments.insert(original, id);
            return Ok(id);
        }
        let base = s.uses.undecorated(original);
        let path = s.guard_proofs.seeds[self.seed as usize]
            .origins
            .get(&base)
            .copied();
        let structural_origin = if let Some(path) = path {
            Some(s.guard_projected_input(path, self.caller, depth + 1)?)
        } else {
            None
        };
        let structural = if let Some(id) = structural_origin {
            s.uses.get(id)
        } else {
            let environment = self.environment(s, value.environment, depth + 1)?;
            let pack = if let Some(pack) = value
                .pack
                .filter(|&pack| s.uses.closed_pack_projector(pack))
            {
                Some(pack)
            } else if let Some(pack) = value.pack {
                Some(self.pack(s, pack, depth + 1)?)
            } else {
                None
            };
            let family = if let Some(link) = value.family {
                let child = s.uses.follow(link);
                let child = self.argument(s, child, depth + 1)?;
                Some(s.uses.link(child))
            } else {
                None
            };
            let target = if let Some(link) = value.target {
                let child = s.uses.follow(link);
                let child = self.argument(s, child, depth + 1)?;
                Some(s.uses.link(child))
            } else {
                None
            };
            ArgumentUse {
                environment,
                pack,
                family,
                target,
                ..value
            }
        };
        let mut facets = [s.uses.closed(); 6];
        for (evidence, facet) in facets.iter_mut().zip(super::super::rules::ALL_FACETS) {
            *evidence = self.proof(s, facet.project(&value), depth + 1)?;
        }
        let id = s.uses.derived(ArgumentUse {
            site: self.caller.site,
            evidence: facets[0],
            kind_evidence: facets[1],
            type_evidence: facets[2],
            validity_evidence: facets[3],
            shape_evidence: facets[4],
            member_evidence: facets[5],
            ..structural
        });
        if let Some(origin) = structural_origin {
            // Forwarded structures retain their input identity. The common
            // base recorder propagates a closed certificate only when every
            // projected facet and structural link actually remain closed.
            s.uses.record_base(id, origin);
        }
        self.arguments.insert(original, id);
        Ok(id)
    }

    fn pack(
        &mut self,
        s: &mut Session<'_>,
        original: super::super::uses::UsePackId,
        depth: usize,
    ) -> super::super::Result<super::super::uses::UsePackId> {
        // An input region is already represented by the caller's shared pack
        // view. Project its root once and forward the range, not every element.
        if let Some((parent, start, decoration)) = s.pack_element_origin(original, self.seed) {
            let parent = s.guard_projected_input(parent, self.caller, depth + 1)?;
            if let Some(pack) = s.uses.get(parent).pack {
                let end = start
                    .checked_add(s.uses.len(original))
                    .ok_or_else(|| Failure::new("E_INTERNAL", "alias pack range overflow"))?;
                if end > s.uses.len(pack) {
                    return Err(Failure::new(
                        "E_INTERNAL",
                        "alias pack projection changed length",
                    ));
                }
                let pack = s.uses.slice(pack, start, end);
                let decoration = self.proof(s, decoration, depth + 1)?;
                return Ok(s.uses.decorate_pack(pack, decoration));
            }
        }
        let mut items = Vec::with_capacity(s.uses.len(original));
        for index in 0..s.uses.len(original) {
            let child = s
                .use_element(original, index)
                .expect("completed alias pack");
            items.push(self.argument(s, child, depth + 1)?);
        }
        Ok(s.uses.pack(items))
    }

    fn environment(
        &mut self,
        s: &mut Session<'_>,
        original: UseEnvironmentId,
        depth: usize,
    ) -> super::super::Result<UseEnvironmentId> {
        if original == s.uses.empty_environment() {
            return Ok(original);
        }
        if let Some(&id) = self.environments.get(&original) {
            return Ok(id);
        }
        s.store.frame(depth)?;
        let source = s
            .guard_proofs
            .projections
            .intern(super::super::guard_projection::ProjectionEnvironment {
                environment: s.store.empty_environment(),
                parent: None,
                seed: self.seed,
                rebase: Some((self.index, original)),
                uniform: None,
            })
            .0;
        let id = s.uses.projected_environment(source);
        self.environments.insert(original, id);
        Ok(id)
    }
}

impl Session<'_> {
    pub(in crate::templates) fn source_alias_binding(
        &mut self,
        projection: u32,
        original: UseEnvironmentId,
        symbol: SymbolId,
    ) -> super::super::Result<Option<UseId>> {
        let Some(argument) = self.use_binding(original, symbol)? else {
            return Ok(None);
        };
        let mut state = self.source_alias_projections[projection as usize]
            .take()
            .expect("alias projections form an acyclic result graph");
        let result = state.argument(self, argument, 0);
        self.source_alias_projections[projection as usize] = Some(state);
        result.map(Some)
    }
}
