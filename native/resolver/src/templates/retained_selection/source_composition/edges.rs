use super::*;

#[derive(Clone, Debug)]
pub(crate) struct CompositionEdge {
    pub owner: TermId,
    pub target: TermId,
    pub shared: bool,
    pub alias: Option<String>,
    pub visibility: Visibility,
}

pub(super) struct EdgeUse {
    pub(super) edge: CompositionEdge,
    pub(super) argument: UseId,
}

pub(super) async fn edges<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    receiver: UseId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> std::result::Result<Vec<EdgeUse>, UseFailure> {
    let (owner, environment, specs, value) = {
        let mut s = host.borrow_mut();
        let value = s.uses.get(receiver);
        let Some((owner, environment, _)) =
            super::source_task::member_context(&mut s, value.term, site).map_err(|diagnostic| {
                UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(value.member_evidence),
                }
            })?
        else {
            return Ok(Vec::new());
        };
        let view = s.core.symbol(owner);
        if !matches!(view.kind(), Kind::Module | Kind::World | Kind::Deployment) {
            s.namespace_dependencies
                .insert((value.term, key.effects), Vec::new());
            s.composition_edges
                .insert((value.term, key.effects), Vec::new());
            return Ok(Vec::new());
        }
        let Some(node) = view.origin.node() else {
            return Ok(Vec::new());
        };
        let g = s.core.grammar();
        let mut specs = Vec::new();
        if view.kind() == Kind::Deployment {
            if let Some(target) = g.first(node, "path") {
                specs.push((target, None, Visibility::Public, false));
            }
        }
        for base in nodes(node).filter(|node| g.is(node, "base_spec")) {
            if let Some(target) = g.first(base, "type_ref") {
                let alias = g
                    .first(base, "name")
                    .and_then(crate::cst::first_text)
                    .map(str::to_owned);
                specs.push((target, alias, Visibility::Public, false));
            }
        }
        let body = nodes(node).find(|node| matches!(g.rule(node), "module_body" | "world_body"));
        if let Some(body) = body {
            for base in nodes(body).filter(|node| g.is(node, "shared_inherit")) {
                let target = g.first(base, "path").expect("shared path");
                let alias = g
                    .first(base, "name")
                    .and_then(crate::cst::first_text)
                    .map(str::to_owned);
                let visibility = g.first(base, "visibility").and_then(crate::cst::first_text);
                let visibility = match visibility {
                    Some("public") => Visibility::Public,
                    Some("protected") => Visibility::Protected,
                    _ => Visibility::Private,
                };
                specs.push((target, alias, visibility, true));
            }
        }
        (owner, environment, specs, value)
    };
    let mut result = Vec::with_capacity(specs.len());
    let mut aliases = crate::intern::map();
    let mut dependencies = Vec::new();
    for (target, alias, visibility, shared) in specs {
        if let Some(name) = &alias {
            let s = host.borrow();
            let local = s
                .core
                .symbol(owner)
                .members()
                .and_then(|members| s.core.names(members).get(name));
            let collision =
                local.is_some_and(|symbol| !shared || s.core.symbol(symbol).kind() != Kind::Shared);
            if collision || aliases.insert(name.clone(), ()).is_some() {
                return Err(error(
                    &s,
                    site,
                    "E_INHERITANCE_ALIAS",
                    format!("colliding inheritance alias {name}"),
                ));
            }
        }
        let target_site = {
            let mut s = host.borrow_mut();
            let scope = s.core.symbol(owner).members().expect("module members");
            let site = s.source_site(target, scope);
            if !shared && !s.composition_header_sites.contains_key(&site) {
                // Base header names use the lexical/formal declaration frame;
                // consulting the bases being formed would create a false SCC.
                let mut pending = vec![target];
                while let Some(node) = pending.pop() {
                    let child = s.source_site(node, scope);
                    s.composition_header_sites.insert(child, ());
                    pending.extend(nodes(node));
                }
            }
            site
        };
        let formed: UseAnswer = async {
            let mut argument = request(
                context,
                key,
                host,
                UseOp::Reference(target_site),
                environment,
                UseContext {
                    environment: value.environment,
                    ..uc
                },
                depth + 1,
            )
            .await?;
            if !shared {
                let needs_application = {
                    let s = host.borrow();
                    matches!(
                        s.store.term(s.store.unalias(s.uses.get(argument).term)),
                        Term::Family { .. }
                            | Term::Nominal {
                                category: Category::Module,
                                ..
                            }
                            | Term::Bound {
                                category: Category::Module,
                                ..
                            }
                    )
                };
                if needs_application {
                    argument = request(
                        context,
                        key,
                        host,
                        UseOp::Apply(argument, target_site),
                        environment,
                        UseContext {
                            environment: value.environment,
                            ..uc
                        },
                        depth + 1,
                    )
                    .await?;
                }
            }
            Ok(argument)
        }
        .await;
        let mut argument = match formed {
            Ok(argument) => argument,
            Err(failure)
                if !key.effects && failure.diagnostic.code == "E_SCHEDULER_UNSUPPORTED" =>
            {
                // A closed selected owner's ordinary edge is an existing
                // observation, not permission to allocate in an alias/probe.
                let mut s = host.borrow_mut();
                let cached_owner = s.composition_owners.get(&(owner, environment)).copied();
                let receipt = cached_owner
                    .and_then(|owner| s.composition_edges.get(&(owner, true)))
                    .and_then(|edges| edges.get(result.len()))
                    .cloned();
                let Some(receipt) = receipt else {
                    return Err(failure);
                };
                let target = if !shared {
                    match *s.store.term(receipt.target) {
                        Term::Component { definition, .. } => definition,
                        _ => receipt.target,
                    }
                } else {
                    receipt.target
                };
                let (node, scope) = s.syntax_nodes[target_site as usize];
                let origin = s.use_site(node, scope);
                let argument = s.fallback_argument(target, origin, value.member_evidence);
                if let Some((_, semantic, _)) =
                    super::source_task::member_context(&mut s, target, target_site).map_err(
                        |diagnostic| UseFailure {
                            diagnostic,
                            cause: FailureCause::Ordinary(value.member_evidence),
                        },
                    )?
                {
                    s.view_argument_environment(argument, semantic)
                } else {
                    argument
                }
            }
            Err(failure) => return Err(failure),
        };
        let mut s = host.borrow_mut();
        let actual = s.uses.get(argument);
        let mut target = s.store.unalias(actual.term);
        if shared {
            if !matches!(s.store.term(target), Term::Component { .. }) {
                if s.store.category(target).is_none() && s.store.contains_dependent(target) {
                    if s.store.environment_instance(environment).is_none() {
                        dependencies.push(NamespaceDependency {
                            target,
                            argument,
                            site: target_site,
                            kind: NamespaceDependencyKind::SharedTarget,
                            alias,
                            visibility,
                        });
                        continue;
                    }
                    return Err(error(
                        &s,
                        target_site,
                        "E_SCHEDULER_UNSUPPORTED",
                        "pending shared inheritance is not yet supported",
                    ));
                }
                return Err(error(
                    &s,
                    target_site,
                    "E_SHARED_INSTANCE",
                    "shared inheritance requires a selected component",
                ));
            }
        } else {
            let Some((selected, _, _)) =
                super::source_task::member_context(&mut s, target, target_site).map_err(
                    |diagnostic| UseFailure {
                        diagnostic,
                        cause: FailureCause::Ordinary(actual.member_evidence),
                    },
                )?
            else {
                if s.store.contains_dependent(target)
                    && s.store.environment_instance(environment).is_none()
                {
                    dependencies.push(NamespaceDependency {
                        target,
                        argument,
                        site: target_site,
                        kind: NamespaceDependencyKind::InheritedTarget,
                        alias,
                        visibility,
                    });
                    continue;
                }
                return Err(error(
                    &s,
                    target_site,
                    "E_SCHEDULER_UNSUPPORTED",
                    "pending inheritance is not yet supported",
                ));
            };
            let expected = if s.core.symbol(owner).kind() == Kind::Deployment {
                Kind::Deployment
            } else {
                Kind::Module
            };
            if s.core.symbol(selected).kind() != expected {
                return Err(error(
                    &s,
                    target_site,
                    "E_PARENT_KIND",
                    format!("inheritance requires a {}", expected.as_str()),
                ));
            }
            if let Some(instance) = s.store.environment_instance(environment) {
                if alias.is_none() && s.core.symbol(owner).kind() != Kind::Deployment {
                    let storage = s.core.symbol(selected).members().is_some_and(|members| {
                        s.core.names(members).iter().any(|(_, member)| {
                            let member = s.core.symbol(member);
                            let flags = member
                                .declaration()
                                .map(|view| view.modifiers)
                                .unwrap_or_default();
                            member.kind() == Kind::Target
                                && !flags.contains(Modifier::Extern)
                                && !flags.contains(Modifier::Associated)
                        })
                    });
                    if storage {
                        return Err(error(
                            &s,
                            target_site,
                            "E_INHERITANCE_NAME",
                            "inherited storage requires an explicit as name",
                        ));
                    }
                }
                target = s.store.intern(Term::Component {
                    instance,
                    definition: target,
                });
                argument = s.uses.derived(ArgumentUse {
                    term: target,
                    ..actual
                });
            }
        }
        let argument = s.uses.decorate_argument(argument, value.member_evidence);
        result.push(EdgeUse {
            edge: CompositionEdge {
                owner: value.term,
                target,
                shared,
                alias,
                visibility,
            },
            argument,
        });
    }
    for edge in result
        .iter()
        .filter(|edge| !edge.edge.shared && edge.edge.alias.is_some())
    {
        let alias = edge.edge.alias.as_deref().unwrap();
        for other in &result {
            let mut s = host.borrow_mut();
            let identity = super::source_task::member_context(&mut s, other.edge.target, site)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(value.member_evidence),
                })?;
            let conflict = identity
                .and_then(|(symbol, _, _)| s.core.symbol(symbol).members())
                .and_then(|members| s.core.names(members).get(alias))
                .is_some_and(|symbol| s.core.symbol(symbol).visibility != Visibility::Private);
            if conflict {
                return Err(error(
                    &s,
                    site,
                    "E_INHERITANCE_ALIAS",
                    format!("inheritance alias {alias} collides with an inherited member"),
                ));
            }
        }
    }
    if key.effects {
        host.borrow_mut()
            .composition_owners
            .insert((owner, environment), value.term);
    }
    host.borrow_mut()
        .namespace_dependencies
        .insert((value.term, key.effects), dependencies);
    host.borrow_mut().composition_edges.insert(
        (value.term, key.effects),
        result.iter().map(|edge| edge.edge.clone()).collect(),
    );
    Ok(result)
}
