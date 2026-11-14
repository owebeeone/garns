//! Nominal intent ancestry resolves declared carriers as scheduler dependencies.
use super::*;

fn arguments(s: &Session<'_>, mut term: TermId) -> Option<PackId> {
    loop {
        term = s.store.unalias(term);
        match *s.store.term(term) {
            Term::Declared { reference, .. } => term = reference,
            Term::Application { arguments, .. } => return Some(arguments),
            _ => return None,
        }
    }
}

pub(super) async fn requirements<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    mut actual: TermId,
    expected: TermId,
    site: u32,
    mut depth: usize,
) -> Answer<Option<Vec<(TermId, TermId)>>> {
    let (at, scope) = host.borrow().syntax_nodes[site as usize];
    let expected_symbol = host
        .borrow_mut()
        .application_context(expected, at, scope)?
        .expect("nominal expected context")
        .0;
    let mut seen = crate::intern::map();
    loop {
        let next = {
            let mut s = host.borrow_mut();
            s.budget(depth, at, scope)?;
            if s.store.contains_dependent(actual) {
                return Ok(Some(Vec::new()));
            }
            let Some((symbol, environment)) = s.application_context(actual, at, scope)? else {
                return Ok(None);
            };
            if symbol == expected_symbol {
                let expected_args = arguments(&s, expected);
                let Some(expected_args) = expected_args.filter(|&pack| s.store.len(pack) != 0)
                else {
                    return Ok(Some(Vec::new()));
                };
                let Some(actual_args) = arguments(&s, actual) else {
                    return Ok(None);
                };
                if s.store.len(actual_args) != s.store.len(expected_args) {
                    return Ok(None);
                }
                let mut pairs = Vec::new();
                for (a, e) in s
                    .store
                    .elements(actual_args)
                    .zip(s.store.elements(expected_args))
                {
                    pairs.push((a, e));
                    pairs.push((e, a));
                }
                return Ok(Some(pairs));
            }
            if seen.insert(symbol, ()).is_some() {
                return Ok(None);
            }
            let view = s.core.symbol(symbol);
            match view.kind() {
                Kind::Type => Some((Source::Alias(symbol, site), environment)),
                Kind::Intent => view
                    .declaration()
                    .and_then(|view| view.declared_type)
                    .map(|node| (node, view.members().unwrap_or(view.scope)))
                    .map(|(node, scope)| {
                        (
                            Source::TypeReference(s.source_site(node, scope)),
                            environment,
                        )
                    }),
                _ => None,
            }
        };
        let Some((source, environment)) = next else {
            return Ok(None);
        };
        actual = term(context, key, host, source, environment, depth + 1).await?;
        depth += 1;
    }
}
