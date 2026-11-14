//! Owner-aware member operations retain their field view before type projection.
use super::source_uses::{UseAnswer, UseOp, request};
use super::*;
use crate::templates::reference_uses::{FailureCause, UseContext, UseFailure};
use crate::templates::uses::{ArgumentUse, UseId};

pub(super) fn needs_receiver(s: &Session<'_>, term: TermId) -> bool {
    let term = s.store.unalias(term);
    match *s.store.term(term) {
        Term::ContextualField { .. } | Term::Declared { .. } => true,
        Term::Bound { symbol, .. } | Term::Nominal { symbol, .. } => matches!(
            s.core.symbol(symbol).kind(),
            Kind::Field | Kind::Intent | Kind::Format | Kind::ValueType | Kind::ProjectionRow
        ),
        Term::Application { family, .. } => match *s.store.term(s.store.unalias(family)) {
            Term::Family { symbol, .. }
            | Term::Bound { symbol, .. }
            | Term::Nominal { symbol, .. } => matches!(
                s.core.symbol(symbol).kind(),
                Kind::Intent | Kind::Format | Kind::ValueType | Kind::BuiltinType
            ),
            _ => false,
        },
        Term::PendingApplication { .. } => s
            .pending_applications
            .get(&term)
            .is_some_and(|&(actual, _, _, _)| needs_receiver(s, actual)),
        _ => false,
    }
}

pub(super) async fn plain_receiver<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    term: TermId,
    name: u32,
    site: u32,
    depth: usize,
) -> Answer<TermId> {
    if !needs_receiver(&host.borrow(), term) {
        return Ok(term);
    }
    let (value, uc) = {
        let mut s = host.borrow_mut();
        let (at, scope) = s.syntax_nodes[site as usize];
        let origin = s.use_site(at, scope);
        let closed = s.uses.closed();
        (
            s.fallback_argument(term, origin, closed),
            UseContext {
                token: s.substitution.fresh_token(),
                environment: s.uses.empty_environment(),
            },
        )
    };
    let value = receiver(context, key, host, value, name, site, uc, depth)
        .await
        .map_err(|failure| failure.diagnostic)?;
    Ok(host.borrow().uses.get(value).term)
}

pub(super) async fn finish_plain<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    receiver: TermId,
    raw: TermId,
    target: TermId,
    name: u32,
    site: u32,
    depth: usize,
) -> Answer<TermId> {
    let is_field = {
        let s = host.borrow();
        let target = s
            .contextual_field(target)
            .map_or(target, |(field, _)| field);
        matches!(s.store.term(s.store.unalias(target)),Term::Bound{symbol,..}|Term::Nominal{symbol,..} if s.core.symbol(*symbol).kind()==Kind::Field)
    };
    if !is_field {
        return Ok(target);
    }
    let (value, uc) = {
        let mut s = host.borrow_mut();
        let (at, scope) = s.syntax_nodes[site as usize];
        let origin = s.use_site(at, scope);
        let closed = s.uses.closed();
        (
            s.fallback_argument(target, origin, closed),
            UseContext {
                token: s.substitution.fresh_token(),
                environment: s.uses.empty_environment(),
            },
        )
    };
    let value = finish(
        context, key, host, receiver, raw, value, name, site, uc, depth,
    )
    .await
    .map_err(|failure| failure.diagnostic)?;
    Ok(host.borrow().uses.get(value).term)
}

pub(super) async fn field_type<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    field: UseId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (synthetic, declared, environment) = {
        let mut s = host.borrow_mut();
        let value = s.uses.get(field);
        let canonical = s
            .contextual_field(value.term)
            .map_or(value.term, |(field, _)| field);
        let (at, scope) = s.syntax_nodes[site as usize];
        let Some((symbol, environment)) =
            s.application_context(canonical, at, scope)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(value.type_evidence),
                })?
        else {
            return Ok(field);
        };
        let environment = s.declaration_environment(symbol, environment);
        let synthetic = s.synthetic_field_type(symbol, environment);
        let view = s.core.symbol(symbol);
        let declared = view
            .declaration()
            .and_then(|decl| decl.declared_type)
            .map(|node| (node, view.members().unwrap_or(view.scope)));
        (synthetic, declared, environment)
    };
    if let Some(term) = synthetic {
        let mut s = host.borrow_mut();
        let value = s.uses.get(field);
        let result = s.uses.derived(ArgumentUse { term, ..value });
        s.uses.record_base(result, field);
        return Ok(result);
    }
    let Some((node, scope)) = declared else {
        return Err(super::source_uses::failure(
            &host.borrow(),
            site,
            "E_SCHEDULER_UNSUPPORTED",
            "selected field has no retained native type",
        ));
    };
    let child = host.borrow_mut().source_site(node, scope);
    let environment_use = host.borrow().uses.get(field).environment;
    request(
        context,
        key,
        host,
        UseOp::TypeReference(child),
        environment,
        UseContext {
            environment: environment_use,
            ..uc
        },
        depth + 1,
    )
    .await
}

