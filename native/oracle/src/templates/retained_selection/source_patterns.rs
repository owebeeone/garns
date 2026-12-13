//! Pattern aliases form their targets as dependencies, retaining a syntax recipe
//! only for the part whose meaning depends on later captures.
use super::source_task::{Source, term};
use super::*;
pub(super) async fn application<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    family: TermId,
    arguments: PackId,
    symbol: SymbolId,
    whole: &'a Value,
    scope: ScopeId,
    steps: usize,
    depth: usize,
) -> Answer<TermId> {
    let (mut family, mut arguments, mut symbol, mut depth) = (family, arguments, symbol, depth);
    // Forward contract layers iteratively: reshaping a family view does not
    // need another native-stack continuation or a second application driver.
    let (kind, outer, signature) = loop {
        host.borrow_mut().budget(depth, whole, scope)?;
        let (kind, outer, signature, actual) = {
            let s = host.borrow();
            let (outer, signature, actual) = match *s.store.term(family) {
                Term::Family {
                    environment,
                    signature,
                    ..
                } => (environment, signature, None),
                Term::FamilyVariable { signature, .. } => (key.environment, signature, None),
                Term::FamilyView {
                    family: actual,
                    environment,
                    signature,
                    ..
                } => (environment, signature, Some(actual)),
                _ => unreachable!(),
            };
            (s.core.symbol(symbol).kind(), outer, signature, actual)
        };
        let Some(actual) = actual else {
            break (kind, outer, signature);
        };
        let (actual, owner, supplied, environment) = {
            let s = host.borrow();
            let actual = s.store.unalias(actual);
            let (owner, supplied, environment) = match *s.store.term(actual) {
                Term::Family {
                    symbol,
                    signature,
                    environment,
                } => (symbol, signature, environment),
                Term::FamilyView {
                    formal,
                    signature,
                    environment,
                    ..
                } => (formal, signature, environment),
                Term::FamilyVariable { symbol, signature } => (symbol, signature, key.environment),
                _ => unreachable!("admitted supplied family"),
            };
            (actual, owner, supplied, environment)
        };
        let site = host.borrow_mut().source_site(whole, scope);
        arguments = super::source_registration::rebind(
            context,
            Key { environment, ..key },
            host,
            signature,
            supplied,
            arguments,
            site,
            depth + 1,
        )
        .await?;
        family = actual;
        symbol = owner;
        depth += 1;
    };
    let category = super::super::resolve::category(kind).unwrap_or(Category::Module);
    let template = host.borrow_mut().store.intern(Term::Application {
        family,
        arguments,
        category,
    });
    if !matches!(kind, Kind::NameAlias | Kind::Type)
        || host.borrow().core.symbol(symbol).origin.node().is_none()
    {
        return Ok(template);
    }
    let (target, local) = {
        let mut s = host.borrow_mut();
        let formals = s.store.signature_of(signature).formals.clone();
        let values = formals
            .iter()
            .zip(s.store.elements(arguments))
            .map(|(formal, value)| (formal.symbol, value))
            .collect();
        let env = s.store.owned_environment(outer, symbol, values);
        let (rhs, local) = s.alias_target(symbol, whole, scope)?;
        (rhs, (env, local))
    };
    let site = host.borrow_mut().source_site(target, local.1);
    let resolved = term(
        context,
        key,
        host,
        Source::Reference(site, true),
        local.0,
        depth + 1,
    )
    .await?;
    let mut s = host.borrow_mut();
    let resolved = s.store.unalias(resolved);
    if kind == Kind::Type {
        return Ok(s.declared_type(template, resolved, symbol));
    }
    if !s.store.requires_replay(resolved) {
        return Ok(resolved);
    }
    let syntax = s.source_site(whole, scope);
    Ok(s.store.intern(Term::PendingReference {
        syntax,
        steps: u32::try_from(steps).expect("bounded reference spine"),
        template,
    }))
}
