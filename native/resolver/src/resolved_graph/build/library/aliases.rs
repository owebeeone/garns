//! Resolve transparent aliases in their own frame without selecting a specialization.
use super::*;
use crate::templates::Segment;

// Visit nested pending constructors in postorder. Preserve the alias reference
// for publication and use its substituted target for checking. An unresolved
// pack, growing cycle or depth overflow leaves the original obligation intact.
pub(in crate::resolved_graph::build) fn field_aliases(
    session: &mut Session<'_>,
    root: TermId,
) -> TermId {
    let limit = session.store.max_depth;
    if !session.store.contains_dependent(root) {
        return root;
    }
    let mut done = map();
    let mut work = vec![(root, 0, false)];
    while let Some((term, depth, visited)) = work.pop() {
        if done.contains_key(&term) {
            continue;
        }
        if depth >= limit {
            return root;
        }
        let store = &session.store;
        // A formed union is an application even when its arm pack is open.
        // Walk the pack as a node, preserving its boundary and source order.
        let pack = match store.term(term) {
            Term::Pack(pack) => *pack,
            Term::Application {
                family, arguments, ..
            } if matches!(store.term(*family), Term::Family { symbol, .. }
                    if *symbol == session.core.type_union()) =>
            {
                *arguments
            }
            Term::PendingApplication { segments, .. } => {
                let [Segment::Known(pack)] = segments.as_slice() else {
                    done.insert(term, term);
                    continue;
                };
                *pack
            }
            _ => {
                done.insert(term, term);
                continue;
            }
        };
        let args: Vec<_> = store.elements(pack).collect();
        if !visited {
            work.push((term, depth, true));
            work.extend(args.iter().map(|&arg| (arg, depth + 1, false)));
            continue;
        }
        // A nested actual uses its semantic identity. Keep the wrapper on
        // the outer occurrence only, including separately resolved union arms.
        let actuals: Vec<_> = args.iter().map(|a| store.unalias(done[a])).collect();
        let reference = if actuals != args {
            let pack = session.store.pack(actuals);
            let rebuilt = match *session.store.term(term) {
                Term::Pack(_) => Term::Pack(pack),
                Term::Application {
                    family, category, ..
                } => Term::Application {
                    family,
                    arguments: pack,
                    category,
                },
                Term::PendingApplication { family, .. } => Term::PendingApplication {
                    family,
                    segments: vec![Segment::Known(pack)],
                },
                _ => unreachable!(),
            };
            session.store.intern(rebuilt)
        } else {
            term
        };
        let target = open_alias_target(session, reference, true, limit);
        if target != reference {
            if let Some(&resolved) = done.get(&target) {
                let alias = session.store.intern(Term::Alias {
                    reference,
                    target: resolved,
                });
                done.insert(term, alias);
            } else {
                work.push((term, depth, true));
                work.push((target, depth + 1, false));
            }
        } else {
            done.insert(term, reference);
        }
    }
    done[&root]
}