/// Forwarding follows actual carrier uses, preserving their recorded argument
/// origins. A later suffix on a contextual field starts from its declared type.
pub(super) async fn receiver<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    mut value: UseId,
    name: u32,
    site: u32,
    uc: UseContext,
    mut depth: usize,
) -> UseAnswer {
    Ok(
        project_receiver(context, key, host, value, name, site, uc, depth, false)
            .await?
            .0,
    )
}

pub(super) async fn project_receiver<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    mut value: UseId,
    name: u32,
    site: u32,
    uc: UseContext,
    mut depth: usize,
    carrier_only: bool,
) -> std::result::Result<(UseId, bool), UseFailure> {
    let mut seen = crate::intern::map();
    loop {
        let (term, kind) = {
            let s = host.borrow();
            let term = s.store.unalias(s.uses.get(value).term);
            let kind = match *s.store.term(term) {
                Term::Bound { symbol, .. } | Term::Nominal { symbol, .. } => {
                    Some(s.core.symbol(symbol).kind())
                }
                _ => None,
            };
            (term, kind)
        };
        if seen.insert(term, ()).is_some() {
            return Err(super::source_uses::failure(
                &host.borrow(),
                site,
                "E_TYPE_CYCLE",
                "cyclic member carrier",
            ));
        }
        {
            let mut s = host.borrow_mut();
            let (at, scope) = s.syntax_nodes[site as usize];
            s.budget(depth, at, scope)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(s.uses.closed()),
                })?;
        }
        if matches!(host.borrow().store.term(term), Term::ContextualField { .. })
            || kind == Some(Kind::Field)
        {
            value = field_type(context, key, host, value, site, uc, depth + 1).await?;
            depth += 1;
            continue;
        }
        let declared = {
            let s = host.borrow();
            match *s.store.term(term) {
                Term::Declared { target, .. } => Some((target, s.uses.get(value).target)),
                _ => None,
            }
        };
        if let Some((target, link)) = declared {
            let mut s = host.borrow_mut();
            let original = value;
            value = if let Some(link) = link {
                s.uses.follow(link)
            } else {
                let original = s.uses.get(value);
                s.uses.derived(ArgumentUse {
                    term: target,
                    ..original
                })
            };
            s.uses.record_base(value, original);
            depth += 1;
            continue;
        }
        let pending = host
            .borrow()
            .pending_applications
            .get(&term)
            .map(|&(actual, _, _, _)| actual);
        if let Some(actual) = pending {
            let mut s = host.borrow_mut();
            let original = s.uses.get(value);
            let next = s.uses.derived(ArgumentUse {
                term: actual,
                ..original
            });
            s.uses.record_base(next, value);
            value = next;
            depth += 1;
            continue;
        }
        let container = {
            let s = host.borrow();
            match *s.store.term(term) {
                Term::Application {
                    family, arguments, ..
                } => {
                    let symbol = match *s.store.term(s.store.unalias(family)) {
                        Term::Family { symbol, .. }
                        | Term::Bound { symbol, .. }
                        | Term::Nominal { symbol, .. } => Some(symbol),
                        _ => None,
                    };
                    symbol
                        .filter(|&symbol| {
                            s.core.symbol(symbol).kind() == Kind::BuiltinType
                                && s.store.len(arguments) == 1
                                && matches!(
                                    s.core.symbol(symbol).name.as_str(),
                                    "identity" | "optional" | "list" | "set"
                                )
                        })
                        .map(|symbol| s.core.symbol(symbol).name.clone())
                }
                _ => None,
            }
        };
        if let Some(container) = container {
            if carrier_only && matches!(container.as_str(), "list" | "set") {
                return Ok((value, false));
            }
            let mut s = host.borrow_mut();
            let original = s.uses.get(value);
            let child = s.argument_child_use(value, 0).map_err(|error| {
                super::source_uses::failure(&s, site, error.code, error.message)
            })?;
            value = s.uses.decorate_argument(child, original.member_evidence);
            if container == "identity" {
                return Ok((value, true));
            }
            depth += 1;
            continue;
        }
        let synthetic = {
            let mut s = host.borrow_mut();
            let (at, scope) = s.syntax_nodes[site as usize];
            let identity = s
                .application_context(term, at, scope)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(s.uses.get(value).member_evidence),
                })?;
            identity.and_then(|(symbol, environment)| {
                let view = s.core.symbol(symbol);
                let own = view
                    .members()
                    .and_then(|scope| s.core.names(scope).get(s.retained_member_names.get(name)))
                    .is_some();
                if view.kind() == Kind::ProjectionRow && (!own || carrier_only) {
                    s.synthetic_row_carrier(symbol, environment)
                } else {
                    None
                }
            })
        };
        if let Some(carrier) = synthetic {
            let mut s = host.borrow_mut();
            let original = s.uses.get(value);
            let next = s.uses.derived(ArgumentUse {
                term: carrier,
                ..original
            });
            s.uses.record_base(next, value);
            value = next;
            depth += 1;
            continue;
        }
        let carrier = {
            let mut s = host.borrow_mut();
            let (at, scope) = s.syntax_nodes[site as usize];
            let identity = s
                .application_context(term, at, scope)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(s.uses.get(value).member_evidence),
                })?;
            identity.and_then(|(symbol, environment)| {
                let view = s.core.symbol(symbol);
                let own = view
                    .members()
                    .and_then(|scope| s.core.names(scope).get(s.retained_member_names.get(name)))
                    .is_some();
                if own && !carrier_only {
                    return None;
                }
                if matches!(view.kind(), Kind::Intent | Kind::Format | Kind::ValueType) {
                    view.declaration()
                        .and_then(|decl| decl.declared_type)
                        .map(|node| (node, view.members().unwrap_or(view.scope), environment))
                } else {
                    None
                }
            })
        };
        if let Some((node, scope, environment)) = carrier {
            let child = host.borrow_mut().source_site(node, scope);
            let uses = host.borrow().uses.get(value).environment;
            value = request(
                context,
                key,
                host,
                UseOp::TypeReference(child),
                environment,
                UseContext {
                    environment: uses,
                    ..uc
                },
                depth + 1,
            )
            .await?;
            depth += 1;
            continue;
        }
        return Ok((value, false));
    }
}

