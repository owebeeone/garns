//! The only type-erasure boundary. Every producer and reader carries its key type.
mod cycles;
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
impl Policy<Key, Answer, q::EdgeLabel> for Db<'_> {
    fn cost(&self, a: &Key, b: &Key) -> u32 {
        q::cost(a, b)
    }
    fn limit(&self, key: &Key, edge: Option<&q::EdgeLabel>) -> Answer {
        let at = match key {
            Key::AliasBody(k) => k.instance.body,
            Key::Creation(k) => k.site,
            _ => edge.map_or(q::Site(0), |e| e.anchor),
        };
        let detail = if matches!(key, Key::Concept(_)) {
            crate::db::Detail::ConceptLimit
        } else {
            crate::db::Detail::Plain
        };
        let report = self.failure((FaultKind::Limit, at, detail), Default::default());
        Answer::fail(*key, report)
    }
    fn has_limit(&self, value: &Answer) -> bool {
        value.1
    }
    fn cycle(&self, c: &Component<Key, q::EdgeLabel>) -> Result<Cut<Answer>, Abort> {
        cycles::cut(self, c)
    }
}
pub(crate) async fn run(cx: Cx<'_, '_>, key: Key) -> Result<Answer, Abort> {
    let db = cx.db();
    let mut answer = match key {
        Key::Reference(k @ q::Reference { mode: q::ReferenceMode::DefaultArgument(formal), .. }) => {
            let env = db.eid(k.environment);
            let answer = async {
                crate::selection::register(&cx, k.site).await?;
                let slot = crate::binding::slot_for(&cx, db.sid(formal), env, k.site).await?.0;
                let value = crate::binding::form(&cx, k.site, env, Some(&slot), env).await?;
                crate::binding::admit(&cx, &slot, value, env, k.site).await?;
                Ok(value)
            }.await;
            Answer::new(k, db.encode(answer), false)
        }
        Key::Reference(k @ q::Reference { mode: q::ReferenceMode::FieldDefault(ty), .. }) => {
            let env = db.eid(k.environment);
            let answer = async {
                crate::selection::register(&cx, k.site).await?;
                let slot = garns_kernel::Slot::Fixed {
                    domain: garns_kernel::Domain::only(garns_kernel::Category::Value),
                    constraint: Some(db.tid(ty)),
                    default: None,
                    family: None,
                };
                let value = crate::binding::form(&cx, k.site, env, Some(&slot), env).await?;
                crate::binding::check_slot(&cx, &slot, value, env, k.site).await?;
                Ok(value)
            }.await;
            Answer::new(k, db.encode(answer), false)
        }
        Key::Reference(k) if k.mode == q::ReferenceMode::Condition => {
            let env = db.eid(k.environment);
            let answer = match crate::selection::register(&cx, k.site).await {
                Ok(()) => crate::requirements::requirement(&cx, k.site, env, &db.owner(env)).await,
                Err(error) => Err(error),
            };
            let answer = match answer {
                Err(crate::db::Stop::Pending(_)) => Ok(crate::db::Fact::closed(db.intern(
                    garns_kernel::Term::PendingValue {
                        syntax: k.site.0,
                        environment: env,
                    },
                ))),
                result => result,
            };
            Answer::new(k, db.encode(answer), false)
        }
        Key::Reference(k) if k.mode == q::ReferenceMode::Entry => {
            let answer = match crate::selection::register(&cx, k.site).await {
                Ok(()) => cx.read(q::Reference { mode: q::ReferenceMode::Ordinary, ..k }, k.site).await,
                Err(error) => Err(error),
            };
            Answer::new(k, db.encode(answer), false)
        }
        Key::Reference(k) => Answer::new(k, db.encode(crate::reference::reference(&cx, k).await), false),
        Key::Member(k) => Answer::new(k, db.encode(crate::reference::member(&cx, k).await), false),
        Key::AliasBody(k) => Answer::new(
            k,
            db.encode(cx.expr(k.instance.body, db.eid(k.instance.declaration.environment)).await),
            false,
        ),
        Key::Signature(k) => Answer::new(k, crate::binding::signature(&cx, k).await, false),
        Key::Slot(k) => Answer::new(k, crate::binding::slot(&cx, k).await, false),
        Key::Value(k) => Answer::new(k, db.encode_value(crate::scalar::value(&cx, k).await), false),
        Key::Description(k) => Answer::new(k, crate::scalar::description(&cx, k).await, false),
        Key::Apply(k) => Answer::new(k, db.encode(crate::binding::apply(&cx, k).await), false),
        Key::Compatible(k) => {
            let value = match crate::compatible::compatible(&cx, k).await {
                Ok(()) => q::Outcome::Known { value: (), deps: Default::default() },
                Err(Stop::Failed(f)) => q::Outcome::Failed(f),
                Err(Stop::Pending(p)) => q::Outcome::Pending(p),
            };
            Answer::new(k, value, false)
        }
        Key::Registration(k) => Answer::new(k, crate::selection::registration(&cx, k).await, false),
        Key::Patterns(k) => Answer::new(k, crate::selection::patterns(&cx, k).await, false),
        Key::Selection(k) => Answer::new(k, crate::selection::selection(&cx, k).await, false),
        Key::Candidate(k) => Answer::new(k, crate::selection::candidate(&cx, k).await, false),
        Key::Check(k) => Answer::new(k, crate::selection::check(&cx, k).await, false),
        Key::Bound(k) => Answer::new(k, crate::selection::bound(&cx, k).await, false),
        Key::Creation(k) => Answer::new(k, db.encode(crate::creation::produce(&cx, k).await), false),
        Key::Concept(k) => Answer::new(k, db.concept_result(crate::concepts::concept(&cx, k).await), false),
    };
    if inspect(db, &mut answer) { Err(Abort::Task) } else { Ok(answer) }
}

