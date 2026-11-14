//! Authored constraint constructor calls are source operations, not template
//! selections. Their arguments retain the same causal uses as other source forms.
use super::*;
use crate::cst::nodes;

pub(super) async fn apply<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    receiver: UseId,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseAnswer {
    let (symbol, name, environment, written) = {
        let s = host.borrow();
        let value = s.uses.get(receiver);
        let (symbol, environment) = match *s.store.term(s.store.unalias(value.term)) {
            Term::Nominal { symbol, .. } => (symbol, s.store.empty_environment()),
            Term::Bound {
                symbol,
                environment,
                ..
            } => (symbol, environment),
            _ => {
                return Err(failure(
                    &s,
                    site,
                    "E_CONSTRAINT_FORM",
                    "runtime calls are not constraint forms",
                ));
            }
        };
        if s.core.symbol(symbol).kind() != Kind::ConstraintConstructor {
            return Err(failure(
                &s,
                site,
                "E_CONSTRAINT_FORM",
                "runtime calls are not constraint forms",
            ));
        }
        let (at, _) = s.syntax_nodes[site as usize];
        let written: Vec<_> = nodes(at).collect();
        (
            symbol,
            s.core.symbol(symbol).name.clone(),
            environment,
            written,
        )
    };
    let mut arguments = Vec::with_capacity(written.len());
    for node in written {
        let child = {
            let mut s = host.borrow_mut();
            let (_, scope) = s.syntax_nodes[site as usize];
            if !s.core.grammar().is(node, "argument") || crate::cst::has_token(node, "=") {
                return Err(failure(
                    &s,
                    site,
                    "E_CONSTRAINT_FORM",
                    "constraint arguments must be positional",
                ));
            }
            let value = nodes(node).last().expect("argument expression");
            s.source_site(value, scope)
        };
        arguments.push(
            request(
                context,
                key,
                host,
                UseOp::TypeReference(child),
                key.environment,
                uc,
                depth + 1,
            )
            .await?,
        );
    }
    if name == "IdentityRoleTarget" {
        if arguments.len() != 1 {
            return Err(failure(
                &host.borrow(),
                site,
                "E_ARITY",
                "IdentityRoleTarget expects one role",
            ));
        }
        let argument = arguments[0];
        let dependent = {
            let s = host.borrow();
            s.store.contains_dependent(s.uses.get(argument).term)
        };
        if dependent {
            let mut s = host.borrow_mut();
            let value = s.uses.get(argument);
            let arguments = s.store.pack([value.term]);
            let family = s.uses.get(receiver).term;
            let term = s.store.intern(Term::PendingApplication {
                family,
                segments: vec![Segment::Known(arguments)],
            });
            let actuals = s.uses.pack([argument]);
            let family = s.uses.link(receiver);
            let result = s.uses.derived(ArgumentUse {
                term,
                pack: Some(actuals),
                family: Some(family),
                ..value
            });
            s.uses.record_base(result, argument);
            return Ok(result);
        }
        let ty = super::super::source_roles::field_type(
            context,
            key,
            host,
            argument,
            site,
            uc,
            depth + 1,
        )
        .await?;
        let target = super::super::source_roles::identity_target(
            context,
            key,
            host,
            ty,
            site,
            uc,
            depth + 1,
        )
        .await?;
        return target.ok_or_else(|| {
            failure(
                &host.borrow(),
                site,
                "E_ROLE_TARGET",
                "IdentityRoleTarget requires a typed identity role",
            )
        });
    }
    if !matches!(name.as_str(), "row" | "context") {
        return Err(failure(
            &host.borrow(),
            site,
            "E_UNSUPPORTED_CONSTRAINT",
            "unsupported constraint constructor",
        ));
    }
    let mut s = host.borrow_mut();
    let receiver_value = s.uses.get(receiver);
    let terms: Vec<_> = arguments.iter().map(|id| s.uses.get(*id).term).collect();
    let arguments_term = s.store.pack(terms);
    let actuals = s.uses.pack(arguments);
    let term = s.store.intern(Term::Application {
        family: receiver_value.term,
        arguments: arguments_term,
        category: Category::Policy,
    });
    s.constructed_constraints
        .insert(term, (symbol, environment));
    let family = s.uses.link(receiver);
    let result = s.uses.derived(ArgumentUse {
        term,
        pack: Some(actuals),
        family: Some(family),
        ..receiver_value
    });
    s.uses.record_base(result, receiver);
    Ok(result)
}