pub(super) fn identity_role(
    s: &mut Session<'_>,
    receiver: UseId,
    name: u32,
    site: u32,
) -> Option<UseId> {
    if s.retained_member_names.get(name) != "IdentityRole" {
        return None;
    }
    let value = s.uses.get(receiver);
    let owner = s.store.unalias(value.term);
    let valid = match *s.store.term(owner) {
        Term::Variable { domain, .. } => domain.accepts(Category::Target),
        Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } => matches!(
            s.core.symbol(symbol).kind(),
            Kind::Target | Kind::ResourceKind
        ),
        _ => false,
    };
    if !valid {
        return None;
    }
    let term = s.store.intern(Term::IdentityRole { owner });
    let (at, scope) = s.syntax_nodes[site as usize];
    let origin = s.use_site(at, scope);
    let result = s.uses.derived(ArgumentUse {
        term,
        site: origin,
        ..value
    });
    s.uses.record_base(result, receiver);
    Some(result)
}

mod selection;
pub(super) use selection::finish;

pub(super) async fn identity_target<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    value: UseId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> std::result::Result<Option<UseId>, UseFailure> {
    let name = host
        .borrow_mut()
        .retained_member_names
        .intern(String::new())
        .0;
    let (value, identity) =
        project_receiver(context, key, host, value, name, site, uc, depth, true).await?;
    Ok(identity.then_some(value))
}

mod admission;
pub(super) use admission::compatible;
