//! Schema type purpose admits the language's null type and optional alternative;
//! ordinary value formation and arbitrary template type formals remain distinct.
use super::*;
use crate::cst::nodes;

pub(super) async fn resolve<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (at, scope, rule, child) = {
        let s = host.borrow();
        let (at, scope) = s.syntax_nodes[site as usize];
        (
            at,
            scope,
            s.core.grammar().rule(at),
            s.retained_scalar_child(at),
        )
    };
    if let Some(child) = child {
        let child = host.borrow_mut().source_site(child, scope);
        return request(
            context,
            key,
            host,
            UseOp::TypeReference(child),
            key.environment,
            uc,
            depth + 1,
        )
        .await;
    }
    if rule == "structural_type" || (rule == "object_literal" && nodes(at).next().is_none()) {
        return super::structural::resolve(context, key, host, site, uc, depth).await;
    }
    if rule == "null" {
        let mut s = host.borrow_mut();
        let symbol = s.core.intrinsic("null").expect("null intrinsic");
        let term = s.store.intern(Term::Nominal {
            symbol,
            category: Category::Value,
        });
        let origin = s.use_site(at, scope);
        let closed = s.uses.closed();
        return Ok(s.uses.argument(term, origin, closed));
    }
    if matches!(rule, "prefix_optional" | "optional_generic") {
        let operands: Vec<_> = if rule == "optional_generic" {
            host.borrow()
                .core
                .grammar()
                .first(at, "bracket_arguments")
                .map(|node| nodes(node).collect())
                .unwrap_or_default()
        } else {
            nodes(at).collect()
        };
        if operands.len() != 1 {
            return Err(failure(
                &host.borrow(),
                site,
                "E_ARITY",
                "optional expects exactly one type argument",
            ));
        }
        let child = host.borrow_mut().source_site(operands[0], scope);
        let argument = request(
            context,
            key,
            host,
            UseOp::TypeReference(child),
            key.environment,
            uc,
            depth + 1,
        )
        .await?;
        let (receiver, null) = {
            let mut s = host.borrow_mut();
            let value = s.uses.get(argument);
            let null = matches!(s.store.term(s.store.unalias(value.term)), Term::Nominal {symbol, ..} if s.core.symbol(*symbol).kind() == Kind::Null);
            (
                s.core.intrinsic("optional").expect("optional intrinsic"),
                null,
            )
        };
        let receiver = request(
            context,
            key,
            host,
            UseOp::Symbol(receiver, site),
            key.environment,
            uc,
            depth + 1,
        )
        .await?;
        let mut s = host.borrow_mut();
        let value = s.uses.get(argument);
        let family = s.uses.get(receiver);
        let arguments = s.store.pack([value.term]);
        let actuals = s.uses.pack([argument]);
        if null {
            // This grammar form is an optional type expression, whose null
            // alternative does not widen the builtin's ordinary Type formal.
            let term = s.store.intern(Term::Application {
                family: family.term,
                arguments,
                category: Category::Type,
            });
            let link = s.uses.link(receiver);
            return Ok(s.uses.derived(ArgumentUse {
                term,
                pack: Some(actuals),
                family: Some(link),
                ..value
            }));
        }
        drop(s);
        return request(
            context,
            key,
            host,
            UseOp::ApplyFormed(receiver, arguments, actuals, site),
            key.environment,
            uc,
            depth + 1,
        )
        .await;
    }
    request(
        context,
        key,
        host,
        UseOp::Reference(site),
        key.environment,
        uc,
        depth + 1,
    )
    .await
}
