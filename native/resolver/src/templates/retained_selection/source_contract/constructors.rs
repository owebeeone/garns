//! Parameter obligations for the language's row/context policy constructors.
use super::super::source_uses::{UseOp, request};
use super::*;
use crate::cst::nodes;
use crate::templates::reference_uses::UseContext;

pub(super) async fn requirements<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    actual: TermId,
    expected: TermId,
    site: u32,
    depth: usize,
) -> Answer<Option<Vec<(TermId, TermId)>>> {
    let (name, required, parameters, scope, environment, uc) = {
        let mut s = host.borrow_mut();
        let Some((constructor, _)) = s.constructed_constraint(expected) else {
            return Ok(None);
        };
        let name = s.core.symbol(constructor).name.clone();
        if !matches!(name.as_str(), "row" | "context") {
            return Ok(None);
        }
        let Term::Application { arguments, .. } = *s.store.term(s.store.unalias(expected)) else {
            unreachable!()
        };
        let required: Vec<_> = s.store.elements(arguments).collect();
        if let Some((other, _)) = s.constructed_constraint(actual) {
            let Term::Application { arguments, .. } = *s.store.term(s.store.unalias(actual)) else {
                unreachable!()
            };
            return Ok((s.core.symbol(other).name == name
                && s.store.len(arguments) == required.len())
            .then(Vec::new));
        }
        let (at, at_scope) = s.syntax_nodes[site as usize];
        let Some((symbol, environment)) = s.application_context(actual, at, at_scope)? else {
            return Ok(None);
        };
        let view = s.core.symbol(symbol);
        if !matches!(view.kind(), Kind::Policy | Kind::Predicate) {
            return Ok(None);
        }
        let parameters: Vec<_> = view
            .origin
            .node()
            .and_then(|node| s.core.grammar().first(node, "parameters"))
            .map(|parameters| {
                nodes(parameters)
                    .filter(|node| s.core.grammar().is(node, "parameter"))
                    .filter_map(|parameter| nodes(parameter).nth(1))
                    .collect()
            })
            .unwrap_or_default();
        if parameters.len() != required.len() {
            return Ok(None);
        }
        let scope = view.members().unwrap_or(view.scope);
        let uc = UseContext {
            token: s.substitution.fresh_token(),
            environment: s.uses.empty_environment(),
        };
        (name, required, parameters, scope, environment, uc)
    };
    let mut pairs = Vec::with_capacity(parameters.len());
    for (parameter, required) in parameters.into_iter().zip(required) {
        let child = host.borrow_mut().source_site(parameter, scope);
        let mut provided = request(
            context,
            key,
            host,
            UseOp::TypeReference(child),
            environment,
            uc,
            depth + 1,
        )
        .await
        .map_err(|failure| failure.diagnostic)?;
        let resource = {
            let mut s = host.borrow_mut();
            let (at, scope) = s.syntax_nodes[site as usize];
            let target = s
                .application_context(required, at, scope)?
                .is_some_and(|(symbol, _)| s.core.symbol(symbol).kind() == Kind::Target);
            let variable = matches!(s.store.term(s.store.unalias(required)), Term::Variable{domain,..} if domain.accepts(Category::Target));
            name == "row" || target || variable
        };
        if resource {
            let Some(target) = super::super::source_roles::identity_target(
                context,
                key,
                host,
                provided,
                site,
                uc,
                depth + 1,
            )
            .await
            .map_err(|failure| failure.diagnostic)?
            else {
                return Ok(None);
            };
            provided = target;
        }
        pairs.push((host.borrow().uses.get(provided).term, required));
    }
    Ok(Some(pairs))
}
