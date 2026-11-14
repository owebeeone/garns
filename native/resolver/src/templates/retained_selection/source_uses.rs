//! Causal source dependencies in the same Runtime as selection. A request owns
//! its immutable semantic/use contexts; no ambient borrow survives a suspension.
use super::super::reference_uses::{UseContext, UseFailure};
use super::super::uses::{ArgumentUse, UseId};
use super::source_task::{Source, term};
use super::*;
use crate::declarations::model::Entity;
use crate::declarations::references::{Step, spine};
use crate::templates::reference_uses::FailureCause;
use garns_values::ConstantType;

pub(super) mod application;
mod builtin;
mod constructors;
pub(super) mod description;
mod indexed;
mod recovery;
mod scalar;
mod structural;
mod type_reference;
pub(in crate::templates) type UseAnswer = std::result::Result<UseId, UseFailure>;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::templates) enum UseOp {
    Reference(u32),
    TypeReference(u32),
    Probe(u32),
    Describe(u32),
    Prefix(u32, u32),
    Replay(TermId, u32),
    Symbol(SymbolId, u32),
    Alias(SymbolId, u32),
    Member(UseId, u32, u32),
    Apply(UseId, u32),
    Construct(UseId, u32),
    /// A plain source consumer needs the term, not caller proof projection.
    ApplyTerm(UseId, u32),
    ApplyFormed(UseId, PackId, super::super::uses::UsePackId, u32),
    Form(u32, Option<ConstantType>),
}
impl UseOp {
    pub(in crate::templates) fn site(self) -> u32 {
        match self {
            Self::Probe(s)
            | Self::Describe(s)
            | Self::Prefix(s, _)
            | Self::Replay(_, s)
            | Self::TypeReference(s)
            | Self::Reference(s)
            | Self::Symbol(_, s)
            | Self::Alias(_, s)
            | Self::ApplyFormed(_, _, _, s)
            | Self::Member(_, _, s)
            | Self::Construct(_, s)
            | Self::Apply(_, s)
            | Self::ApplyTerm(_, s)
            | Self::Form(s, _) => s,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::templates) struct Demand {
    pub operation: UseOp,
    pub context: UseContext,
}

pub(super) async fn request<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    operation: UseOp,
    environment: EnvironmentId,
    use_context: UseContext,
    depth: usize,
) -> UseAnswer {
    let result = super::source_task::request(
        context,
        key,
        host,
        Source::Causal(Demand {
            operation,
            context: use_context,
        }),
        environment,
        depth,
    )
    .await
    .map_err(|diagnostic| UseFailure {
        diagnostic,
        cause: FailureCause::Ordinary(host.borrow().uses.closed()),
    })?;
    let Output::Use(result) = result.as_ref() else {
        unreachable!()
    };
    result.clone()
}
pub(super) fn failure(
    session: &Session<'_>,
    site: u32,
    code: &'static str,
    message: impl Into<String>,
) -> UseFailure {
    let (at, scope) = session.syntax_nodes[site as usize];
    UseFailure {
        diagnostic: session.diagnostic(Failure::new(code, message), at, scope),
        cause: FailureCause::Ordinary(session.uses.closed()),
    }
}
pub(super) async fn run<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    jobs: &Jobs<'a>,
    demand: Demand,
    depth: usize,
) -> UseAnswer {
    let uc = demand.context;
    let site = demand.operation.site();
    match demand.operation {
        UseOp::TypeReference(_) => {
            type_reference::resolve(context, key, host, site, uc, depth).await
        }
        UseOp::Describe(_) => unreachable!("description has a typed scheduler output"),
        UseOp::Probe(_) => probe(context, key, host, site, uc, depth).await,
        UseOp::Replay(pattern, _) => replay(context, key, host, pattern, site, uc, depth).await,
        UseOp::Reference(_) | UseOp::Prefix(_, _) => {
            let (_at, _scope, view) = {
                let s = host.borrow();
                let (at, scope) = s.syntax_nodes[site as usize];
                let view = spine(s.core.grammar(), at)
                    .map_err(|e| failure(&s, site, "E_INTERNAL", e.message))?;
                (at, scope, view)
            };
            let Some(mut view) = view else {
                return scalar::evaluate(context, key, host, jobs, site, uc, None, depth).await;
            };
            if let UseOp::Prefix(_, steps) = demand.operation {
                view.steps.truncate(steps as usize);
            }
            if view
                .steps
                .iter()
                .any(|s| matches!(s, Step::PackIndex { .. }))
            {
                return indexed::evaluate(context, key, host, &view, site, uc, depth).await;
            }
            segment(
                context,
                key,
                host,
                &view,
                &view.steps,
                None,
                site,
                uc,
                depth,
            )
            .await
        }
        UseOp::Form(_, expected) => {
            let reference = {
                let s = host.borrow();
                spine(s.core.grammar(), s.syntax_nodes[site as usize].0)
                    .ok()
                    .flatten()
                    .is_some_and(|view| view.name.is_some() || !view.steps.is_empty())
            };
            if reference {
                let id = request(
                    context,
                    key,
                    host,
                    UseOp::Reference(site),
                    key.environment,
                    uc,
                    depth + 1,
                )
                .await?;
                let concept = {
                    let s = host.borrow();
                    matches!(s.store.term(s.store.unalias(s.uses.get(id).term)),
                        Term::Family { symbol, .. } if s.core.symbol(*symbol).kind() == Kind::Concept)
                };
                let id = if concept {
                    let (terms, pack) = {
                        let mut s = host.borrow_mut();
                        (s.store.pack([]), s.uses.pack([]))
                    };
                    request(
                        context,
                        key,
                        host,
                        UseOp::ApplyFormed(id, terms, pack, site),
                        key.environment,
                        uc,
                        depth + 1,
                    )
                    .await?
                } else {
                    id
                };
                let s = host.borrow();
                let actual = s.store.unalias(s.uses.get(id).term);
                if matches!(s.store.term(actual), Term::Bound { symbol, .. } | Term::Nominal { symbol, .. } if s.core.symbol(*symbol).kind() == Kind::Value)
                {
                    let mut runtime = failure(
                        &s,
                        site,
                        "E_CONSTANT_RUNTIME",
                        "runtime value is not a compile-time constant",
                    );
                    runtime.cause = FailureCause::Ordinary(s.uses.get(id).evidence);
                    return Err(runtime);
                }
                if matches!(
                    s.store.term(s.store.unalias(s.uses.get(id).term)),
                    Term::Pack(_) | Term::DependentPack(_)
                ) {
                    return Err(failure(
                        &s,
                        site,
                        "E_PACK_UNEXPANDED",
                        "a pack name must be expanded",
                    ));
                }
                Ok(id)
            } else {
                scalar::evaluate(context, key, host, jobs, site, uc, expected, depth).await
            }
        }
        UseOp::Alias(symbol, _) => {
            super::source_alias::consume(context, key, host, symbol, site, uc, depth).await
        }
        UseOp::Symbol(symbol, _) => symbol_use(context, key, host, symbol, site, uc, depth).await,
        UseOp::Member(receiver, name, _) => {
            member_use(context, key, host, receiver, name, site, uc, depth).await
        }
        UseOp::ApplyFormed(receiver, terms, formed, _) => {
            application::apply(
                context,
                key,
                host,
                jobs,
                receiver,
                site,
                uc,
                depth,
                Some((terms, formed)),
                false,
            )
            .await
        }
        UseOp::ApplyTerm(receiver, _) => {
            application::apply(
                context, key, host, jobs, receiver, site, uc, depth, None, true,
            )
            .await
        }
        UseOp::Construct(receiver, _) => {
            constructors::apply(context, key, host, receiver, site, uc, depth).await
        }
        UseOp::Apply(receiver, _) => {
            application::apply(
                context, key, host, jobs, receiver, site, uc, depth, None, false,
            )
            .await
        }
    }
}
async fn symbol_use<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    symbol: SymbolId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (kind, authored, formals, local, role) = {
        let mut s = host.borrow_mut();
        let v = s.core.symbol(symbol);
        let role = match &v.entity {
            Entity::Formal(f) => Some((f.role, f.constraint, f.constraint_scope)),
            _ => None,
        };
        let values = (
            v.kind(),
            v.origin.node().is_some(),
            !v.formals.is_empty(),
            role,
        );
        let local = s.declaration_environment(symbol, key.environment);
        (values.0, values.1, values.2, local, values.3)
    };
    if kind == Kind::Instance && !key.effects {
        // Canonical aliases and probes cannot inherit ordinary application
        // effects. Their creation-obligation transport remains an explicit
        // unsupported surface, including after another query warms the cache.
        return Err(failure(
            &host.borrow(),
            site,
            "E_SCHEDULER_UNSUPPORTED",
            "direct creation references in canonical or probe evaluation are not yet supported",
        ));
    }
    if authored && !formals && matches!(kind, Kind::NameAlias | Kind::Type | Kind::ContextAlias) {
        let closed_lexical = {
            let s = host.borrow();
            let mut env = local;
            loop {
                if !s.store.bindings(env).is_empty() {
                    break false;
                }
                if let Some(parent) = s.store.parent_environment(env) {
                    env = parent;
                } else {
                    break true;
                }
            }
        };
        if closed_lexical {
            // Closed lexical inputs do not make a constructed result opaque.
            // Keep the producer's captured bindings and pack views when this
            // alias is later used as the receiver of a member lookup.
            let empty = host.borrow().uses.empty_environment();
            let id = super::source_alias::consume(
                context,
                Key {
                    environment: local,
                    ..key
                },
                host,
                symbol,
                site,
                UseContext {
                    environment: empty,
                    ..uc
                },
                depth,
            )
            .await?;
            let mut s = host.borrow_mut();
            let value = s.uses.get(id).term;
            if matches!(kind, Kind::NameAlias | Kind::ContextAlias) {
                return Ok(id);
            }
            let target = s.uses.get(id);
            let empty = s.store.empty_environment();
            let reference = s.store.intern(if local == empty {
                Term::Nominal {
                    symbol,
                    category: Category::Type,
                }
            } else {
                Term::Bound {
                    symbol,
                    environment: local,
                    category: Category::Type,
                }
            });
            let ty = s.declared_type(reference, value, symbol);
            let link = s.uses.link(id);
            return Ok(s.uses.derived(ArgumentUse {
                term: ty,
                target: Some(link),
                ..target
            }));
        }
        let result = request(
            context,
            key,
            host,
            UseOp::Alias(symbol, site),
            local,
            uc,
            depth + 1,
        )
        .await;
        if matches!(kind, Kind::NameAlias | Kind::ContextAlias) {
            return result;
        }
        let target = result.map_err(|e| UseFailure {
            cause: FailureCause::Ordinary(host.borrow().uses.closed()),
            ..e
        })?;
        let mut s = host.borrow_mut();
        let target_value = s.uses.get(target);
        let empty = s.store.empty_environment();
        let reference = s.store.intern(if local == empty {
            Term::Nominal {
                symbol,
                category: Category::Type,
            }
        } else {
            Term::Bound {
                symbol,
                environment: local,
                category: Category::Type,
            }
        });
        let ty = s.declared_type(reference, target_value.term, symbol);
        let closed = s.uses.closed();
        let link = s.uses.link(target);
        return Ok(s.uses.derived(ArgumentUse {
            term: ty,
            kind_evidence: closed,
            type_evidence: closed,
            validity_evidence: closed,
            target: Some(link),
            ..target_value
        }));
    }
    let value = term(
        context,
        key,
        host,
        Source::Symbol(symbol, site),
        key.environment,
        depth + 1,
    )
    .await
    .map_err(|diagnostic| UseFailure {
        diagnostic,
        cause: FailureCause::Ordinary(host.borrow().uses.closed()),
    })?;
    let previous = {
        let mut s = host.borrow_mut();
        s.use_binding(uc.environment, symbol)
            .map_err(|error| failure(&s, site, error.code, error.message))?
    };
    let type_cause = if let Some((
        crate::declarations::model::FormalRole::Tagged(
            crate::declarations::kinds::ParameterKind::Value,
        ),
        constraint,
        prefix,
    )) = role
    {
        if let Some(node) = constraint {
            let child = host.borrow_mut().source_site(node, prefix);
            let id = request(
                context,
                key,
                host,
                UseOp::Reference(child),
                key.environment,
                uc,
                depth + 1,
            )
            .await?;
            Some(host.borrow().uses.get(id).evidence)
        } else {
            None
        }
    } else {
        Some(host.borrow().uses.closed())
    };
    let mut s = host.borrow_mut();
    let (at, scope) = s.syntax_nodes[site as usize];
    let use_site = s.use_site(at, scope);
    let closed = s.uses.closed();
    if let Some(id) = previous {
        let prev = s.uses.get(id);
        let pack = matches!(
            role,
            Some((crate::declarations::model::FormalRole::Pack, _, _))
        );
        let type_evidence = if pack {
            prev.type_evidence
        } else {
            type_cause.unwrap_or(prev.evidence)
        };
        let environment = if matches!(s.store.term(value), Term::FamilyView { .. }) {
            uc.environment
        } else {
            prev.environment
        };
        let result = s.uses.derived(ArgumentUse {
            term: value,
            site: use_site,
            kind_evidence: if pack { prev.kind_evidence } else { closed },
            type_evidence,
            validity_evidence: type_evidence,
            environment,
            ..prev
        });
        s.uses.record_base(result, id);
        Ok(result)
    } else {
        let id = s.uses.argument(value, use_site, closed);
        let previous = s.uses.get(id);
        let creator = match *s.store.term(s.store.unalias(value)) {
            Term::Component { instance, .. } => s.creation_uses.get(&instance).copied(),
            _ => None,
        };
        let environment = if let Some(creator) = creator {
            s.uses.get(creator).environment
        } else if local == s.store.empty_environment() {
            s.uses.empty_environment()
        } else {
            uc.environment
        };
        let result = s.uses.derived(ArgumentUse {
            environment,
            ..previous
        });
        if local == s.store.empty_environment() {
            s.uses.certify_closed_projector(result);
        }
        Ok(result)
    }
}
async fn member_use<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    receiver: UseId,
    name: u32,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let original_receiver = host.borrow().uses.get(receiver).term;
    if super::source_roles::needs_receiver(&host.borrow(), original_receiver) {
        let normalized =
            super::source_roles::receiver(context, key, host, receiver, name, site, uc, depth + 1)
                .await?;
        if host.borrow().uses.get(normalized).term != original_receiver {
            let result = request(
                context,
                key,
                host,
                UseOp::Member(normalized, name, site),
                key.environment,
                uc,
                depth + 1,
            )
            .await?;
            let raw = {
                let s = host.borrow();
                s.contextual_field(s.uses.get(result).term)
                    .map_or(s.uses.get(result).term, |(field, _)| field)
            };
            return super::source_roles::finish(
                context,
                key,
                host,
                original_receiver,
                raw,
                result,
                name,
                site,
                uc,
                depth + 1,
            )
            .await;
        }
    }
    let role = {
        let mut s = host.borrow_mut();
        super::source_roles::identity_role(&mut s, receiver, name, site)
    };
    if let Some(role) = role {
        return Ok(role);
    }
    let value = host.borrow().uses.get(receiver);
    let identity_target = host.borrow().identity_member_target(value.term);
    if identity_target.is_some() {
        let target = {
            let mut s = host.borrow_mut();
            let application = s
                .pending_applications
                .get(&s.store.unalias(value.term))
                .map(|&(application, _, _, _)| application);
            let receiver = if let Some(term) = application {
                s.uses.derived(ArgumentUse { term, ..value })
            } else {
                receiver
            };
            let target = s
                .argument_child_use(receiver, 0)
                .map_err(|error| failure(&s, site, error.code, error.message))?;
            s.uses.decorate_argument(target, value.member_evidence)
        };
        return request(
            context,
            key,
            host,
            UseOp::Member(target, name, site),
            key.environment,
            uc,
            depth + 1,
        )
        .await;
    }
    let surface = {
        let mut session = host.borrow_mut();
        super::source_task::surface_member(&mut session, value.term, name, site).map_err(
            |diagnostic| UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(value.member_evidence),
            },
        )?
    };
    if let Some(term) = surface {
        return Ok(host
            .borrow_mut()
            .uses
            .derived(ArgumentUse { term, ..value }));
    }
    let target = match super::source_composition::lookup(
        context,
        key,
        host,
        receiver,
        name,
        site,
        uc,
        depth + 1,
    )
    .await
    {
        Ok(target) => target,
        Err(failure) if failure.diagnostic.code == "E_MEMBER" => {
            let row = {
                let mut s = host.borrow_mut();
                let value = s.uses.get(receiver);
                let identity = super::source_task::member_context(&mut s, value.term, site)
                    .map_err(|diagnostic| UseFailure {
                        diagnostic,
                        cause: FailureCause::Ordinary(value.member_evidence),
                    })?;
                if let Some((owner, environment, _)) = identity {
                    let view = s.core.symbol(owner);
                    if matches!(view.kind(), Kind::Target | Kind::Source | Kind::View) {
                        let typed = view.declaration().and_then(|view| view.declared_type);
                        let scope = view.scope;
                        typed.map(|node| {
                            (s.source_site(node, scope), environment, value.environment)
                        })
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            let Some((row_site, environment, uses)) = row else {
                return Err(failure);
            };
            let row = request(
                context,
                key,
                host,
                UseOp::Reference(row_site),
                environment,
                UseContext {
                    environment: uses,
                    ..uc
                },
                depth + 1,
            )
            .await?;
            let result = request(
                context,
                key,
                host,
                UseOp::Member(row, name, site),
                environment,
                UseContext {
                    environment: uses,
                    ..uc
                },
                depth + 1,
            )
            .await?;
            let mut s = host.borrow_mut();
            let raw = s
                .contextual_field(s.uses.get(result).term)
                .map_or(s.uses.get(result).term, |(field, _)| field);
            let decorated = s.uses.decorate_argument(result, value.member_evidence);
            s.uses.record_base(decorated, result);
            drop(s);
            return super::source_roles::finish(
                context,
                key,
                host,
                original_receiver,
                raw,
                decorated,
                name,
                site,
                uc,
                depth + 1,
            )
            .await;
        }
        Err(failure) => return Err(failure),
    };
    let value = host.borrow().uses.get(target);
    let (symbol, environment) = match *host.borrow().store.term(value.term) {
        Term::Bound {
            symbol,
            environment,
            ..
        } => (symbol, environment),
        _ => return Ok(target),
    };
    let result = request(
        context,
        key,
        host,
        UseOp::Symbol(symbol, site),
        environment,
        UseContext {
            environment: value.environment,
            ..uc
        },
        depth + 1,
    )
    .await?;
    let decorated = {
        let mut s = host.borrow_mut();
        let decorated = s.uses.decorate_argument(result, value.member_evidence);
        s.uses.record_base(decorated, result);
        decorated
    };
    super::source_roles::finish(
        context,
        key,
        host,
        original_receiver,
        value.term,
        decorated,
        name,
        site,
        uc,
        depth + 1,
    )
    .await
}

async fn replay<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    pattern: TermId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let value = host.borrow().store.term(pattern).clone();
    match value {
        Term::Variable { symbol, .. }
        | Term::DependentPack(symbol)
        | Term::FamilyVariable { symbol, .. } => {
            request(
                context,
                key,
                host,
                UseOp::Symbol(symbol, site),
                key.environment,
                uc,
                depth + 1,
            )
            .await
        }
        Term::PendingReference { syntax, steps, .. } => {
            request(
                context,
                key,
                host,
                UseOp::Prefix(syntax, steps),
                key.environment,
                uc,
                depth + 1,
            )
            .await
        }
        Term::PendingValue { syntax, .. } | Term::PendingPackIndex { syntax, .. } => {
            request(
                context,
                key,
                host,
                UseOp::Reference(syntax),
                key.environment,
                uc,
                depth + 1,
            )
            .await
        }
        Term::Member { receiver, name } => {
            let receiver = request(
                context,
                key,
                host,
                UseOp::Replay(receiver, site),
                key.environment,
                uc,
                depth + 1,
            )
            .await?;
            let name = host.borrow_mut().retained_member_names.intern(name).0;
            request(
                context,
                key,
                host,
                UseOp::Member(receiver, name, site),
                key.environment,
                uc,
                depth + 1,
            )
            .await
        }
        _ => {
            let mut s = host.borrow_mut();
            let term = s
                .store
                .substitute(pattern, &crate::intern::map())
                .map_err(|e| failure(&s, site, e.code, e.message))?;
            let (at, scope) = s.syntax_nodes[site as usize];
            let use_site = s.use_site(at, scope);
            let closed = s.uses.closed();
            Ok(s.uses.argument(term, use_site, closed))
        }
    }
}

async fn probe<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let probe = {
        let mut s = host.borrow_mut();
        let token = s.substitution.fresh_token();
        if let Some(&seed) = s.guard_proofs.context_seeds.get(&uc.token) {
            s.guard_proofs.context_seeds.insert(token, seed);
        }
        let decoration = s.uses.token(token);
        let environment = s.uses.decorate_environment(uc.environment, decoration);
        UseContext { token, environment }
    };
    let result = description::request_description(context, key, host, site, probe, depth + 1).await;
    let mut s = host.borrow_mut();
    let (at, scope) = s.syntax_nodes[site as usize];
    let (value, evidence) = match result {
        Ok(description) => (
            if description.pending {
                None
            } else {
                Some(true)
            },
            description
                .validity_proof
                .map(super::super::uses::EvidenceId::from_proof)
                .unwrap_or(s.uses.closed()),
        ),
        Err(e) => {
            if matches!(e.cause, super::super::reference_uses::FailureCause::Zip(_))
                && s.guard_proofs
                    .context_seeds
                    .get(&uc.token)
                    .is_some_and(|&seed| s.guard_proofs.seeds[seed as usize].zip_forwarding)
            {
                return Err(e);
            }
            let e = s
                .failure_for_caller(e, probe.token)
                .map_err(|error| failure(&s, site, error.code, error.message))?;
            if scalar::soft(&mut s, &e, probe, site)? {
                (
                    Some(false),
                    s.failure_evidence(e.cause, probe.token)
                        .map_err(|error| failure(&s, site, error.code, error.message))?,
                )
            } else {
                return Err(UseFailure {
                    cause: FailureCause::Ordinary(s.uses.closed()),
                    ..e
                });
            }
        }
    };
    let term = if let Some(value) = value {
        s.intern_constant(garns_values::Constant::Boolean(value), at, scope, depth)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(s.uses.closed()),
            })?
    } else {
        s.defer_constant(at, scope, key.environment)
    };
    let site = s.use_site(at, scope);
    let id = s.uses.argument(term, site, evidence);
    let a = s.uses.get(id);
    let closed = s.uses.closed();
    Ok(s.uses.derived(ArgumentUse {
        kind_evidence: closed,
        type_evidence: closed,
        validity_evidence: evidence,
        member_evidence: closed,
        shape_evidence: closed,
        ..a
    }))
}

