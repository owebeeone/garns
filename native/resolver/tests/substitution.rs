//! Causal uses are deliberately separate from canonical term and pack identities.
use garns_resolver::declarations::model::{Id, SymbolId};
use garns_resolver::templates::uses::*;
use garns_resolver::templates::*;

#[test]
fn decorated_pack_tails_keep_full_proofs_and_closed_elements_independent() {
    fn work(n: usize) -> u64 {
        let mut terms = Store::new(4096).unwrap();
        let term = terms.intern(Term::Nominal {
            symbol: SymbolId::from_index(1),
            category: Category::Module,
        });
        let mut uses = Uses::default();
        let mut boundaries = Substitution::default();
        let (a, outer) = boundaries.interface();
        let (b, other) = boundaries.interface();
        let (c, inner) = boundaries.interface();
        let outer_evidence = uses.token(outer);
        let other_evidence = uses.token(other);
        let inner_evidence = uses.token(inner);
        let mut captures = Vec::new();
        for index in 0..n {
            let site = uses.site(Site {
                file: "/p/synthetic.garns".to_owned(),
                line: index + 1,
                column: 1,
            });
            let evidence = match index {
                1 => outer_evidence,
                2 => other_evidence,
                _ => uses.closed(),
            };
            captures.push(uses.argument(term, site, evidence));
        }
        let raw = uses.pack(captures);
        let decorated = uses.decorate_pack(raw, inner_evidence);
        let first = uses.element(decorated, 0).unwrap();
        assert!(
            uses.contains(uses.get(first).evidence, inner, &mut terms)
                .unwrap()
        );
        assert!(
            !uses
                .contains(uses.get(first).evidence, outer, &mut terms)
                .unwrap()
        );
        let middle = uses.slice(decorated, 1, 3);
        let proof = uses.pack_evidence(middle, inner, &mut terms).unwrap();
        for token in [outer, other, inner] {
            assert!(uses.contains(proof, token, &mut terms).unwrap());
        }
        let plain_middle = uses.slice(raw, 3, n - 1);
        assert_eq!(
            uses.pack_evidence(plain_middle, inner, &mut terms).unwrap(),
            uses.closed()
        );
        let mut tail = decorated;
        for start in 0..n {
            let proof = uses.pack_evidence(tail, inner, &mut terms).unwrap();
            assert_eq!(uses.contains(proof, outer, &mut terms).unwrap(), start <= 1);
            assert_eq!(uses.contains(proof, other, &mut terms).unwrap(), start <= 2);
            assert!(uses.contains(proof, inner, &mut terms).unwrap());
            tail = uses.slice(tail, 1, uses.len(tail));
        }
        assert_eq!(uses.pack_evidence_steps, n as u64);
        assert_eq!(uses.pack_comparisons(), 0);
        boundaries.leave(c);
        boundaries.leave(b);
        boundaries.leave(a);
        uses.pack_union_steps
    }
    let a = work(256);
    let b = work(1024);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}

#[test]
fn use_environments_keep_equal_terms_distinct_and_cache_shared_prefix_lookups() {
    fn work(n: usize) -> u64 {
        let mut terms = Store::new(4096).unwrap();
        let symbol = SymbolId::from_index(1);
        let term = terms.intern(Term::Nominal {
            symbol,
            category: Category::Module,
        });
        let mut uses = Uses::default();
        let site = uses.site(Site {
            file: "/p/synthetic.garns".to_owned(),
            line: 1,
            column: 1,
        });
        let mut scopes = Substitution::default();
        let (boundary, token) = scopes.interface();
        let evidence = uses.token(token);
        let dependent = uses.argument(term, site, evidence);
        let closed = uses.argument(term, site, uses.closed());
        let base = uses.extend_environment(uses.empty_environment(), vec![(symbol, dependent)]);
        let shadow = uses.extend_environment(base, vec![(symbol, closed)]);
        assert_eq!(uses.binding(base, symbol), Some(dependent));
        assert_eq!(uses.binding(shadow, symbol), Some(closed));
        let mut environment = base;
        let absent = SymbolId::from_index(n + 5);
        for index in 0..n {
            environment = uses
                .extend_environment(environment, vec![(SymbolId::from_index(index + 2), closed)]);
            assert_eq!(uses.binding(environment, symbol), Some(dependent));
            assert_eq!(uses.binding(environment, absent), None);
        }
        scopes.leave(boundary);
        uses.environment_steps
    }
    let a = work(256);
    let b = work(1024);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}