// A local kernel operation can hit a limit without any over-budget edge.
// Evict those answers too. Invariant failures abort before publication.
fn inspect(db: &Db<'_>, answer: &mut Answer) -> bool {
    let inner = answer.0.as_ref();
    let report = if let Some(q::Outcome::Failed(f)) = inner.downcast_ref::<q::Outcome<q::Term>>() {
        Some(f)
    } else if let Some(value) = inner.downcast_ref::<q::RegistrationRecord>() {
        answer.1 |= value.diagnostics.iter().any(q::Failure::has_limit);
        return value
            .diagnostics
            .iter()
            .any(|v| v.conditions().iter().any(|c| db.fault(&c.fault) == FaultKind::Internal));
    } else if let Some(q::Outcome::Failed(f)) = inner.downcast_ref::<q::Outcome<q::Pack>>() {
        Some(f)
    } else if let Some(q::Outcome::Failed(f)) = inner.downcast_ref::<q::Outcome<q::BoundFrame>>() {
        Some(f)
    } else if let Some(q::Outcome::Failed(f)) = inner.downcast_ref::<q::Outcome<q::SlotId>>() {
        Some(f)
    } else if let Some(q::Outcome::Failed(f)) = inner.downcast_ref::<q::Outcome<q::SignatureId>>() {
        Some(f)
    } else if let Some(q::Outcome::Failed(f)) = inner.downcast_ref::<q::Outcome<q::ValueId>>() {
        Some(f)
    } else if let Some(q::Outcome::Failed(f)) = inner.downcast_ref::<q::Outcome<q::DescriptionId>>() {
        Some(f)
    } else if let Some(q::Outcome::Failed(f)) = inner.downcast_ref::<q::Outcome<()>>() {
        Some(f)
    } else if let Some(q::SelectionRecord { choice: q::Outcome::Failed(f), .. }) =
        inner.downcast_ref::<q::SelectionRecord>()
    {
        Some(f)
    } else if let Some(q::CandidateOutcome::Hard(f)) = inner.downcast_ref::<q::CandidateOutcome>() {
        Some(f)
    } else if let Some(q::CheckStage::Failed(f)) = inner.downcast_ref::<q::CheckStage>() {
        Some(f)
    } else {
        None
    };
    report.is_some_and(|f| {
        answer.1 |= f.reasons.has_limit();
        db.fault(&f.reported) == FaultKind::Internal
            || f.reasons.conditions().iter().any(|c| db.fault(&c.fault) == FaultKind::Internal)
    })
}

#[cfg(test)]
mod tests {
    use super::{Answer, Db, FaultKind, Rc, Stop, inspect, q};
    use garns_decl::declarations::Core;
    use garns_syntax::Parser;

    #[test]
    fn a_secondary_internal_failure_also_prevents_publication() {
        let parser = Parser::embedded().unwrap();
        let docs = vec![("/p/example.garns".into(), parser.parse("module M {}").ok().unwrap().0)];
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        let db = Db::new(core, 64).unwrap();
        let first = db.fail(FaultKind::Name, q::Site(0), Default::default());
        let second = db.fail(FaultKind::Internal, q::Site(0), Default::default());
        let Stop::Failed(report) = db.merge(first, second) else { panic!("expected failure") };
        assert_eq!(db.fault(&report.reported), FaultKind::Name);
        assert!(inspect(&db, &mut Answer(Rc::new(q::Outcome::<()>::Failed(report)), false)));
    }
}
