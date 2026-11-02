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
    let mut definition = term(
        context,
        key,
        host,
        Source::Reference(target_site, false),
        key.environment,
        depth + 1,
    )
    .await?;
    definition = host.borrow().store.unalias(definition);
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
        definition = term(
            context,
            key,
            host,
            Source::Apply(definition, site),
            key.environment,
            depth + 1,
        )
        .await?;
        definition = host.borrow().store.unalias(definition);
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
    // An empty actual pack does not establish closedness of a nested
    // definition: its lexical owners may still have unbound formals.
    let mut captured = Some(selected);
    while let Some(owner) = captured {
        let view = s.core.symbol(owner);
        for &formal in &view.formals {
            if s.store
                .binding(environment, formal)
                .is_none_or(|value| s.store.contains_dependent(value))
            {
                return s.fail(
                    "E_SCHEDULER_UNSUPPORTED",
                    "creation has an unbound lexical capture",
                    at,
                    scope,
                );
            }
        }
        captured = match s.core.scope(view.scope).role {
            crate::declarations::model::ScopeRole::Owned(parent) => Some(parent),
            _ => None,
        };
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
    Ok(s.store.intern(Term::Component {
        instance,
        definition,
    }))
}