async fn segment<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    view: &crate::declarations::references::Spine<'a>,
    steps: &[Step<'a>],
    base: Option<UseId>,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (_, scope) = host.borrow().syntax_nodes[site as usize];
    let initial: UseAnswer = async {
        Ok(if let Some(value) = base {
            value
        } else if let Some(name) = view.name {
            super::source_composition::lexical(context, key, host, name, site, uc, depth + 1)
                .await?
        } else {
            let child = host.borrow_mut().source_site(view.root, scope);
            request(
                context,
                key,
                host,
                UseOp::Reference(child),
                key.environment,
                uc,
                depth + 1,
            )
            .await?
        })
    }
    .await;
    let mut value = match initial {
        Ok(value) => value,
        Err(error) => {
            return Err(recovery::later(
                context,
                key,
                host,
                error,
                steps,
                (base.is_none() && view.name.is_none()).then_some(view.root),
                site,
                uc,
                depth + 1,
            )
            .await);
        }
    };
    for (index, step) in steps.iter().enumerate() {
        let operation = match step {
            Step::Member { at, name } => {
                let mut s = host.borrow_mut();
                UseOp::Member(
                    value,
                    s.retained_member_names.intern(name.to_string()).0,
                    s.source_site(at, scope),
                )
            }
            Step::Bracket { at, .. } => {
                UseOp::Apply(value, host.borrow_mut().source_site(at, scope))
            }
            Step::Runtime { at } => {
                UseOp::Construct(value, host.borrow_mut().source_site(at, scope))
            }
            _ => {
                return Err(failure(
                    &host.borrow(),
                    site,
                    "E_SCHEDULER_UNSUPPORTED",
                    "causal pack index has not migrated",
                ));
            }
        };
        let result = request(
            context,
            key,
            host,
            operation,
            key.environment,
            uc,
            depth + 1,
        )
        .await;
        value = match result {
            Ok(value) => value,
            Err(error) => {
                return Err(recovery::later(
                    context,
                    key,
                    host,
                    error,
                    &steps[index + 1..],
                    None,
                    site,
                    uc,
                    depth + 1,
                )
                .await);
            }
        };
    }
    let mut s = host.borrow_mut();
    let argument = s.uses.get(value);
    if let Term::PendingApplication { family, .. } = *s.store.term(argument.term) {
        if matches!(s.store.term(family), Term::PackBuiltin(_)) {
            // Replay the entire authored builtin expression, including its
            // head, rather than the bracket-only continuation site.
            let (at, scope) = s.syntax_nodes[site as usize];
            let term = s.defer_constant(at, scope, key.environment);
            value = s.uses.derived(ArgumentUse { term, ..argument });
        }
    }
    Ok(value)
}
