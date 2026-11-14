//! Structural admission drives the shared compatibility policy with member and
//! signature dependencies in the source graph. It never invokes recursive
//! resolution to discover a required member.
use super::super::admission::CompatibilityPlan;
use super::source_task::{Source, term};
use super::*;
use crate::declarations::model::Entity;

mod constructors;
mod nominal;

/// The semantic pair consumed by the bounded admission leaf. Resolve it on
/// the graph first; the leaf then reads the completed compatibility proof.
pub(super) fn admission_pair(
    session: &mut Session<'_>,
    slot: &Slot,
    actual: TermId,
) -> Option<(TermId, TermId)> {
    let Slot::Fixed {
        domain,
        constraint: Some(expected),
        family,
        ..
    } = slot
    else {
        return None;
    };
    let kind_only = Slot::Fixed {
        domain: *domain,
        constraint: None,
        default: None,
        family: *family,
    };
    if session.store.admit(&kind_only, actual).is_err() {
        return None;
    }
    if *domain != Domain::only(Category::Value) {
        return family.is_none().then_some((actual, *expected));
    }
    if session.constraint_kind(*expected) == Some(Kind::Intent)
        && let Term::Constant { ty, .. } = *session.store.term(session.store.unalias(actual))
    {
        return Some((ty, *expected));
    }
    None
}

pub(super) async fn compatible<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    actual: TermId,
    expected: TermId,
    site: u32,
    depth: usize,
) -> Answer<bool> {
    if let Some(&value) = host.borrow().compatibility.get(&(actual, expected)) {
        return Ok(value);
    }
    let result = discharge(context, key, host, actual, expected, site, depth).await;
    // Publish only a finished root proof, never a provisional coinductive
    // success or caller-specific failure/permission. Terms include bindings.
    if let Ok(value) = result {
        host.borrow_mut()
            .compatibility
            .insert((actual, expected), value);
    }
    result
}

