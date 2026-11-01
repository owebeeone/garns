//! Guard recipes address the particular binding inside an input instance. Lazy
//! projection avoids copying the instance's captured environment at each probe.
use super::guard_proofs::Facet;
use super::reference_uses::UseContext;
use super::uses::{ArgumentUse, EvidenceId, SiteId, Token, UseEnvironmentId, UseId};
use super::*;
use crate::declarations::model::SymbolId;
use crate::intern::{Map, map};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum InputPath {
    Root(SymbolId),
    Binding(u32, SymbolId),
    Element(u32, usize),
    Slice(u32, usize, usize),
    Argument(u32, usize),
    Family(u32),
    Target(u32),
    Reference(u32),
    Surface(u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct ProjectionEnvironment {
    environment: EnvironmentId,
    parent: Option<u32>,
    seed: u32,
}

pub(super) struct ProjectionSeed {
    token: Token,
    site: SiteId,
    pub markers: Map<Token, (u32, Facet)>,
    arguments: Map<u32, UseId>,
    /// Reverse of `arguments`: the path each projected argument stands for.
    pub origins: Map<UseId, u32>,
}

#[derive(Clone, Copy)]
pub(super) struct ProjectionCaller {
    pub context: UseContext,
    pub semantic: EnvironmentId,
    pub site: SiteId,
}
impl ProjectionSeed {
    pub fn new(token: Token, site: SiteId) -> Self {
        Self {
            token,
            site,
            markers: map(),
            arguments: map(),
            origins: map(),
        }
    }
}

impl<'a> Session<'a> {
    pub(super) fn guard_projection_environment(
        &mut self,
        environment: EnvironmentId,
        parent: Option<u32>,
        seed: u32,
    ) -> UseEnvironmentId {
        let source = self
            .guard_proofs
            .projections
            .intern(ProjectionEnvironment {
                environment,
                parent,
                seed,
            })
            .0;
        self.uses.projected_environment(source)
    }

    pub(super) fn use_binding(
        &mut self,
        environment: UseEnvironmentId,
        symbol: SymbolId,
    ) -> Option<UseId> {
        if let Some(argument) = self.uses.binding(environment, symbol) {
            return Some(argument);
        }
        let (source, decoration) = self.uses.projection(environment)?;
        let source = *self.guard_proofs.projections.get(source);
        let term = self.store.binding(source.environment, symbol)?;
        let path = match source.parent {
            Some(parent) => InputPath::Binding(parent, symbol),
            None => InputPath::Root(symbol),
        };
        let path = self.guard_proofs.intern_path(path).0;
        let argument = self.projected_argument(term, path, source.seed);
        let argument = self.uses.decorate_argument(argument, decoration);
        self.uses.cache_binding(environment, symbol, argument);
        Some(argument)
    }

    pub(super) fn projected_argument(&mut self, term: TermId, path: u32, seed: u32) -> UseId {
        if let Some(&argument) = self.guard_proofs.seeds[seed as usize].arguments.get(&path) {
            argument
        } else {
            let evidence = self.projected_facet(seed, path, Facet::Value);
            let kind_evidence = self.projected_facet(seed, path, Facet::Kind);
            let type_evidence = self.projected_facet(seed, path, Facet::Type);
            let validity_evidence = self.projected_facet(seed, path, Facet::Validity);
            let shape_evidence = self.projected_facet(seed, path, Facet::Shape);
            let member_evidence = self.projected_facet(seed, path, Facet::Member);
            let environment = self
                .projected_member_environment(term)
                .map(|environment| self.guard_projection_environment(environment, Some(path), seed))
                .unwrap_or(self.uses.empty_environment());
            let pack = self.projected_argument_pack(term, path, seed);
            let site = self.guard_proofs.seeds[seed as usize].site;
            let argument = self.uses.derived(ArgumentUse {
                term,
                site,
                evidence,
                kind_evidence,
                type_evidence,
                validity_evidence,
                shape_evidence,
                member_evidence,
                environment,
                pack,
                family: None,
                target: None,
            });
            self.guard_proofs.seeds[seed as usize]
                .arguments
                .insert(path, argument);
            self.guard_proofs.seeds[seed as usize]
                .origins
                .insert(argument, path);
            argument
        }
    }

    fn projected_facet(&mut self, seed: u32, path: u32, facet: Facet) -> EvidenceId {
        let marker = self.substitution.fresh_token();
        self.guard_proofs.seeds[seed as usize]
            .markers
            .insert(marker, (path, facet));
        let token = self.guard_proofs.seeds[seed as usize].token;
        let marker = self.uses.token(marker);
        let token = self.uses.token(token);
        self.uses.join(marker, token)
    }

    fn projected_member_environment(&mut self, term: TermId) -> Option<EnvironmentId> {
        let term = self.store.unalias(term);
        if let Some(&environment) = self.guard_proofs.member_environments.get(&term) {
            return environment;
        }
        let result = match *self.store.term(term) {
            Term::Declared { reference, .. } => self.projected_member_environment(reference),
            Term::Surface(inner) => self.projected_member_environment(inner),
            Term::Nominal { symbol, .. } => Some(self.store.owned_environment(
                self.store.empty_environment(),
                symbol,
                Vec::new(),
            )),
            Term::Bound {
                symbol,
                environment,
                ..
            }
            | Term::Family {
                symbol,
                environment,
                ..
            } => Some(
                self.store
                    .owned_environment(environment, symbol, Vec::new()),
            ),
            Term::Application { .. } => self
                .selected
                .get(&term)
                .map(|&(_, environment)| environment),
            _ => None,
        };
        self.guard_proofs.member_environments.insert(term, result);
        result
    }

    fn projected_structural_child(
        &mut self,
        parent: ArgumentUse,
        term: TermId,
        step: fn(u32) -> InputPath,
    ) -> UseId {
        if let Some((source, decoration)) = self.uses.projection(parent.environment) {
            let source = *self.guard_proofs.projections.get(source);
            if let Some(path) = source.parent {
                let path = self.guard_proofs.intern_path(step(path)).0;
                let argument = self.projected_argument(term, path, source.seed);
                return self.uses.decorate_argument(argument, decoration);
            }
        }
        self.fallback_argument(term, parent.site, parent.evidence)
    }

    /// The use of an application argument's `index`-th actual, from the use
    /// of the application: the binding its projection environment gives the
    /// family formal, or a fallback carrying the whole argument's evidence.
    /// One rule for the projector's `Argument` step and formal member reads.
    pub(super) fn argument_child_use(&mut self, parent: UseId, index: usize) -> Result<UseId> {
        let parent = self.uses.get(parent);
        let Term::Application {
            family, arguments, ..
        } = *self.store.term(self.store.unalias(parent.term))
        else {
            return Err(Failure::new(
                "E_INTERNAL",
                "capture lost its applied argument",
            ));
        };
        let Term::Family { signature, .. } = *self.store.term(self.store.unalias(family)) else {
            return Err(Failure::new(
                "E_INTERNAL",
                "capture lost its family signature",
            ));
        };
        let symbol = self.store.signature_of(signature).formals[index].symbol;
        let term = self.store.element(arguments, index).unwrap();
        Ok(self
            .use_binding(parent.environment, symbol)
            .unwrap_or_else(|| self.fallback_argument(term, parent.site, parent.evidence)))
    }

    pub(super) fn guard_projected_input(
        &mut self,
        path: u32,
        caller: ProjectionCaller,
        depth: usize,
    ) -> Result<UseId> {
        let environment = caller.context.environment;
        let key = (path, environment, caller.semantic, caller.context.token);
        if let Some(&argument) = self.guard_proofs.projected_inputs.get(&key) {
            return Ok(argument);
        }
        self.store.frame(depth)?;
        let argument = match *self.guard_proofs.paths.get(path) {
            InputPath::Root(symbol) => self.use_binding(environment, symbol).or_else(|| {
                let term = self.store.binding(caller.semantic, symbol)?;
                let token = self.uses.token(caller.context.token);
                let evidence = self
                    .uses
                    .join(token, self.uses.environment_evidence(environment));
                Some(self.uses.argument(term, caller.site, evidence))
            }),
            InputPath::Binding(parent, symbol) => {
                let parent = self.guard_projected_input(parent, caller, depth + 1)?;
                let parent = self.uses.get(parent);
                self.use_binding(parent.environment, symbol).or_else(|| {
                    // A root module formal can arrive without an instance-use
                    // frame. Its unseen bindings depend on that whole argument.
                    // Explicit captured bindings above always win over fallback.
                    let semantic = self.projected_member_environment(parent.term)?;
                    let term = self.store.binding(semantic, symbol)?;
                    Some(self.fallback_argument(term, parent.site, parent.evidence))
                })
            }
            InputPath::Element(parent, index) => {
                let parent = self.guard_projected_input(parent, caller, depth + 1)?;
                let parent = self.uses.get(parent);
                if let Some(pack) = parent.pack {
                    self.use_element(pack, index)
                } else if let Term::Pack(pack) = *self.store.term(self.store.unalias(parent.term)) {
                    self.store
                        .element(pack, index)
                        .map(|term| self.uses.argument(term, parent.site, parent.evidence))
                } else if let Some(&term) = self
                    .guard_proofs
                    .element_terms
                    .get(&(self.store.unalias(parent.term), index))
                {
                    Some(self.uses.argument(term, parent.site, parent.evidence))
                } else {
                    None
                }
            }
            InputPath::Slice(parent, start, end) => {
                let parent = self.guard_projected_input(parent, caller, depth + 1)?;
                let parent = self.uses.get(parent);
                let Term::Pack(terms) = *self.store.term(self.store.unalias(parent.term)) else {
                    return Err(Failure::new(
                        "E_INTERNAL",
                        "guard slice lost its semantic pack",
                    ));
                };
                let terms = self.store.slice(terms, start, end);
                let term = self.store.intern(Term::Pack(terms));
                let pack = parent.pack.map(|pack| {
                    let pack = self.uses.slice(pack, start, end);
                    self.reanchor_projected_slice(pack, term)
                });
                let evidence = if let Some(pack) = pack {
                    self.use_pack_evidence(pack)?
                } else {
                    parent.evidence
                };
                let evidence = self.uses.join(evidence, parent.shape_evidence);
                let argument = self.uses.argument(term, parent.site, evidence);
                let argument = self.uses.get(argument);
                Some(self.uses.derived(ArgumentUse {
                    pack,
                    kind_evidence: parent.kind_evidence,
                    validity_evidence: parent.validity_evidence,
                    shape_evidence: parent.shape_evidence,
                    ..argument
                }))
            }
            InputPath::Argument(parent, index) => {
                let parent = self.guard_projected_input(parent, caller, depth + 1)?;
                Some(self.argument_child_use(parent, index)?)
            }
            InputPath::Family(parent) => {
                let parent = self.guard_projected_input(parent, caller, depth + 1)?;
                let parent = self.uses.get(parent);
                if let Some(link) = parent.family {
                    Some(self.uses.follow(link))
                } else {
                    let Term::Application { family, .. } =
                        *self.store.term(self.store.unalias(parent.term))
                    else {
                        return Err(Failure::new("E_INTERNAL", "capture lost its constructor"));
                    };
                    Some(self.projected_structural_child(parent, family, InputPath::Family))
                }
            }
            InputPath::Target(parent) => {
                let parent = self.guard_projected_input(parent, caller, depth + 1)?;
                let parent = self.uses.get(parent);
                if let Some(link) = parent.target {
                    Some(self.uses.follow(link))
                } else {
                    let Term::Declared { target, .. } =
                        *self.store.term(self.store.unalias(parent.term))
                    else {
                        return Err(Failure::new(
                            "E_INTERNAL",
                            "capture lost its declared target",
                        ));
                    };
                    Some(self.projected_structural_child(parent, target, InputPath::Target))
                }
            }
            InputPath::Reference(parent) | InputPath::Surface(parent) => {
                let parent = self.guard_projected_input(parent, caller, depth + 1)?;
                let parent = self.uses.get(parent);
                let (term, step): (_, fn(u32) -> InputPath) =
                    match *self.store.term(self.store.unalias(parent.term)) {
                        Term::Declared { reference, .. } => (reference, InputPath::Reference),
                        Term::Surface(inner) => (inner, InputPath::Surface),
                        _ => {
                            return Err(Failure::new(
                                "E_INTERNAL",
                                "capture lost its reference wrapper",
                            ));
                        }
                    };
                let environment =
                    if let Some((source, decoration)) = self.uses.projection(parent.environment) {
                        let source = *self.guard_proofs.projections.get(source);
                        if let Some(path) = source.parent {
                            let path = self.guard_proofs.intern_path(step(path)).0;
                            let environment = self.guard_projection_environment(
                                source.environment,
                                Some(path),
                                source.seed,
                            );
                            self.uses.decorate_environment(environment, decoration)
                        } else {
                            parent.environment
                        }
                    } else {
                        parent.environment
                    };
                Some(self.uses.derived(ArgumentUse {
                    term,
                    environment,
                    ..parent
                }))
            }
        };
        let argument = argument
            .ok_or_else(|| Failure::new("E_INTERNAL", "guard proof lost its bound input use"))?;
        self.guard_proofs.projected_inputs.insert(key, argument);
        Ok(argument)
    }

    pub(super) fn guard_projection_environment_eligible(
        &mut self,
        environment: EnvironmentId,
        depth: usize,
    ) -> bool {
        if let Some(&eligible) = self.guard_proofs.eligible_environments.get(&environment) {
            return eligible;
        }
        if self.store.frame(depth).is_err() {
            return false;
        }
        self.guard_proofs
            .eligible_environments
            .insert(environment, false);
        let eligible = self
            .store
            .bindings(environment)
            .to_vec()
            .into_iter()
            .all(|(_, term)| self.guard_projection_term_eligible(term, depth + 1))
            && self
                .store
                .parent_environment(environment)
                .is_none_or(|parent| self.guard_projection_environment_eligible(parent, depth + 1));
        self.guard_proofs
            .eligible_environments
            .insert(environment, eligible);
        eligible
    }

    pub(super) fn guard_projection_term_eligible(&mut self, term: TermId, depth: usize) -> bool {
        if let Some(&eligible) = self.guard_proofs.eligible_terms.get(&term) {
            return eligible;
        }
        if self.store.frame(depth).is_err() {
            return false;
        }
        self.guard_proofs.eligible_terms.insert(term, false);
        let eligible = match *self.store.term(term) {
            Term::Constant { .. } => true,
            Term::Nominal { .. } => true,
            Term::Alias { target, .. } => self.guard_projection_term_eligible(target, depth + 1),
            Term::Declared {
                reference, target, ..
            } => {
                self.guard_projection_term_eligible(reference, depth + 1)
                    && self.guard_projection_term_eligible(target, depth + 1)
            }
            Term::Family { environment, .. } | Term::Bound { environment, .. } => {
                self.guard_projection_environment_eligible(environment, depth + 1)
            }
            Term::Application {
                family, arguments, ..
            } => {
                self.guard_projection_term_eligible(family, depth + 1)
                    && (0..self.store.len(arguments)).all(|index| {
                        self.guard_projection_term_eligible(
                            self.store.element(arguments, index).unwrap(),
                            depth + 1,
                        )
                    })
            }
            Term::Pack(pack) => self.guard_projection_pack_eligible(pack, depth + 1),
            _ => false,
        };
        self.guard_proofs.eligible_terms.insert(term, eligible);
        eligible
    }
}
