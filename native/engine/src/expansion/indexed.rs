//! Evaluate exactly the selected expansion element. A previous index consumes
//! its own prefix. The next zip begins after that index.
use super::{Plan, bind_element, child, decorate, participants, plan, position};
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact},
};
use garns_kernel::{
    Facet::Value,
    FaultKind, Term,
    declarations::references::{Spine, Step},
    dependence::Dep,
};

pub(crate) async fn indexed<'a>(
    cx: &Cx<'_, 'a>,
    key: q::Reference,
    path: &Spine<'a>,
) -> (usize, Option<Eval<Fact>>) {
    let Some((end, Step::PackIndex { at, index })) =
        path.steps.iter().enumerate().rev().find(|(_, part)| matches!(part, Step::PackIndex { .. }))
    else {
        return (0, None);
    };
    let db = cx.db();
    let scope = db.loc(key.site).scope;
    let suffix = db.site(at, scope);
    let operand = db.site(index, scope);
    let result = select(cx, key, path, end, suffix, operand).await;
    let pending = result.as_ref().is_ok_and(|f| matches!(db.node(f.term), Term::PendingPackIndex { .. }));
    (if pending { path.steps.len() } else { end + 1 }, Some(result))
}

async fn select<'a>(
    cx: &Cx<'_, 'a>,
    key: q::Reference,
    path: &Spine<'a>,
    end: usize,
    suffix: q::Site,
    operand: q::Site,
) -> Eval<Fact> {
    let db = cx.db();
    let env = db.eid(key.environment);
    let start =
        path.steps[..end].iter().rposition(|s| matches!(s, Step::PackIndex { .. })).map_or(0, |i| i + 1);
    let mut roots = Vec::new();
    if start == 0 {
        roots.push(path.root);
    } else if let Step::PackIndex { index, .. } = &path.steps[start - 1] {
        roots.push(*index);
    }
    for part in &path.steps[start..end] {
        if let Step::Bracket { arguments, .. } = part {
            roots.extend(arguments.iter().copied());
        }
    }
    let symbols = participants(db, db.loc(suffix).scope, roots);
    let layout = plan(db, suffix, env, symbols);
    let Choice { plan, selection, offset, .. } =
        choose(db, layout, super::arguments::written(cx, operand, env).await, operand)?;
    let Some(i) = offset else {
        let term = db.intern(Term::PendingPackIndex { syntax: key.site.0, environment: env });
        return Ok(decorate(db, Fact::closed(term), selection));
    };
    let element = if end == 0
        && path.name.is_some()
        && let [source] = plan.sources.as_slice()
    {
        let term = db.store().element(source.pack, i).expect("checked pack index");
        child(db, source.fact, i, term)
    } else {
        let (env, uses) = bind_element(db, env, &plan.sources, i);
        let prefix =
            q::Reference { mode: q::ReferenceMode::Prefix(end as u32), environment: db.env(env), ..key };
        db.substitute(cx.read(prefix, suffix).await, &uses)?
    };
    Ok(decorate(db, element, selection))
}

// Both spellings of a single indexed pattern check the same evidence.
pub(super) struct Choice {
    pub plan: Plan,
    pub index: Fact,
    pub offset: Option<usize>,
    pub selection: Dep,
}

pub(super) fn choose(db: &Db<'_>, layout: Eval<Plan>, index: Eval<Fact>, at: q::Site) -> Eval<Choice> {
    let index = index.and_then(|f| position(db, f, at, at, true).map(|i| (f, i)));
    let (plan, (index, offset)) = match (layout, index) {
        (Err(a), Err(b)) => return Err(db.merge(a, b)),
        (Err(e), _) | (_, Err(e)) => return Err(e),
        (Ok(layout), Ok(index)) => (layout, index),
    };
    let selection = db.union(plan.shape, index.deps[Value]);
    let offset = match (plan.length, offset) {
        (Some(length), Some(i)) if i >= length => return Err(db.fail(FaultKind::PackIndex, at, selection)),
        (Some(_), Some(i)) => Some(i),
        _ => None,
    };
    Ok(Choice { plan, index, offset, selection })
}
