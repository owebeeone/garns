//! Creation selection is a dependency of the same source scheduler. A completed
//! component retains a distinct identity and its selected definition environment.
use super::source_task::{Source, term};
use super::*;

pub(super) async fn produce<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    symbol: SymbolId,
    site: u32,
    depth: usize,
) -> Answer<TermId> {
    let (at, scope, target_site) = {
        let mut s = host.borrow_mut();
        let (at, scope) = s.syntax_nodes[site as usize];
        let target = s.core.grammar().first(at, "type_ref").ok_or_else(|| {
            s.diagnostic(
                Failure::new("E_INTERNAL", "creation has no target"),
                at,
                scope,
            )
        })?;
        (at, scope, s.source_site(target, scope))
    };
    let uc = {
        let mut s = host.borrow_mut();
        let use_environment = s
            .store
            .environment_instance(key.environment)
            .and_then(|instance| s.creation_uses.get(&instance))
            .map(|&id| s.uses.get(id).environment)
            .unwrap_or_else(|| s.uses.empty_environment());
        super::super::reference_uses::UseContext {
            token: s.substitution.fresh_token(),
            environment: use_environment,
        }
    };
    let mut definition_use = super::source_uses::request(
        context,
        key,
        host,
        super::source_uses::UseOp::Reference(target_site),
        key.environment,
        uc,
        depth + 1,
    )
    .await
    .map_err(|failure| failure.diagnostic)?;
    let mut definition = {
        let s = host.borrow();
        s.store.unalias(s.uses.get(definition_use).term)
    };
    let needs_application = matches!(
        host.borrow().store.term(definition),
        Term::Family { .. }
            | Term::Nominal {
                category: Category::Module,
                ..
            }
            | Term::Bound {
                category: Category::Module,
                ..
            }
    );
    if needs_application {
        definition_use = super::source_uses::request(
            context,
            key,
            host,
            super::source_uses::UseOp::ApplyTerm(definition_use, site),
            key.environment,
            uc,
            depth + 1,
        )
        .await
        .map_err(|failure| failure.diagnostic)?;
        definition = {
            let s = host.borrow();
            s.store.unalias(s.uses.get(definition_use).term)
        };
    }
    let mut s = host.borrow_mut();
    if matches!(s.store.term(definition), Term::Component { .. }) {
        return s.fail(
            "E_CREATE_DEFINITION",
            "create requires a definition, not a component",
            at,
            scope,
        );
    }
    if s.store.contains_dependent(definition) {
        return s.fail(
            "E_SCHEDULER_UNSUPPORTED",
            "pending component construction is not yet published",
            at,
            scope,
        );
    }
    let (selected, environment) = match *s.store.term(definition) {
        Term::Application { .. } => s.selected.get(&definition).copied().ok_or_else(|| {
            s.diagnostic(
                Failure::new(
                    "E_SCHEDULER_UNSUPPORTED",
                    "creation requires a completed selection",
                ),
                at,
                scope,
            )
        })?,
        _ => {
            return s.fail(
                "E_CREATE_DEFINITION",
                "create requires an applied module or world definition",
                at,
                scope,
            );
        }
    };
    if !closed_inputs(&mut s, selected, environment) {
        return s.fail(
            "E_SCHEDULER_UNSUPPORTED",
            "creation has an unbound captured input",
            at,
            scope,
        );
    }
    let target_kind = s.core.symbol(selected).kind();
    let mut lexical = scope;
    let mut consumer = None;
    while let crate::declarations::model::ScopeRole::Owned(owner) = s.core.scope(lexical).role {
        let view = s.core.symbol(owner);
        if matches!(
            view.kind(),
            Kind::Module | Kind::World | Kind::Build | Kind::Deployment
        ) {
            consumer = Some(view.kind());
            break;
        }
        lexical = view.scope;
    }
    if !matches!(
        target_kind,
        Kind::Module | Kind::World | Kind::Build | Kind::Deployment
    ) {
        return s.fail(
            "E_CREATE_DEFINITION",
            "create requires a module, world, build or deployment definition",
            at,
            scope,
        );
    }
    if target_kind == Kind::World && matches!(consumer, Some(Kind::Module | Kind::World)) {
        return s.fail(
            "E_WORLD_DEPENDENCY",
            "only builds and deployments may depend on a world",
            at,
            scope,
        );
    }
    if matches!(target_kind, Kind::Build | Kind::Deployment) && consumer.is_some() {
        return s.fail(
            "E_CONSUMER_CREATION",
            "build and deployment targets are created at file scope",
            at,
            scope,
        );
    }
    if matches!(consumer, Some(Kind::Build | Kind::Deployment)) && target_kind != Kind::World {
        return s.fail(
            "E_CONFIGURATION_KIND",
            "builds and deployments create worlds as roots",
            at,
            scope,
        );
    }
    let owner = s.store.environment_instance(key.environment);
    let mut ancestor = owner;
    while let Some(instance) = ancestor {
        let previous = s.store.instance_key(instance);
        if previous.declaration == selected && previous.environment == environment {
            return s.fail(
                "E_INSTANCE_CYCLE",
                "cyclic owned component creation",
                at,
                scope,
            );
        }
        ancestor = previous.role_owner;
    }
    let attachment = s
        .core
        .grammar()
        .first(at, "target_scope_clause")
        .and_then(|clause| {
            s.core
                .grammar()
                .first(clause, "type_ref")
                .map(|target| (clause, target))
        });
    drop(s);
    let attachment = if let Some((clause, target)) = attachment {
        let target_site = host.borrow_mut().source_site(target, scope);
        let module = term(
            context,
            key,
            host,
            Source::TypeReference(target_site),
            key.environment,
            depth + 1,
        )
        .await?;
        Some(super::super::source_attachments::checked_target_scope(
            &mut host.borrow_mut(),
            symbol,
            module,
            clause,
        )?)
    } else {
        None
    };
    let mut s = host.borrow_mut();
    let parent = owner
        .map(|id| s.store.instance_key(id).creation)
        .unwrap_or_else(|| s.store.root_creation());
    let creation = s.store.creation(parent, symbol);
    let instance = s.store.instance(InstanceKey {
        declaration: selected,
        environment,
        creation,
        surface: false,
        role_owner: owner,
    });
    s.component_definitions.insert(instance, definition);
    s.creation_uses.insert(instance, definition_use);
    if let Some(attachment) = attachment {
        s.creation_attachments
            .insert(instance, attachment.attach(instance, symbol));
    }
    Ok(s.store.intern(Term::Component {
        instance,
        definition,
    }))
}