// Pending applications have no published selection. A fixed transparent
// type alias can still expose its outer constructor. Bind only the
// already admitted fixed arguments and inspect its checked target.
pub(super) fn open_alias_target(
    session: &mut Session<'_>,
    mut term: TermId,
    field: bool,
    limit: usize,
) -> TermId {
    use crate::declarations::{kinds::ParameterKind, model::FormalRole};
    let mut seen = HashSet::new();
    while session.store.contains_dependent(term) {
        let store = &session.store;
        let t = store.unalias(term);
        if let Term::Declared {
            transparent: true,
            target,
            ..
        } = *store.term(t)
            && !field
        {
            term = target;
            continue;
        }
        let Term::PendingApplication { family, segments } = store.term(t) else {
            break;
        };
        let [crate::templates::Segment::Known(args)] = segments.as_slice() else {
            break;
        };
        let Term::Family {
            symbol,
            environment,
            ..
        } = *store.term(*family)
        else {
            break;
        };
        let core = &session.core;
        let owner = core.symbol(symbol);
        // I[I[T]] revisits the family, but not the application. Growing
        // cycles can keep producing new terms, so bound expansion too.
        if (field && owner.kind() != Kind::NameAlias)
                || !matches!(owner.kind(),Kind::Type|Kind::NameAlias)
                || seen.len() >= limit
                || !seen.insert(t)
                || owner.formals.len()!=store.len(*args)
                || owner.formals.iter().any(|&formal| {
                    !matches!(&core.symbol(formal).entity, Entity::Formal(f)
                        if f.role == FormalRole::Tagged(ParameterKind::Type) && f.constraint.is_none())
                })
                || core.symbols().any(|(_,s)| {
                    s.name==owner.name && s.origin.node().is_some_and(|n|core.grammar().is(n,"specialization_decl"))
                })
            {
                break;
            }
        let Some(site) = owner.origin.node() else {
            break;
        };
        if descendant_tokens(site).any(|token| token.text == "requires") {
            break;
        }
        let Some(body) = after_token(site, "=") else {
            break;
        };
        let scope = owner.members().unwrap_or(owner.scope);
        let bindings = owner
            .formals
            .iter()
            .copied()
            .zip(store.elements(*args))
            .collect();
        let bound = session
            .store
            .owned_environment(environment, symbol, bindings);
        let Ok(target) = session.resolve_scheduled(body, scope, bound) else {
            break;
        };
        term = target;
    }
    term
}

impl Library<'_> {
    // A pending outer application has not entered the scheduler's concrete
    // cycle check. Only an unchanged binding proves a direct self-cycle.
    pub(super) fn unchanged_self_application(
        &self,
        id: SymbolId,
        term: TermId,
        site: &Value,
        scope: ScopeId,
    ) -> bool {
        use crate::declarations::model::FormalRole;
        let store = &self.session.store;
        let Term::PendingApplication { family, segments } = store.term(term) else {
            return false;
        };
        if !matches!(store.term(*family), Term::Family { symbol, .. } if *symbol == id) {
            return false;
        }
        let core = &self.session.core;
        let mut formals = core.symbol(id).formals.iter().copied();
        for segment in segments {
            match *segment {
                Segment::Known(args) => {
                    for arg in store.elements(args) {
                        if !matches!(store.term(arg), Term::Variable { symbol, .. } if Some(*symbol) == formals.next())
                        {
                            return false;
                        }
                    }
                }
                Segment::Pending(expansion) => {
                    // A pending expansion stores its syntax, not its elements.
                    // Only a bare final spread forwards the original pack.
                    let Some(formal) = formals.next() else {
                        return false;
                    };
                    if !matches!(store.term(expansion), Term::PendingExpansion { .. })
                        || !matches!(&core.symbol(formal).entity, Entity::Formal(f) if f.role == FormalRole::Pack)
                        || self.forwarded_pack(site, scope, core.symbol(id).formals.len())
                            != Some(formal)
                    {
                        return false;
                    }
                }
            }
        }
        formals.next().is_none()
    }

    fn forwarded_pack(&self, site: &Value, scope: ScopeId, arity: usize) -> Option<SymbolId> {
        use crate::declarations::references::{Step, spine};
        let core = &self.session.core;
        let g = core.grammar();
        let path = spine(g, site).ok()??;
        let Step::Bracket { arguments, .. } = path.steps.last()? else {
            return None;
        };
        if arguments.len() != arity {
            return None;
        }
        let tail = *arguments.last()?;
        let tail = g.first(tail, "pack_expansion").unwrap_or(tail);
        if !g.is(tail, "pack_expansion") {
            return None;
        }
        let pattern = spine(g, nodes(tail).next()?).ok()??;
        if !pattern.steps.is_empty() {
            return None;
        }
        core.lookup(pattern.name?, scope)
    }
}
