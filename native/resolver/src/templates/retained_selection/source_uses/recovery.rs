//! Continue independent written checks after a substituted receiver fails.
use super::*;
use crate::templates::reference_uses::FailureCause;
use FailureCause;
use garns_values::Constant;

pub(super) async fn later<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    mut original: UseFailure,
    steps: &[Step<'a>],
    mut literal: Option<&'a Value>,
    site: u32,
    uc: UseContext,
    depth: usize,
) -> UseFailure {
    match super::scalar::soft(&mut host.borrow_mut(), &original, uc, site) {
        Ok(true) => {}
        Ok(false) => return original,
        Err(error) => return error,
    }
    let (_, scope) = host.borrow().syntax_nodes[site as usize];
    for step in steps {
        let Step::Bracket { at, arguments } = step else {
            literal = None;
            continue;
        };
        let list = literal.and_then(|node| host.borrow().literal_list(node));
        let at_site = host.borrow_mut().source_site(at, scope);
        if list.is_some() && arguments.len() != 1 {
            return if arguments.is_empty() {
                failure(
                    &host.borrow(),
                    at_site,
                    "E_INDEX_EMPTY",
                    "indexing requires an index",
                )
            } else {
                failure(
                    &host.borrow(),
                    at_site,
                    "E_ARITY",
                    "indexing expects exactly one index",
                )
            };
        }
        let mut index = None;
        for &argument in arguments {
            let child = host.borrow_mut().source_site(argument, scope);
            let formed = if host.borrow().core.grammar().is(argument, "pack_expansion") {
                super::application::expand(
                    context,
                    key,
                    host,
                    crate::cst::nodes(argument).next().unwrap(),
                    argument,
                    scope,
                    uc,
                    depth + 1,
                )
                .await
                .map(|_| None)
            } else {
                request(
                    context,
                    key,
                    host,
                    UseOp::Form(child, None),
                    key.environment,
                    uc,
                    depth + 1,
                )
                .await
                .map(Some)
            };
            match formed {
                Ok(value) => index = value,
                Err(error) => {
                    let empty = super::super::super::rules::untyped_empty_list(
                        error.diagnostic.code,
                        &error.diagnostic.message,
                    );
                    let soft = match super::scalar::soft(&mut host.borrow_mut(), &error, uc, child)
                    {
                        Ok(value) => value,
                        Err(error) => return error,
                    };
                    if list.is_some()
                        && host.borrow().literal_list(argument).is_some()
                        && (empty || soft)
                    {
                        return failure(
                            &host.borrow(),
                            child,
                            "E_INDEX_TYPE",
                            "index must be an Integer",
                        );
                    }
                    if list.is_none() && empty {
                        continue;
                    }
                    if !soft {
                        return error;
                    }
                    host.borrow_mut()
                        .retain_required_failure(&mut original, &error);
                }
            }
        }
        literal = None;
        if let (Some(children), Some(index)) = (list, index) {
            let mut s = host.borrow_mut();
            let index = s.uses.get(index);
            if let Some(value) = s.constant_value(index.term) {
                let (position, code, message, evidence) = if let Constant::Integer(value) = value {
                    (
                        usize::try_from(value).ok().filter(|&p| p < children.len()),
                        "E_CONSTANT_INVALID_VALUE",
                        "constant list index out of range",
                        index.evidence,
                    )
                } else {
                    (
                        None,
                        "E_INDEX_TYPE",
                        "index must be an Integer",
                        index.type_evidence,
                    )
                };
                if let Some(position) = position {
                    literal = Some(children[position]);
                } else {
                    let mut error = failure(&s, at_site, code, message);
                    error.cause = FailureCause::Ordinary(evidence);
                    match super::scalar::soft(&mut s, &error, uc, at_site) {
                        Ok(true) => {}
                        Ok(false) => return error,
                        Err(error) => return error,
                    }
                }
            }
        }
    }
    original
}
