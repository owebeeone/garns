use super::*;

struct Frame {
    owner: SymbolId,
    environment: EnvironmentId,
    protected: bool,
    own: Option<UseId>,
    edges: Vec<EdgeUse>,
    next: usize,
    found: Vec<(UseId, bool)>,
    incoming_shared: bool,
    hidden: Option<SymbolId>,
    pending: Vec<UseId>,
}

pub(in crate::templates::retained_selection) async fn lookup<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    receiver: UseId,
    name: u32,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let mut stack: Vec<Frame> = Vec::new();
    let mut active = crate::intern::map();
    let mut next = Some((receiver, false, false, false));
    loop {
        if let Some((receiver, inherited, protected, incoming_shared)) = next.take() {
            let identity = {
                let mut s = host.borrow_mut();
                let value = s.uses.get(receiver);
                let (at, scope) = s.syntax_nodes[site as usize];
                s.budget(depth + stack.len(), at, scope)
                    .map_err(|diagnostic| UseFailure {
                        diagnostic,
                        cause: FailureCause::Ordinary(s.uses.closed()),
                    })?;
                super::source_task::member_context(&mut s, value.term, site).map_err(
                    |diagnostic| UseFailure {
                        diagnostic,
                        cause: FailureCause::Ordinary(value.member_evidence),
                    },
                )?
            };
            let Some((owner, environment, surface)) = identity else {
                let mut s = host.borrow_mut();
                let value = s.uses.get(receiver);
                let name = s.retained_member_names.get(name).clone();
                let term = s.store.intern(Term::Member {
                    receiver: value.term,
                    name,
                });
                return Ok(s.uses.derived(ArgumentUse {
                    term,
                    kind_evidence: value.member_evidence,
                    ..value
                }));
            };
            if active.insert((owner, environment), ()).is_some() {
                return Err(error(
                    &host.borrow(),
                    site,
                    "E_INHERITANCE_CYCLE",
                    "cyclic inherited member lookup",
                ));
            }
            let (own, hidden) = {
                let mut s = host.borrow_mut();
                let value = s.uses.get(receiver);
                match super::source_task::member_identity_access(
                    &mut s, value.term, name, site, inherited, protected,
                ) {
                    Ok(Some(super::source_task::MemberIdentity::Found(symbol, environment)))
                        if s.core.symbol(symbol).kind() != Kind::Shared =>
                    {
                        let category =
                            super::super::resolve::category(s.core.symbol(symbol).kind())
                                .unwrap_or(Category::Module);
                        let term = s.store.intern(Term::Bound {
                            symbol,
                            environment,
                            category,
                        });
                        (Some(s.uses.derived(ArgumentUse { term, ..value })), None)
                    }
                    Ok(Some(super::source_task::MemberIdentity::Hidden(symbol))) => {
                        (None, Some(symbol))
                    }
                    Ok(_) => (None, None),
                    Err(diagnostic) if diagnostic.code == "E_MEMBER" => (None, None),
                    Err(diagnostic) => {
                        return Err(UseFailure {
                            diagnostic,
                            cause: FailureCause::Ordinary(value.member_evidence),
                        });
                    }
                }
            };
            let edge_uses =
                edges(context, key, host, receiver, site, uc, depth + stack.len()).await?;
            let scope = host.borrow().syntax_nodes[site as usize].1;
            let protected = !surface && (protected || inside(&host.borrow(), owner, scope));
            let (pending, pending_aliases) = {
                let s = host.borrow();
                let dependencies = s
                    .namespace_dependencies
                    .get(&(s.uses.get(receiver).term, key.effects));
                let visible = dependencies.into_iter().flatten().filter(|dependency| {
                    s.source_surface_dependency_eligible(dependency) || protected
                });
                let mut pending = Vec::new();
                let mut aliases = Vec::new();
                for dependency in visible {
                    pending.push(dependency.argument);
                    if dependency.alias.as_deref()
                        == Some(s.retained_member_names.get(name).as_str())
                    {
                        aliases.push((
                            dependency.argument,
                            dependency.kind == NamespaceDependencyKind::SharedTarget,
                        ));
                    }
                }
                (pending, aliases)
            };
            stack.push(Frame {
                owner,
                environment,
                protected,
                own,
                edges: edge_uses,
                next: 0,
                found: pending_aliases,
                incoming_shared,
                hidden,
                pending,
            });
        }
        let frame = stack.last_mut().expect("lookup frame");
        if let Some(edge) = frame.edges.get(frame.next) {
            frame.next += 1;
            let visible = edge.edge.visibility == Visibility::Public || frame.protected;
            if edge.edge.shared && !visible {
                continue;
            }
            if edge.edge.alias.as_deref()
                == Some(host.borrow().retained_member_names.get(name).as_str())
            {
                frame.found.push((edge.argument, edge.edge.shared));
                continue;
            }
            next = Some((edge.argument, true, frame.protected, edge.edge.shared));
            continue;
        }
        let frame = stack.pop().unwrap();
        active.remove(&(frame.owner, frame.environment));
        let mut s = host.borrow_mut();
        let found = choose(&mut s, &frame, site)?;
        let contract =
            if let Some(own) = frame.own {
                let term = s.uses.get(own).term;
                match s.store.term(term) {
                    Term::Bound { symbol, .. }
                        if s.core.symbol(frame.owner).kind() != Kind::Deployment
                            && s.core.symbol(*symbol).kind() != Kind::NameAlias
                            && s.core.symbol(*symbol).declaration().is_some_and(
                                |declaration| declaration.modifiers.contains(Modifier::Override),
                            ) =>
                    {
                        frame
                            .found
                            .first()
                            .map(|&(base, _)| (term, s.uses.get(base).term))
                    }
                    _ => None,
                }
            } else {
                None
            };
        drop(s);
        if let Some((own, base)) = contract {
            super::contracts::validate(
                context,
                key,
                host,
                own,
                base,
                site,
                uc,
                depth + stack.len(),
            )
            .await?;
        }
        if let Some(parent) = stack.last_mut() {
            parent.pending.extend(frame.pending.iter().copied());
            if found.is_none() && !frame.incoming_shared && parent.hidden.is_none() {
                parent.hidden = frame.hidden;
            }
            if let Some(found) = found {
                parent.found.push((found, frame.incoming_shared));
            }
        } else {
            if found.is_none()
                && !frame.pending.is_empty()
                && !(frame.protected && frame.hidden.is_some())
            {
                let mut s = host.borrow_mut();
                let value = s.uses.get(receiver);
                let name = s.retained_member_names.get(name).clone();
                let term = s.store.intern(Term::Member {
                    receiver: value.term,
                    name,
                });
                let mut evidence = value.member_evidence;
                for dependency in frame.pending {
                    let dependency = s.uses.get(dependency).member_evidence;
                    evidence = s.uses.join(evidence, dependency);
                }
                return Ok(s.uses.derived(ArgumentUse {
                    term,
                    kind_evidence: evidence,
                    member_evidence: evidence,
                    ..value
                }));
            }
            return found.ok_or_else(|| {
                let s = host.borrow();
                let mut failure = error(
                    &s,
                    site,
                    if frame.protected && frame.hidden.is_some() {
                        "E_VISIBILITY"
                    } else {
                        "E_MEMBER"
                    },
                    format!("no member {}", s.retained_member_names.get(name)),
                );
                if frame.protected
                    && let Some(symbol) = frame.hidden
                {
                    failure.diagnostic.related.push(s.core.note(symbol));
                }
                failure.cause = FailureCause::Ordinary(s.uses.get(receiver).member_evidence);
                failure
            });
        }
    }
}

