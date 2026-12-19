//! A union is a structural type constructor with one ordered pack.
//! A member must exist on every alternative, in the original order.
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Uses},
    projection::Children,
};
use garns_kernel::{Category, Facet, FaultKind, PackId, Term, TermId, dependence::Dep};

pub(super) fn formed(db: &Db<'_>, family: TermId, alternatives: Fact) -> Fact {
    let formal = db.symbol(db.core.type_union()).formals[0];
    let arguments = db.store().pack([alternatives.term]);
    let term = db.intern(Term::Application { family, arguments, category: Category::Type });
    let children = db.children_id(Children::Bindings(vec![(formal, alternatives)]));
    let mut deps = alternatives.deps;
    deps[Facet::Kind] = Dep::default();
    // Alternative lookup reads the children individually. The enclosing
    // member facet is reserved for choosing this union, e.g. by index.
    deps[Facet::Member] = Dep::default();
    Fact { term, children, deps, capture: 0 }
}

pub(super) async fn lookup(cx: &Cx<'_, '_>, key: q::Member, family: TermId, arguments: PackId) -> Eval<Fact> {
    let db = cx.db();
    let formal = db.symbol(db.core.type_union()).formals[0];
    let malformed = || db.fail(FaultKind::Internal, q::Site(0), Dep::default());
    let tail = db.store().element(arguments, 0).ok_or_else(malformed)?;
    let Term::Pack(alternatives) = db.node(tail) else { return Err(malformed()) };
    let root = Fact::new(tail, db.root(formal));
    let length = db.store().len(alternatives);
    let mut items = Vec::with_capacity(length);
    let mut deps = Uses::default();
    let mut failure = None;
    for index in 0..length {
        let term = db.store().element(alternatives, index).ok_or_else(malformed)?;
        let receiver = Fact::new(term, db.element(root, index));
        let child = q::Member { receiver: db.term(db.unalias(term)), ..key };
        // This shared query has no source site of its own. Only the
        // referring step may anchor a missing member diagnostic.
        let label = q::EdgeLabel {
            phase: q::Phase::Member { probe: key.probe, name: key.name },
            rank: q::SourceRank::Other,
            file: u32::MAX,
            line: 0,
            column: 0,
            call_index: index as u32,
            anchor: q::Site(0),
        };
        let result = db.decode(cx.get(child, label).await.as_ref());
        match db.access(receiver, db.through(receiver, result), q::Site(0)) {
            Ok(mut item) => {
                item.term = db.unalias(item.term);
                deps = db.join(deps, item.deps);
                items.push(item);
            }
            Err(error) => {
                failure = Some(match failure {
                    None => error,
                    Some(previous) => db.merge(previous, error),
                });
            }
        }
    }
    if let Some(error) = failure {
        return Err(error);
    }
    let elements = db.store().pack(items.iter().map(|item| item.term));
    let result = db.pack_fact(db.intern(Term::Pack(elements)), deps, items);
    Ok(formed(db, family, result))
}

pub(crate) fn is(db: &Db<'_>, term: TermId) -> bool {
    matches!(db.node(db.unalias(term)), Term::Application { family, .. }
        if matches!(db.node(family), Term::Family { symbol, .. } if symbol == db.core.type_union()))
}

// Each alternative has already projected its own receiver. Attach the
// authored site to unresolved diagnostics, preserving the whole conjunction.
pub(super) fn anchor(db: &Db<'_>, value: Eval<Fact>, at: q::Site, choice: Dep) -> Eval<Fact> {
    use crate::db::Stop;
    use garns_kernel::dependence::ConditionKind;
    let Err(Stop::Failed(mut report)) = value else { return value };
    if at.0 == 0 && choice == Dep::default() {
        return Err(Stop::Failed(report));
    }
    let anchor = |issue: &q::Issue| {
        let (kind, site, detail) = db.diagnostic(issue);
        if site.0 != 0 || at.0 == 0 {
            return issue.clone();
        }
        let f = db.failure((kind, at, detail), Dep::default());
        if db.is_sealed(issue) { db.seal(f.reported) } else { f.reported }
    };
    let mut parts = Vec::new();
    for condition in report.reasons.conditions() {
        let fault = anchor(&condition.fault);
        parts.push(match &condition.kind {
            ConditionKind::AnyOf(dep) if db.issue(&condition.fault).1.0 == 0 => {
                q::Failure::one(fault, db.union(*dep, choice))
            }
            ConditionKind::AnyOf(dep) => q::Failure::one(fault, *dep),
            ConditionKind::Zip(rows) => db.store().db.zip(fault, rows.iter().copied()),
        });
    }
    report.reported = anchor(&report.reported);
    report.reasons = db.store().db.and_all(&parts);
    Err(Stop::Failed(report))
}
