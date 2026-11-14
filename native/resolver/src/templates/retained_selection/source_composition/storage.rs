//! Storage-name admission walks actual selected component views and aliases.
//! Source references/creations remain dependencies of the enclosing scheduler.
use super::*;

struct Frame {
    term: TermId,
    children: Vec<(TermId, bool)>,
    next: usize,
    storage: bool,
    unnamed: bool,
}

pub(super) async fn validate<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    receiver: TermId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> Answer<()> {
    // Library definitions have no selected storage graph. The ordinary selected
    // consumer calls this again with a component view and bound captures.
    if host.borrow().component_view_context(receiver).is_none() {
        return Ok(());
    }
    let mut pending = Some((receiver, false));
    let mut stack: Vec<Frame> = Vec::new();
    let mut active = crate::intern::map();
    let mut completed = crate::intern::map();
    loop {
        if let Some((term, unnamed)) = pending.take() {
            if let Some(&storage) = completed.get(&term) {
                if unnamed && storage {
                    let s = host.borrow();
                    let (at, scope) = s.syntax_nodes[site as usize];
                    return s.fail(
                        "E_INHERITANCE_NAME",
                        "inherited storage requires an explicit as name",
                        at,
                        scope,
                    );
                }
                if let Some(parent) = stack.last_mut() {
                    parent.storage |= storage;
                }
                continue;
            }
            let (symbol, environment) = {
                let mut s = host.borrow_mut();
                let (at, scope) = s.syntax_nodes[site as usize];
                s.budget(depth + stack.len(), at, scope)?;
                let Some((symbol, environment, _)) =
                    super::super::source_task::member_context(&mut s, term, site)?
                else {
                    return s.fail(
                        "E_SCHEDULER_UNSUPPORTED",
                        "pending selected storage composition is not yet supported",
                        at,
                        scope,
                    );
                };
                (symbol, environment)
            };
            if active.insert(term, ()).is_some() {
                let s = host.borrow();
                let (at, scope) = s.syntax_nodes[site as usize];
                return s.fail(
                    "E_INHERITANCE_CYCLE",
                    "cyclic selected storage composition",
                    at,
                    scope,
                );
            }
            let (kind, members) = {
                let s = host.borrow();
                let view = s.core.symbol(symbol);
                (
                    view.kind(),
                    view.members()
                        .map(|scope| {
                            s.core
                                .names(scope)
                                .iter()
                                .map(|(_, symbol)| symbol)
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default(),
                )
            };
            let mut children = Vec::new();
            let mut storage = kind == Kind::Target;
            if matches!(kind, Kind::Module | Kind::World) {
                let (argument, missing) = {
                    let mut s = host.borrow_mut();
                    let (at, scope) = s.syntax_nodes[site as usize];
                    let origin = s.use_site(at, scope);
                    let closed = s.uses.closed();
                    let argument = s.fallback_argument(term, origin, closed);
                    let missing = s.retained_member_names.intern(String::new()).0;
                    (argument, missing)
                };
                let already_completed = host.borrow().completed_composition_edges(term).is_some();
                if !already_completed {
                    match lookup(
                        context,
                        key,
                        host,
                        argument,
                        missing,
                        site,
                        uc,
                        depth + stack.len(),
                    )
                    .await
                    {
                        Ok(_) => {}
                        Err(error) if error.diagnostic.code == "E_MEMBER" => {}
                        Err(error) => return Err(error.diagnostic),
                    }
                }
                if let Some(edges) = host.borrow().composition_edges.get(&(term, key.effects)) {
                    children.extend(
                        edges
                            .iter()
                            .map(|edge| (edge.target, !edge.shared && edge.alias.is_none())),
                    );
                }
                for member in members {
                    let (kind, flags, component, origin) = {
                        let s = host.borrow();
                        let view = s.core.symbol(member);
                        let component = matches!(&view.entity, Entity::Formal(formal) if formal.role == crate::declarations::model::FormalRole::Tagged(crate::declarations::kinds::ParameterKind::Component));
                        (
                            view.kind(),
                            view.declaration()
                                .map(|view| view.modifiers)
                                .unwrap_or_default(),
                            component,
                            view.origin.node().map(|node| (node, view.scope)),
                        )
                    };
                    if kind == Kind::Target
                        && !flags.contains(Modifier::Extern)
                        && !flags.contains(Modifier::Associated)
                    {
                        storage = true;
                    }
                    if !matches!(kind, Kind::Instance | Kind::NameAlias) && !component {
                        continue;
                    }
                    let Some((at, scope)) = origin else {
                        continue;
                    };
                    if kind == Kind::Instance
                        && host.borrow().component_view_context(term).is_none()
                    {
                        let s = host.borrow();
                        return s.fail(
                            "E_SCHEDULER_UNSUPPORTED",
                            "unselected module definitions cannot allocate storage descendants",
                            at,
                            scope,
                        );
                    }
                    let child_site = host.borrow_mut().source_site(at, scope);
                    let child = super::super::source_task::term(
                        context,
                        key,
                        host,
                        super::super::source_task::Source::Symbol(member, child_site),
                        environment,
                        depth + stack.len() + 1,
                    )
                    .await?;
                    let child_kind = {
                        let mut s = host.borrow_mut();
                        super::super::source_task::member_context(&mut s, child, child_site)?
                            .map(|(symbol, _, _)| s.core.symbol(symbol).kind())
                    };
                    if child_kind == Some(Kind::Target) {
                        storage = true;
                    } else if matches!(child_kind, Some(Kind::Module | Kind::World)) {
                        children.push((child, false));
                    }
                }
            }
            stack.push(Frame {
                term,
                children,
                next: 0,
                storage,
                unnamed,
            });
        }
        let Some(frame) = stack.last_mut() else {
            return Ok(());
        };
        if let Some(&child) = frame.children.get(frame.next) {
            frame.next += 1;
            pending = Some(child);
            continue;
        }
        let frame = stack.pop().unwrap();
        active.remove(&frame.term);
        if frame.unnamed && frame.storage {
            let s = host.borrow();
            let (at, scope) = s.syntax_nodes[site as usize];
            return s.fail(
                "E_INHERITANCE_NAME",
                "inherited storage requires an explicit as name",
                at,
                scope,
            );
        }
        completed.insert(frame.term, frame.storage);
        if let Some(parent) = stack.last_mut() {
            parent.storage |= frame.storage;
        }
    }
}
