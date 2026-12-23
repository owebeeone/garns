//! Compare non-deduced values using proofs from the successful replay.
//! Never use one call's value to prove inclusion between two open patterns.
use super::{Db, Verdict};
use garns_kernel::{self as k, Candidate, Selection, Term, TermId};

/// CheckIndex::Replay proved equality with these typed arguments. Preserve
/// every deducible position, repeated capture and member projection.
fn replayed(db: &Db<'_>, pattern: TermId, args: k::PackId) -> TermId {
    let Term::Pack(slots) = db.node(pattern) else { return pattern };
    let mut store = db.store();
    let mut values = None;
    for (index, term) in store.elements(slots).enumerate() {
        if matches!(store.term(term), Term::PendingValue { .. })
            && let Some(actual) = store.element(args, index)
            && matches!(store.term(store.unalias(actual)), Term::Constant { .. })
        {
            let slots = values.get_or_insert_with(|| store.elements(slots).collect::<Vec<_>>());
            slots[index] = actual;
        }
    }
    let Some(values) = values else { return pattern };
    let pack = store.pack(values);
    store.intern(Term::Pack(pack))
}

pub(super) fn rank(
    db: &Db<'_>,
    args: k::PackId,
    votes: &[Verdict],
    mut matched: Vec<(Candidate, k::Captures)>,
) -> k::Result<Selection> {
    let closed = |c: Candidate| !db.store().contains_dependent(c.pattern);
    if matched.len() < 2 || !matched.iter().any(|&(c, _)| closed(c)) {
        return db.store().rank(matched);
    }
    let mut views = None;
    for (i, &(c, _)) in matched.iter().enumerate() {
        if matches!(votes[c.id as usize], Verdict::Selected { .. }) && db.store().requires_replay(c.pattern) {
            let pattern = replayed(db, c.pattern, args);
            if pattern != c.pattern {
                let patterns = views.get_or_insert_with(|| matched.iter().map(|p| p.0).collect::<Vec<_>>());
                patterns[i].pattern = pattern;
            }
        }
    }
    let Some(views) = views else { return db.store().rank(matched) };
    // A closed peer fixes every capture to precisely the substitution proved
    // by replay. Between two open patterns retain ordinary symbolic ordering.
    if matched.len() == 2 {
        matched[0].0 = views[0];
        matched[1].0 = views[1];
        return db.store().rank(matched);
    }
    let against = |i: usize, peer: usize| {
        let c = if closed(matched[peer].0) { views[i] } else { matched[i].0 };
        (c, k::intern::map())
    };
    let mut dominated = vec![false; matched.len()];
    for i in 0..matched.len() {
        for j in i + 1..matched.len() {
            let pair = vec![against(i, j), against(j, i)];
            if let Selection::Unique { candidate, .. } = db.store().rank(pair)? {
                let loser = if candidate == matched[i].0.id { j } else { i };
                dominated[loser] = true;
            }
        }
    }
    let winners: Vec<_> =
        matched.into_iter().zip(dominated).filter_map(|((c, _), lost)| (!lost).then_some(c.id)).collect();
    Ok(match winners.as_slice() {
        [] => Selection::None,
        &[candidate] => Selection::Unique { candidate, captures: k::intern::map() },
        _ => Selection::Ambiguous(winners),
    })
}
