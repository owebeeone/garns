//! R8–9. A written item contributes one fixed slot. A captured segment is
//! a pack view. Unknown segments retain their syntax for a later binding.
use super::{
    bare, child, decorate, element, expand, expansion,
    indexed::{Choice, choose},
    layout, pending, position,
};
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Scalar, Uses},
};
use garns_decl::cst::nodes;
use garns_kernel::{
    BindInput, EnvironmentId,
    Facet::{Shape, Value},
    FaultKind, PackBuiltin, Segment, Term,
    declarations::{
        kinds::Kind,
        model::{Entity, SymbolId},
    },
    dependence::Dep,
};

pub(crate) fn builtin_symbol(db: &Db<'_>, id: SymbolId) -> Option<Fact> {
    let symbol = db.symbol(id);
    if !matches!(symbol.entity, Entity::Builtin(Kind::BuiltinFunction)) {
        return None;
    }
    let builtin = match symbol.name.as_str() {
        "pack_length" => PackBuiltin::Length,
        "pack_element" => PackBuiltin::Element,
        _ => return None,
    };
    Some(Fact::closed(db.intern(Term::PackBuiltin(builtin))))
}

struct Part {
    input: BindInput,
    fact: Fact,
}

impl Part {
    fn width(&self, db: &Db<'_>) -> Option<usize> {
        match self.input {
            BindInput::Written => Some(1),
            BindInput::Captured(id) => Some(db.store().len(id)),
            BindInput::Pending(_) => None,
        }
    }

    fn shape(&self) -> Dep {
        if self.input == BindInput::Written { Dep::default() } else { self.fact.deps[Shape] }
    }

    fn get(&self, db: &Db<'_>, i: usize) -> Fact {
        if let BindInput::Captured(pack) = self.input {
            let term = db.store().element(pack, i).expect("checked segment offset");
            child(db, self.fact, i, term)
        } else {
            self.fact
        }
    }

    fn segment(&self, db: &Db<'_>) -> Segment {
        match self.input {
            BindInput::Written => Segment::Known(db.store().pack([self.fact.term])),
            BindInput::Captured(pack) => Segment::Known(pack),
            BindInput::Pending(term) => Segment::Pending(term),
        }
    }
}

fn deferred(db: &Db<'_>, receiver: Fact, parts: &[Part], selection: Dep) -> Fact {
    let segments = parts.iter().map(|part| part.segment(db)).collect();
    let term = db.intern(Term::PendingApplication { family: receiver.term, segments });
    let mut deps = Uses::default();
    deps[Shape] = selection;
    deps[Value] = selection;
    Fact::new(term, deps)
}

fn select(db: &Db<'_>, receiver: Fact, parts: &[Part], site: q::Site) -> Eval<Fact> {
    let mut requested = None;
    let mut selection = Dep::default();
    for part in parts {
        selection = db.union(selection, part.shape());
        let Some(width) = part.width(db) else {
            return Ok(deferred(db, receiver, parts, selection));
        };
        if width == 0 {
            continue;
        }
        // The first actual supplies the index, even when it comes from an
        // expansion or several empty packs precede it.
        let (offset, skip) = match requested {
            None => {
                let index = decorate(db, part.get(db, 0), selection);
                selection = db.union(selection, index.deps[Value]);
                let Some(offset) = position(db, index, site, site, true)? else {
                    return Ok(deferred(db, receiver, parts, selection));
                };
                (offset, 1)
            }
            Some(offset) => (offset, 0),
        };
        if offset < width - skip {
            return Ok(decorate(db, part.get(db, offset + skip), selection));
        }
        requested = Some(offset - (width - skip));
    }
    let kind = if requested.is_none() { FaultKind::Arity } else { FaultKind::PackIndex };
    Err(db.fail(kind, site, selection))
}

// D5. For one expansion, form only the selected pattern and preserve the
// written expansion if either the index or required length is unresolved.
async fn single(
    cx: &Cx<'_, '_>,
    receiver: Fact,
    site: q::Site,
    env: EnvironmentId,
    index: q::Site,
    (at, pattern): (q::Site, q::Site),
) -> Eval<Fact> {
    let db = cx.db();
    let Choice { plan, index, offset, selection } =
        choose(db, layout(db, at, pattern, env), super::arguments::written(cx, index, env).await, site)?;
    let captured = bare(db, pattern, &plan).filter(|_| plan.length.is_some());
    if let Some(i) = offset {
        let value = if let Some(source) = captured {
            Part { input: BindInput::Captured(source.pack), fact: source.fact }.get(db, i)
        } else {
            element(cx, pattern, env, &plan, i).await?
        };
        return Ok(decorate(db, value, selection));
    }
    let (input, fact) = match captured {
        Some(source) => (BindInput::Captured(source.pack), source.fact),
        None => pending(db, at, env, plan.shape),
    };
    let parts = [Part { input: BindInput::Written, fact: index }, Part { input, fact }];
    Ok(deferred(db, receiver, &parts, selection))
}

pub(crate) async fn builtin(
    cx: &Cx<'_, '_>,
    receiver: Fact,
    site: q::Site,
    env: EnvironmentId,
) -> Eval<Fact> {
    let db = cx.db();
    let loc = db.loc(site);
    let mut parts = Vec::new();
    let mut error = None;
    let element = matches!(db.node(db.unalias(receiver.term)), Term::PackBuiltin(PackBuiltin::Element));
    let args: Vec<_> = db
        .g()
        .first(loc.at, "bracket_arguments")
        .into_iter()
        .flat_map(nodes)
        .map(|node| db.site(node, loc.scope))
        .collect();
    if element
        && let [first, second] = args.as_slice()
        && expansion(db, *first)?.is_none()
        && let Some(pattern) = expansion(db, *second)?
    {
        return single(cx, receiver, site, env, *first, pattern).await;
    }
    for at in args {
        let formed = match expand(cx, at, env).await {
            Ok(Some((input, fact))) => Ok(Part { input, fact }),
            Ok(None) => super::arguments::written(cx, at, env)
                .await
                .map(|fact| Part { input: BindInput::Written, fact }),
            Err(e) => Err(e),
        };
        match formed {
            Ok(part) if error.is_none() => parts.push(part),
            Ok(_) => {}
            Err(e) => {
                error = Some(match error {
                    Some(prior) => db.merge(prior, e),
                    None => e,
                });
            }
        }
    }
    if let Some(error) = error {
        // A later failure cannot change an already known first actual.
        if element {
            let mut shape = Dep::default();
            for part in &parts {
                shape = db.union(shape, part.shape());
                let Some(width) = part.width(db) else { break };
                if width != 0 {
                    let index = decorate(db, part.get(db, 0), shape);
                    if let Err(failure) = position(db, index, site, site, true) {
                        return Err(db.merge(failure, error));
                    }
                    break;
                }
            }
        }
        return Err(error);
    }
    if element {
        return select(db, receiver, &parts, site);
    }
    let mut deps = Uses::default();
    deps[Shape] = parts.iter().fold(Dep::default(), |s, part| db.union(s, part.shape()));
    deps[Value] = deps[Shape];
    let mut count = 0i64;
    for part in &parts {
        let Some(width) = part.width(db) else {
            return Ok(deferred(db, receiver, &parts, deps[Shape]));
        };
        count = i64::try_from(width)
            .ok()
            .and_then(|n| count.checked_add(n))
            .ok_or_else(|| db.fail(FaultKind::Limit, site, Dep::default()))?;
    }
    Ok(Fact::new(db.constant(Scalar::Int(count))?, deps))
}
