//! Synthetic checks of the Phase 1 contract. No resolver entry is run here.

use garns_engine::catalogue::{
    AliasBody, AliasInstance, AnyKey, Apply, BoundFrame, CandidateOutcome, Check, CheckIndex,
    Compatible, Concept, Creation, Cycle, Description, EdgeLabel, Environment, Failure,
    FailureReport, Family, FaultId, Issue, Lifetime, Member, Name, Obligations, Outcome, Pack,
    Patterns, Phase, Query, Reference, ReferenceMode, Registration, Request, Scope, Selection,
    Signature, SignatureId, Site, SourceRank, Symbol, Term, Value, ValueMode, cost, lifetime,
};
use garns_kernel::dependence::{Db, Dep, Facet, Fault, InputPath};
use std::rc::Rc;

const SITE: Site = Site(4);
const ENV: Environment = Environment::Linked(1);
const FAMILY: Family = Family {
    symbol: Symbol(2),
    environment: ENV,
};
const APP: Term = Term(8);

fn reference(mode: ReferenceMode) -> Reference {
    Reference {
        site: SITE,
        environment: ENV,
        mode,
        effects: true,
    }
}

fn value(mode: ValueMode) -> Value {
    Value {
        site: SITE,
        environment: ENV,
        mode,
        effects: true,
    }
}

fn member(probe: bool) -> Member {
    Member {
        receiver: APP,
        name: Name(3),
        scope: Scope(2),
        requester: ENV,
        inherited_from: None,
        probe,
        effects: true,
    }
}

fn check(index: CheckIndex) -> Check {
    Check {
        application: APP,
        candidate: Symbol(3),
        index,
    }
}

const APPLY: Apply = Apply {
    receiver: APP,
    site: SITE,
    environment: ENV,
    formed: None,
    effects: true,
};
const CREATE: Creation = Creation {
    site: SITE,
    environment: ENV,
    effects: true,
};
const BODY: AliasBody = AliasBody {
    instance: AliasInstance {
        declaration: FAMILY,
        body: SITE,
    },
    effects: false,
};

#[test]
fn semantic_inputs_separate_keys_and_compatibility_uses_one_pair() {
    fn typed<Q: Query<Outcome = Outcome<Term>>>(_: Q) {}
    let ordinary = reference(ReferenceMode::Ordinary);
    typed(ordinary);
    typed(APPLY);
    typed(member(false));
    typed(BODY);
    typed(CREATE);
    assert_ne!(ordinary, reference(ReferenceMode::Pattern));
    assert_ne!(
        reference(ReferenceMode::Entry),
        reference(ReferenceMode::RegisteredEntry)
    );
    assert_ne!(
        ordinary,
        Reference {
            environment: Environment::Linked(2),
            ..ordinary
        }
    );
    assert_ne!(member(true), member(false));
    assert_ne!(
        member(false),
        Member {
            requester: Environment::Linked(2),
            ..member(false)
        }
    );
    assert_ne!(
        member(false),
        Member {
            scope: Scope(1),
            ..member(false)
        }
    );
    assert_ne!(
        APPLY,
        Apply {
            formed: Some(Pack(0)),
            ..APPLY
        }
    );
    let pattern = Patterns {
        signature: SignatureId(3),
        environment: ENV,
        site: SITE,
        defaults: false,
    };
    assert_ne!(
        pattern,
        Patterns {
            defaults: true,
            ..pattern
        }
    );
    assert_ne!(
        pattern,
        Patterns {
            site: Site(9),
            ..pattern
        }
    );
    let unalias = |term| match term {
        Term(3) => Term(1),
        Term(4) => Term(2),
        _ => term,
    };
    let pair = |a, b| Compatible::new(Term(a), Term(b), unalias);
    assert_eq!(pair(3, 4), pair(1, 2));
    assert_ne!(pair(4, 3), pair(1, 2));
}

#[test]
fn restricted_edges_never_reenable_creation_or_share_the_warm_key() {
    let warm = AnyKey::from(CREATE);
    assert!(CREATE.permission().is_ok());
    let registering = Apply {
        environment: Environment::Registering(1),
        ..APPLY
    };
    assert_ne!(registering, APPLY);
    assert!(!AnyKey::from(registering).effects());
    for edge in [
        AnyKey::from(reference(ReferenceMode::Probe)),
        member(true).into(),
        BODY.into(),
        value(ValueMode::SupportCall).into(),
        Signature { family: FAMILY }.into(),
        Registration { family: None }.into(),
        Description {
            site: SITE,
            environment: ENV,
        }
        .into(),
    ] {
        let apply = AnyKey::from(APPLY).under(edge.effects());
        let cold = warm.under(apply.effects());
        assert_ne!(apply, APPLY.into());
        assert_ne!(cold, warm);
        assert_eq!(cold.under(true), cold);
        let AnyKey::Creation(key) = cold else {
            panic!("lost creation key")
        };
        assert!(!key.permission().unwrap_err().permits_rejection());
    }
}