fn choose(
    s: &mut Session<'_>,
    frame: &Frame,
    site: u32,
) -> std::result::Result<Option<UseId>, UseFailure> {
    let mut found = crate::intern::map();
    for &(argument, shared) in &frame.found {
        found
            .entry(s.uses.get(argument).term)
            .or_insert((argument, shared));
    }
    if let Some(own) = frame.own {
        let Term::Bound { symbol, .. } = *s.store.term(s.uses.get(own).term) else {
            unreachable!()
        };
        let view = s.core.symbol(symbol);
        if found
            .values()
            .any(|&(id, _)| !matches!(s.store.term(s.uses.get(id).term), Term::Bound { .. }))
        {
            return Err(error(
                s,
                site,
                "E_INHERITANCE_ALIAS",
                "inheritance alias collides with a local declaration",
            ));
        }
        if s.core.symbol(frame.owner).kind() == Kind::Deployment
            || view.kind() == Kind::NameAlias
            || matches!(view.entity, Entity::Formal(_))
        {
            return Ok(Some(own));
        }
        let modifiers = view
            .declaration()
            .map(|view| view.modifiers)
            .unwrap_or_default();
        if found.values().any(|&(_, shared)| shared) {
            return Err(error(
                s,
                site,
                "E_SHARED_OVERRIDE",
                "shared members cannot be overridden",
            ));
        }
        if !found.is_empty() {
            if !modifiers.contains(Modifier::Override) {
                return Err(error(
                    s,
                    site,
                    "E_OVERRIDE_REQUIRED",
                    "inherited declaration requires override",
                ));
            }
            if found.len() != 1 {
                return Err(error(s, site, "E_AMBIGUOUS", "ambiguous override target"));
            }
            let target = s.uses.get(found.values().next().unwrap().0).term;
            let Term::Bound { symbol: base, .. } = *s.store.term(target) else {
                unreachable!()
            };
            let base_view = s.core.symbol(base);
            let base_modifiers = base_view
                .declaration()
                .map(|view| view.modifiers)
                .unwrap_or_default();
            if base_modifiers.contains(Modifier::Final)
                || !base_modifiers.contains(Modifier::Replaceable)
            {
                return Err(error(
                    s,
                    site,
                    "E_OVERRIDE_FORBIDDEN",
                    "inherited declaration is not replaceable",
                ));
            }
            if view.kind() != base_view.kind() {
                return Err(error(
                    s,
                    site,
                    "E_OVERRIDE_KIND",
                    "override changes declaration kind",
                ));
            }
        } else if modifiers.contains(Modifier::Override) {
            return Err(error(
                s,
                site,
                "E_OVERRIDE_MISSING",
                "override has no inherited target",
            ));
        }
        return Ok(Some(own));
    }
    if found.len() > 1 {
        let alias = found
            .values()
            .any(|&(id, _)| !matches!(s.store.term(s.uses.get(id).term), Term::Bound { .. }));
        return Err(error(
            s,
            site,
            if alias {
                "E_INHERITANCE_ALIAS"
            } else {
                "E_AMBIGUOUS"
            },
            "ambiguous inherited member",
        ));
    }
    Ok(found.values().next().map(|&(argument, _)| argument))
}