// Closedness concerns captured semantic inputs, not just an application's
// explicit actual pack. Each interned term/context is visited once, and a
// first-class family's own unbound formal interface is intentionally retained.
fn closed_inputs(s: &mut Session<'_>, selected: SymbolId, environment: EnvironmentId) -> bool {
    enum Input {
        Term(TermId),
        Context(SymbolId, EnvironmentId, bool),
    }
    let mut terms = crate::intern::map();
    let mut contexts = crate::intern::map();
    let mut pending = vec![Input::Context(selected, environment, true)];
    while let Some(input) = pending.pop() {
        match input {
            Input::Context(symbol, environment, own) => {
                let parent = |symbol| match s.core.scope(s.core.symbol(symbol).scope).role {
                    crate::declarations::model::ScopeRole::Owned(owner) => Some(owner),
                    _ => None,
                };
                let mut owner = if own { Some(symbol) } else { parent(symbol) };
                while let Some(symbol) = owner {
                    if contexts.insert((symbol, environment), ()).is_some() {
                        break;
                    }
                    s.store.counters.frames += 1;
                    let view = s.core.symbol(symbol);
                    for &formal in &view.formals {
                        let Some(value) = s.store.binding(environment, formal) else {
                            return false;
                        };
                        pending.push(Input::Term(value));
                    }
                    owner = parent(symbol);
                }
            }
            Input::Term(term) => {
                if terms.insert(term, ()).is_some() {
                    continue;
                }
                s.store.counters.frames += 1;
                if s.store.contains_dependent(term) {
                    return false;
                }
                match *s.store.term(term) {
                    Term::Bound {
                        symbol,
                        environment,
                        ..
                    } => {
                        pending.push(Input::Context(symbol, environment, true));
                    }
                    Term::Family {
                        symbol,
                        environment,
                        ..
                    } => {
                        pending.push(Input::Context(symbol, environment, false));
                    }
                    Term::Nominal { symbol, .. } => {
                        pending.push(Input::Context(symbol, s.store.empty_environment(), true));
                    }
                    Term::Application {
                        family,
                        arguments,
                        category,
                    } => {
                        pending.push(Input::Term(family));
                        pending.extend(s.store.elements(arguments).map(Input::Term));
                        if let Some(&(symbol, environment)) = s.selected.get(&term) {
                            pending.push(Input::Context(symbol, environment, true));
                        } else if matches!(category, Category::Module | Category::Component) {
                            return false;
                        }
                    }
                    Term::ContextualField { referent, owner } => {
                        pending.push(Input::Term(referent));
                        pending.push(Input::Term(owner));
                    }
                    Term::IdentityRole { owner } => pending.push(Input::Term(owner)),
                    Term::Component { definition, .. } | Term::Surface(definition) => {
                        pending.push(Input::Term(definition));
                    }
                    Term::Alias { reference, target }
                    | Term::Declared {
                        reference, target, ..
                    } => {
                        pending.push(Input::Term(reference));
                        pending.push(Input::Term(target));
                    }
                    Term::FamilyView {
                        family,
                        formal,
                        environment,
                        ..
                    } => {
                        pending.push(Input::Term(family));
                        pending.push(Input::Context(formal, environment, false));
                    }
                    Term::Pack(pack) => {
                        pending.extend(s.store.elements(pack).map(Input::Term));
                    }
                    Term::Sequence { fixed, tail } => {
                        pending.extend(s.store.elements(fixed).map(Input::Term));
                        pending.extend(tail.map(Input::Term));
                    }
                    Term::Constant { ty, .. } => {
                        pending.push(Input::Term(ty));
                    }
                    Term::PackBuiltin(_) => {}
                    _ => {
                        return false;
                    }
                }
            }
        }
    }
    true
}
