//! The only type-erasure boundary. Every producer and reader carries its key type.
use crate::{
    catalogue as q,
    db::{Cx, Db, Stop},
};
use garns_kernel::{
    FaultKind,
    execution::{Abort, Component, Cut, Policy},
};
use q::AnyKey as Key;
use std::{any::Any, rc::Rc};
pub(crate) struct Answer(Rc<dyn Any>, bool);
impl Answer {
    fn new<Q: q::Query>(_: Q, v: Q::Outcome, limited: bool) -> Self {
        Self(Rc::new(v), limited)
    }
    pub fn read<Q: q::Query>(&self, _: Q) -> Option<Rc<Q::Outcome>> {
        self.0.clone().downcast().ok()
    }
    fn fail(key: Key, f: q::FailureReport) -> Self {
        let limit = f.reasons.has_limit();
        macro_rules! failed {
            ($k:expr) => {
                Self::new($k, q::Outcome::Failed(f), limit)
            };
        }
        match key {
            Key::Reference(k) => failed!(k),
            Key::Member(k) => failed!(k),
            Key::Apply(k) => failed!(k),
            Key::AliasBody(k) => failed!(k),
            Key::Compatible(k) => failed!(k),
            Key::Bound(k) => failed!(k),
            Key::Slot(k) => failed!(k),
            Key::Signature(k) => failed!(k),
            Key::Description(k) => failed!(k),
            Key::Concept(k) => failed!(k),
            Key::Value(k) => failed!(k),
            Key::Creation(k) => failed!(k),
            Key::Patterns(k) => failed!(k),
            Key::Candidate(k) => Self::new(k, q::CandidateOutcome::Hard(f), limit),
            Key::Check(k) => Self::new(k, q::CheckStage::Failed(f), limit),
            Key::Selection(k) => Self::new(
                k,
                q::SelectionRecord {
                    entry: None,
                    fallback: None,
                    candidates: Rc::from([]),
                    choice: q::Outcome::Failed(f),
                },
                limit,
            ),
            Key::Registration(k) => Self::new(
                k,
                q::RegistrationRecord { families: Rc::from([]), diagnostics: Rc::from([f.reasons]) },
                limit,
            ),
        }
    }
}
impl Db<'_> {
    fn error(&self, key: Key, kind: FaultKind, site: q::Site) -> Answer {
        let Stop::Failed(f) = self.fail(kind, site, Default::default()) else { panic!("fault construction") };
        Answer::fail(key, f)
    }
}
impl Policy<Key, Answer, q::EdgeLabel> for Db<'_> {
    fn cost(&self, a: &Key, b: &Key) -> u32 {
        q::cost(a, b)
    }
    fn limit(&self, key: &Key, edge: Option<&q::EdgeLabel>) -> Answer {
        self.error(*key, FaultKind::Limit, edge.map_or(q::Site(0), |e| e.anchor))
    }
    fn has_limit(&self, value: &Answer) -> bool {
        value.1
    }
    fn cycle(&self, c: &Component<Key, q::EdgeLabel>) -> Result<Cut<Answer>, Abort> {
        let labels: Vec<_> = c.edges.iter().map(|e| e.label).collect();
        let concepts = c.members.iter().any(|k| matches!(k, Key::Concept(_)));
        let cycle = q::Cycle::from_edges(&labels, concepts);
        let anchor = labels.iter().min_by_key(|l| l.source_order()).ok_or(Abort::InvalidCut)?.anchor;
        let make = |key: &Key| {
            self.error(
                *key,
                if matches!(key, Key::Concept(_)) { FaultKind::ConceptCycle } else { FaultKind::AliasCycle },
                anchor,
            )
        };
        if cycle == q::Cycle::Shared {
            return Ok(Cut::Shared(c.members.iter().map(make).collect()));
        }
        Ok(Cut::Projected {
            contains_concept: concepts,
            outcomes: c.members.iter().map(|k| cycle.retires(*k).then(|| make(k))).collect(),
        })
    }
}
pub(crate) async fn run(cx: Cx<'_, '_>, key: Key) -> Result<Answer, Abort> {
    let db = cx.db();
    Ok(match key {
        Key::Reference(k) if k.mode == q::ReferenceMode::Entry => {
            let answer = cx.read(q::Reference { mode: q::ReferenceMode::Ordinary, ..k }, k.site).await;
            Answer::new(k, db.encode(answer), false)
        }
        Key::Reference(k) => Answer::new(k, db.encode(crate::reference::reference(&cx, k).await), false),
        Key::Member(k) => Answer::new(k, db.encode(crate::reference::member(&cx, k).await), false),
        Key::AliasBody(k) => Answer::new(
            k,
            db.encode(cx.expr(k.instance.body, db.eid(k.instance.declaration.environment)).await),
            false,
        ),
        Key::Apply(k) => Answer::new(k, db.encode(crate::binding::apply(&cx, k).await), false),
        Key::Compatible(k) => {
            let value = match crate::compatible::compatible(&cx, k).await {
                Ok(()) => q::Outcome::Known { value: (), deps: Default::default() },
                Err(Stop::Failed(f)) => q::Outcome::Failed(f),
                Err(Stop::Pending(p)) => q::Outcome::Pending(p),
            };
            Answer::new(k, value, false)
        }
        Key::Selection(k) => Answer::new(k, crate::selection::selection(&cx, k).await, false),
        Key::Candidate(k) => Answer::new(k, crate::selection::candidate(&cx, k).await, false),
        Key::Check(k) => Answer::new(k, crate::selection::check(&cx, k).await, false),
        Key::Bound(k) => Answer::new(k, crate::selection::bound(&cx, k).await, false),
        _ => db.error(key, FaultKind::SchedulerUnsupported, q::Site(0)),
    })
}
