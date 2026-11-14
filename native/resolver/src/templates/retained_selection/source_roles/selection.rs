use super::*;

pub(in crate::templates::retained_selection) async fn finish<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    receiver: TermId,
    raw: TermId,
    target: UseId,
    name: u32,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (canonical, owner, environment, is_field) = {
        let mut s = host.borrow_mut();
        let value = s.uses.get(target);
        let existing = s.contextual_field(value.term);
        let canonical = existing.map_or(s.store.unalias(value.term), |(field, _)| field);
        let (at, scope) = s.syntax_nodes[site as usize];
        let identity = s
            .application_context(canonical, at, scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(value.member_evidence),
            })?;
        let Some((symbol, environment)) = identity else {
            return Ok(target);
        };
        let is_field = s.core.symbol(symbol).kind() == Kind::Field;
        let owner = if let Some((_, owner)) = existing {
            Some(owner)
        } else {
            let identity = s
                .application_context(receiver, at, scope)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    cause: FailureCause::Ordinary(value.member_evidence),
                })?;
            identity.and_then(|(symbol, environment)| {
                if matches!(
                    s.core.symbol(symbol).kind(),
                    Kind::Target | Kind::Source | Kind::View
                ) {
                    let environment = s.declaration_environment(symbol, environment);
                    let category = super::super::resolve::category(s.core.symbol(symbol).kind())
                        .unwrap_or(Category::Module);
                    Some(s.store.intern(Term::Bound {
                        symbol,
                        environment,
                        category,
                    }))
                } else {
                    None
                }
            })
        };
        (
            canonical,
            owner,
            s.declaration_environment(symbol, environment),
            is_field,
        )
    };
    if !is_field {
        return Ok(target);
    }
    let ty = field_type(context, key, host, target, site, uc, depth + 1).await?;
    let mut s = host.borrow_mut();
    let result_type = s.uses.get(ty).term;
    let term = if let Some(owner) = owner {
        s.store.intern(Term::ContextualField {
            referent: canonical,
            owner,
        })
    } else {
        canonical
    };
    s.member_selections.insert(
        (receiver, name, site, key.environment, key.effects),
        crate::templates::MemberSelection {
            receiver,
            raw_source: raw,
            canonical_field: canonical,
            role_owner: owner,
            result_type,
            selected_environment: environment,
            name,
            site,
            caller_environment: key.environment,
            effects: key.effects,
        },
    );
    let value = s.uses.get(target);
    if term == value.term {
        return Ok(target);
    }
    let result = s.uses.derived(ArgumentUse { term, ..value });
    s.uses.record_base(result, target);
    Ok(result)
}