#[test]
fn only_current_immediate_context_evidence_can_reject_and_bodies_are_barriers() {
    let mut terms = Store::new(4096).unwrap();
    let mut uses = Uses::default();
    let mut substitution = Substitution::default();
    let (outer, token) = substitution.interface();
    let evidence = uses.token(token);
    let missing = Failure::new("E_MEMBER", "no such member");
    assert!(
        substitution
            .can_reject(&missing, evidence, &mut uses, &mut terms)
            .unwrap()
    );
    assert!(
        !substitution
            .can_reject(&missing, uses.closed(), &mut uses, &mut terms)
            .unwrap()
    );
    let body = substitution.body();
    assert!(
        !substitution
            .can_reject(&missing, evidence, &mut uses, &mut terms)
            .unwrap()
    );
    let (inner, inner_token) = substitution.interface();
    assert!(
        !substitution
            .can_reject(&missing, evidence, &mut uses, &mut terms)
            .unwrap()
    );
    let inner_evidence = uses.token(inner_token);
    assert!(
        substitution
            .can_reject(&missing, inner_evidence, &mut uses, &mut terms)
            .unwrap()
    );
    substitution.leave(inner);
    substitution.leave(body);
    assert!(
        substitution
            .can_reject(&missing, evidence, &mut uses, &mut terms)
            .unwrap()
    );
    for code in [
        "E_ALIAS_LIMIT",
        "E_CONCEPT_LIMIT",
        "E_INTERNAL",
        "E_CONSTANT_UNSUPPORTED",
        "E_SPECIALIZATION_AMBIGUOUS",
    ] {
        assert!(
            !substitution
                .can_reject(
                    &Failure::new(code, "hard failure"),
                    evidence,
                    &mut uses,
                    &mut terms
                )
                .unwrap()
        );
    }
    substitution.leave(outer);
}

#[test]
fn distinct_capture_sites_share_semantic_terms_and_pack_tails_keep_their_use_sites() {
    let mut terms = Store::new(4096).unwrap();
    let term = terms.intern(Term::Nominal {
        symbol: SymbolId::from_index(1),
        category: Category::Type,
    });
    let mut uses = Uses::default();
    let captures: Vec<_> = (0..10_000)
        .map(|i| {
            let site = uses.site(Site {
                file: "/p/synthetic.garns".to_owned(),
                line: i + 1,
                column: 1,
            });
            uses.argument(term, site, uses.closed())
        })
        .collect();
    let mut tail = uses.pack(captures.iter().copied());
    let mut scopes = Substitution::default();
    let (boundary, token) = scopes.interface();
    for expected in captures {
        assert_eq!(
            uses.pack_evidence(tail, token, &mut terms).unwrap(),
            uses.closed()
        );
        let actual = uses.element(tail, 0).unwrap();
        assert_eq!(actual, expected);
        assert_eq!(uses.get(actual).term, term);
        tail = uses.slice(tail, 1, uses.len(tail));
    }
    assert!(uses.is_empty(tail));
    assert_eq!(uses.pack_comparisons(), 0);
    assert_eq!(uses.pack_evidence_steps, 10_000);
    assert!(uses.pack_union_steps <= 50_000);
    scopes.leave(boundary);
}

#[test]
fn evidence_membership_visits_a_shared_dag_linearly_and_reuses_negative_answers() {
    fn work(n: usize) -> u64 {
        garns_resolver::stack::run(8192, move || {
            let mut terms = Store::new(4096).unwrap();
            let mut uses = Uses::default();
            let mut scopes = Substitution::default();
            let mut joined = uses.closed();
            for _ in 0..n {
                let (boundary, token) = scopes.interface();
                let leaf = uses.token(token);
                joined = uses.join(joined, leaf);
                scopes.leave(boundary);
            }
            let (boundary, absent) = scopes.interface();
            assert!(!uses.contains(joined, absent, &mut terms).unwrap());
            let first = uses.evidence_steps;
            for _ in 0..n {
                assert!(!uses.contains(joined, absent, &mut terms).unwrap());
            }
            assert_eq!(uses.evidence_steps, first);
            scopes.leave(boundary);
            first
        })
        .unwrap()
    }
    let a = work(256);
    let b = work(1024);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}