#[test]
fn first_depth_and_cold_edges_are_distinct_from_reuse() {
    let site = AnyKey::from(reference(ReferenceMode::Ordinary));
    let nested = AnyKey::from(Reference {
        site: Site(9),
        ..reference(ReferenceMode::Form(None))
    });
    assert_eq!(cost(&BODY.into(), &site), 0);
    assert_eq!(cost(&site, &nested), 1);
    let probe = Reference {
        site: Site(9),
        ..reference(ReferenceMode::Probe)
    };
    assert_eq!(cost(&site, &probe.into()), 0);
    assert_eq!(cost(&site, &member(false).into()), 0);
    assert_eq!(cost(&site, &BODY.into()), 1);
    assert_eq!(cost(&site, &CREATE.into()), 1);
    assert_eq!(Request::Cold.charge(&site, &APPLY.into()), Some(0));
    let call = AnyKey::from(value(ValueMode::ConceptCall));
    let selection = AnyKey::from(Selection { application: APP });
    assert_eq!(Request::Cold.charge(&call, &selection), Some(1));
    assert_eq!(
        Request::Completed.charge(&member(false).into(), &selection),
        None
    );
    assert_eq!(Request::Active.charge(&call, &selection), None);
    assert_eq!(Request::Completed.charge(&call, &selection), None);
    for child in [
        AnyKey::from(Concept { application: APP }),
        member(false).into(),
    ] {
        assert_eq!(cost(&call, &child), 1);
        assert_eq!(cost(&child, &selection), 0);
    }
}

#[test]
fn phase_and_source_order_determine_the_cycle_policy() {
    let probe = Phase::Member {
        probe: true,
        name: Name(1),
    };
    assert_eq!(probe.alias_body(), probe);
    let read = Phase::Member {
        probe: false,
        name: Name(9),
    };
    assert_eq!(read.alias_body(), Phase::Source);
    assert!(read < probe);
    let edge = EdgeLabel {
        phase: Phase::Candidate(1),
        rank: SourceRank::Reference,
        file: 0,
        line: 4,
        column: 3,
        call_index: 0,
        anchor: SITE,
    };
    let late = EdgeLabel {
        call_index: 1,
        ..edge
    };
    assert!(edge.projected_order() < late.projected_order());
    let source = EdgeLabel {
        phase: Phase::Source,
        ..edge
    };
    let app = EdgeLabel {
        rank: SourceRank::Application,
        file: 1,
        ..source
    };
    assert!(app.source_order() < source.source_order());
    assert_eq!(Cycle::from_edges(&[edge, source], true), Cycle::Shared);
    assert_eq!(Cycle::from_edges(&[edge], true), Cycle::ProjectedConcept);
    assert_eq!(Cycle::from_edges(&[edge], false), Cycle::ProjectedModule);

    for key in [
        AnyKey::from(value(ValueMode::ConceptCall)),
        value(ValueMode::SupportCall).into(),
        value(ValueMode::ScalarCall(3)).into(),
        check(CheckIndex::SupportGuard).into(),
    ] {
        assert!(Cycle::ProjectedConcept.retires(key));
        assert!(Cycle::ProjectedModule.retires(key));
    }
    for key in [
        AnyKey::from(check(CheckIndex::Guard)),
        check(CheckIndex::Replay(0)).into(),
        value(ValueMode::Expression {
            expected: None,
            probe: false,
        })
        .into(),
        Concept { application: APP }.into(),
        member(true).into(),
    ] {
        assert!(!Cycle::ProjectedConcept.retires(key));
        assert!(Cycle::Shared.retires(key));
    }
}

#[test]
fn any_limit_condition_and_all_read_lifetimes_count() {
    use Lifetime::{Run, Stable};
    let first = Failure::one(Issue::Fixed(FaultId(1)), Dep::default());
    let second = Failure::one(Issue::Limit(FaultId(2)), Dep::default());
    let mut db = Db::default();
    let both = db.and(&first, &second);
    let site = db.site([]);
    let projected = db.project(site, &both);
    let barrier = db.close(&projected);
    assert_eq!(lifetime([&barrier], None, &[]), Run);
    assert_eq!(lifetime([&db.close(&first)], None, &[]), Stable);
    assert_eq!(lifetime([&first], None, &[Stable]), Stable);
    assert_eq!(lifetime([&both], None, &[]), Run);
    assert_eq!(lifetime([], None, &[Stable, Run]), Run);
    assert_eq!(lifetime([], Some(Cycle::ProjectedConcept), &[]), Run);
    assert_eq!(lifetime([], Some(Cycle::ProjectedModule), &[]), Stable);
    assert_eq!(lifetime([], Some(Cycle::Shared), &[]), Stable);
}

#[test]
fn unknown_guards_do_not_rank_and_success_carries_its_cause() {
    let open = CandidateOutcome::Pending(Obligations(1));
    assert!(open.ranking_input().is_none());
    let mut db = Db::default();
    let path = db.path(InputPath::Root(2));
    let cause = db.atom(path, Facet::Value);
    let selected = CandidateOutcome::Selected {
        frame: Rc::new(BoundFrame {
            environment: ENV,
            obligations: Obligations(0),
        }),
        cause,
    };
    assert_eq!(selected.ranking_input().unwrap().1, cause);
}

#[test]
fn a_later_hard_fault_survives_with_every_condition() {
    let mut db = Db::default();
    let path = db.path(InputPath::Root(2));
    let cause = db.atom(path, Facet::Value);
    let first = Failure::one(Issue::Rejectable(FaultId(1)), cause);
    let fixed = Issue::Fixed(FaultId(2));
    let reasons = db.and(&first, &Failure::one(fixed.clone(), Dep::default()));
    let result = db.classify(&reasons, &[2]);
    assert!(!result.soft);
    let outcome = CandidateOutcome::Hard(FailureReport {
        reasons,
        reported: result.fault,
    });
    let CandidateOutcome::Hard(report) = outcome else {
        panic!("lost hard outcome")
    };
    assert_eq!(report.reported, fixed);
    assert_eq!(report.reasons.conditions().len(), 2);
}