async fn discharge<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    actual: TermId,
    expected: TermId,
    site: u32,
    depth: usize,
) -> Answer<bool> {
    let (at, scope) = host.borrow().syntax_nodes[site as usize];
    enum Step {
        Pair(TermId, TermId, bool, usize),
        RequirementComplete(SymbolId, SymbolId),
        Members {
            public: TermId,
            environment: EnvironmentId,
            bindings: EnvironmentId,
            required: Rc<Vec<(String, SymbolId)>>,
            index: usize,
            depth: usize,
        },
    }
    let mut pending = vec![Step::Pair(actual, expected, false, depth)];
    let mut seen = crate::intern::map();
    while let Some(step) = pending.pop() {
        if let Step::RequirementComplete(provided, requirement) = step {
            if !host
                .borrow()
                .structural_requirement_complete(provided, requirement)
            {
                return Ok(false);
            }
            continue;
        }
        if let Step::Pair(actual, expected, structural, depth) = step {
            host.borrow_mut().budget(depth, at, scope)?;
            if seen.insert((actual, expected, structural), ()).is_some() {
                continue;
            }
            let plan = if structural {
                CompatibilityPlan::Structural(actual, expected)
            } else {
                host.borrow_mut()
                    .compatibility_plan(actual, expected, at, scope)?
            };
            let (actual, expected) = match plan {
                CompatibilityPlan::Done(true) => continue,
                CompatibilityPlan::Done(false) => return Ok(false),
                CompatibilityPlan::Role(actual, owner) => {
                    if !super::source_roles::compatible(
                        context,
                        key,
                        host,
                        actual,
                        owner,
                        site,
                        depth + 1,
                    )
                    .await?
                    {
                        return Ok(false);
                    }
                    continue;
                }
                CompatibilityPlan::Constructor(a, e) => {
                    let Some(pairs) =
                        constructors::requirements(context, key, host, a, e, site, depth + 1)
                            .await?
                    else {
                        return Ok(false);
                    };
                    pending.extend(
                        pairs
                            .into_iter()
                            .rev()
                            .map(|(a, e)| Step::Pair(a, e, false, depth + 1)),
                    );
                    continue;
                }
                CompatibilityPlan::Nominal(a, e) => {
                    let Some(pairs) =
                        nominal::requirements(context, key, host, a, e, site, depth + 1).await?
                    else {
                        return Ok(false);
                    };
                    pending.extend(
                        pairs
                            .into_iter()
                            .rev()
                            .map(|(a, e)| Step::Pair(a, e, false, depth + 1)),
                    );
                    continue;
                }
                CompatibilityPlan::Structural(a, e) => (a, e),
            };
            let mut s = host.borrow_mut();
            let Some((environment, bindings, required)) =
                s.structural_requirements(actual, expected, at, scope)?
            else {
                return Ok(false);
            };
            let public = s.store.intern(Term::Surface(actual));
            s.store.counters.constraint_pairs += 1;
            pending.push(Step::Members {
                public,
                environment,
                bindings,
                required: Rc::new(required),
                index: 0,
                depth,
            });
            continue;
        }
        let Step::Members {
            public,
            environment: actual_environment,
            mut bindings,
            required,
            index,
            depth,
        } = step
        else {
            unreachable!()
        };
        let Some((name, requirement)) = required.get(index).cloned() else {
            continue;
        };
        let name = {
            let mut s = host.borrow_mut();
            s.store.counters.constraint_members += 1;
            s.retained_member_names.intern(name).0
        };
        let supplied = match term(
            context,
            key,
            host,
            Source::Member(public, name, site),
            actual_environment,
            depth + 1,
        )
        .await
        {
            Ok(value) => value,
            Err(error) if super::super::rules::structural_member_non_match(error.code) => {
                return Ok(false);
            }
            Err(error) => return Err(error),
        };
        if matches!(
            host.borrow().core.symbol(requirement).entity,
            Entity::Formal(_)
        ) {
            let slot = super::source_signature::slot(
                context,
                Key {
                    environment: bindings,
                    ..key
                },
                host,
                requirement,
                site,
                depth + 1,
            )
            .await?;
            let mut s = host.borrow_mut();
            match s.admit_source(&slot, supplied, at, scope) {
                Ok(()) => {}
                Err(error) if super::super::rules::structural_constraint_non_match(error.code) => {
                    return Ok(false);
                }
                Err(error) => return Err(error),
            }
            if let Some(selected) = s.store.binding(bindings, requirement)
                && !s.store.equivalent(supplied, selected)
            {
                return Ok(false);
            }
            bindings = s
                .store
                .extend_environment(bindings, vec![(requirement, supplied)]);
            pending.push(Step::Members {
                public,
                environment: actual_environment,
                bindings,
                required,
                index: index + 1,
                depth,
            });
            continue;
        }
        let (provided, environment, kind) = {
            let mut s = host.borrow_mut();
            let Some((provided, environment)) = s.application_context(supplied, at, scope)? else {
                return Ok(false);
            };
            let kind = s.core.symbol(requirement).kind();
            if s.core.symbol(provided).kind() != kind
                && !(kind == Kind::Type
                    && matches!(
                        s.store.category(supplied),
                        Some(Category::Type | Category::Record)
                    ))
            {
                return Ok(false);
            }
            (provided, environment, kind)
        };
        let required_value = term(
            context,
            key,
            host,
            Source::Symbol(requirement, site),
            bindings,
            depth + 1,
        )
        .await?;
        pending.push(Step::Members {
            public,
            environment: actual_environment,
            bindings,
            required,
            index: index + 1,
            depth,
        });
        pending.push(Step::RequirementComplete(provided, requirement));
        match kind {
            Kind::Type | Kind::Intent | Kind::Format | Kind::Enum | Kind::Primitive => {
                pending.push(Step::Pair(supplied, required_value, false, depth + 1))
            }
            Kind::Module
            | Kind::Record
            | Kind::ProjectionRow
            | Kind::Signature
            | Kind::ValueType
            | Kind::Context => pending.push(Step::Pair(supplied, required_value, true, depth + 1)),
            Kind::Field => {
                let mut values = Vec::new();
                for (symbol, environment) in [(provided, environment), (requirement, bindings)] {
                    if let Some(ty) = host.borrow_mut().synthetic_field_type(symbol, environment) {
                        values.push(ty);
                        continue;
                    }
                    let dependency = {
                        let mut s = host.borrow_mut();
                        let v = s.core.symbol(symbol);
                        let Some(syntax) = v.declaration().and_then(|v| v.declared_type) else {
                            return Ok(false);
                        };
                        let local = v.members().unwrap_or(scope);
                        s.source_site(syntax, local)
                    };
                    values.push(
                        term(
                            context,
                            key,
                            host,
                            Source::TypeReference(dependency),
                            environment,
                            depth + 1,
                        )
                        .await?,
                    );
                }
                pending.push(Step::Pair(values[0], values[1], false, depth + 1));
            }
            Kind::Target
            | Kind::Source
            | Kind::View
            | Kind::Policy
            | Kind::Predicate
            | Kind::Host
            | Kind::Method
            | Kind::Function
            | Kind::Member
            | Kind::Derived
            | Kind::Operation
            | Kind::Query
            | Kind::Question => {
                if kind == Kind::Target
                    && !identity_contract_matches(&host.borrow(), provided, requirement)
                {
                    return Ok(false);
                }
                let (own, base, uc) = {
                    let mut s = host.borrow_mut();
                    let category =
                        super::super::resolve::category(kind).unwrap_or(Category::Module);
                    let own = s.store.intern(Term::Bound {
                        symbol: provided,
                        environment,
                        category,
                    });
                    let base = s.store.intern(Term::Bound {
                        symbol: requirement,
                        environment: bindings,
                        category,
                    });
                    let uc = super::super::reference_uses::UseContext {
                        token: s.substitution.fresh_token(),
                        environment: s.uses.empty_environment(),
                    };
                    (own, base, uc)
                };
                match super::source_composition::contracts::requirements(
                    context,
                    key,
                    host,
                    own,
                    base,
                    site,
                    uc,
                    depth + 1,
                )
                .await
                {
                    Ok(pairs) => {
                        pending.extend(
                            pairs.into_iter().rev().map(|pair| {
                                Step::Pair(pair.actual, pair.expected, false, depth + 1)
                            }),
                        );
                    }
                    Err(error) if error.diagnostic.code == "E_OVERRIDE_CONTRACT" => {
                        return Ok(false);
                    }
                    Err(error) => return Err(error.diagnostic),
                }
            }
            _ => {
                return host.borrow().fail(
                    "E_CONSTANT_UNSUPPORTED",
                    "structural member contract requires semantic admission",
                    at,
                    scope,
                );
            }
        }
    }
    Ok(true)
}

fn identity_contract_matches(s: &Session<'_>, actual: SymbolId, expected: SymbolId) -> bool {
    let tokens = |symbol| {
        let mut pending: Vec<_> = s.core.symbol(symbol).origin.node().into_iter().collect();
        while let Some(node) = pending.pop() {
            if s.core.grammar().is(node, "identity_clause") {
                return crate::cst::descendant_tokens(node)
                    .map(|token| token.text.as_str())
                    .collect::<Vec<_>>();
            }
            pending.extend(crate::cst::nodes(node));
        }
        Vec::new()
    };
    tokens(actual) == tokens(expected)
}
