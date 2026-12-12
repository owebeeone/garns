//! Zip witnesses from §2.7 and zip_failures/tests.rs:31–158.
use super::*;

fn mismatch(entries: &[(u32, Dep)]) -> Condition<Issue> {
    Condition {
        fault: PackLengthMismatch,
        kind: ConditionKind::Zip(entries.into()),
    }
}

#[test]
fn every_mask_preserves_the_shared_producer_in_both_orders() {
    let db = &mut Db::default();
    let inputs = roots(db, [A, B, C]);
    let shapes = inputs.map(|p| db.atom(p, Shape));
    let captured = roots(db, [X, Y, Z]).map(|p| db.atom(p, Shape));
    // Set bit i supplies pack i by expansion, otherwise use a written
    // list. Each site is reused in the reverse traversal.
    let sites = std::array::from_fn::<_, 8, _>(|mask| {
        let deps = [0, 1, 2].map(|i| {
            if mask & (1 << i) != 0 {
                captured[i]
            } else {
                Dep::default()
            }
        });
        let bindings = [0, 1, 2].map(|i| (inputs[i], fields([(Shape, deps[i])])));
        (db.site(bindings), deps)
    });
    // Independent truth table. Two equal lengths allow changing the
    // outlier alone or changing both equal packs. Three distinct
    // lengths require at least two changes.
    for (lengths, soft_masks) in [
        ([0, 0, 2], &[3, 4, 5, 6, 7][..]),
        ([0, 2, 0], &[2, 3, 5, 6, 7]),
        ([2, 0, 0], &[1, 3, 5, 6, 7]),
        ([1, 1, 2], &[3, 4, 5, 6, 7]),
        ([1, 2, 1], &[2, 3, 5, 6, 7]),
        ([2, 1, 1], &[1, 3, 5, 6, 7]),
        ([0, 1, 2], &[3, 5, 6, 7]),
    ] {
        let facts = |deps: [Dep; 3]| [0, 1, 2].map(|i| (lengths[i], deps[i]));
        let broken = db.zip(PackLengthMismatch, facts(shapes));
        // [1,1,2], mask 001 is the fixed Bs/Cs contradiction at
        // Outer[Xs...].Inner[1].Broken[1,2] (regressions:330–351).
        for mask in (0..8).chain((0..8).rev()) {
            let (site, deps) = sites[mask];
            let projected = db.project(site, &broken);
            assert_eq!(projected.conditions(), [mismatch(&facts(deps))]);
            let expected = Classification {
                soft: soft_masks.contains(&mask),
                fault: PackLengthMismatch,
            };
            for _ in 0..2 {
                assert_eq!(
                    db.classify(&projected, &[X, Y, Z]),
                    expected,
                    "{lengths:?}/{mask:03b}"
                );
            }
        }
        assert_eq!(broken.conditions(), [mismatch(&facts(shapes))]);
    }
}

#[test]
fn ambient_lengths_survive_aliases_and_are_unowned() {
    // scheduler_review_regressions.rs:259–302. Indexed and bare
    // expansions fail at the same zip. The size of Pick's Cs is unread.
    let db = &mut Db::default();
    let [a, b, c] = roots(db, [A, B, C]);
    let [left, right] = [a, b].map(|p| db.atom(p, Shape));
    let alias = db.site([]);
    let candidate = db.site([(c, Use::default())]);
    for (l, r) in [(1, 2), (2, 1)] {
        let inline = db.zip(PackLengthMismatch, [(l, left), (r, right)]);
        let broken = db.project(alias, &inline);
        let wrapped = db.project(alias, &broken);
        for path in [&broken, &inline, &wrapped, &wrapped, &inline, &broken] {
            let probe = db.project(candidate, path);
            assert_eq!(probe.conditions(), [mismatch(&[(l, left), (r, right)])]);
            boundary(db, &probe, &[C], false, PackLengthMismatch);
            // DR-12 control. An instance probe also owns the inherited packs.
            boundary(db, &probe, &[A, B, C], true, PackLengthMismatch);
        }
    }
}

#[test]
fn constructed_written_pair_has_fixed_length_despite_payload() {
    // Outer[V,V].Broken[1]
    let db = &mut Db::default();
    let [a, c, v] = roots(db, [A, C, M]);
    let [left, right] = [a, c].map(|p| db.atom(p, Shape));
    let broken = db.zip(PackLengthMismatch, [(2, left), (1, right)]);
    let pair = fields([(Value, db.atom(v, Value))]);
    let call = db.site([(a, pair), (c, Use::default())]);
    atoms(db, pair[Value], &[(v, Value)]);
    atoms(db, pair[Shape], &[]);
    let probe = db.project(call, &broken);
    assert_eq!(
        probe.conditions(),
        [mismatch(&[(2, Dep::default()), (1, Dep::default())])]
    );
    boundary(db, &probe, &[M], false, PackLengthMismatch);
}

#[test]
fn indexing_keeps_the_bad_receiver_alongside_the_zip() {
    // scheduler_review_regressions.rs:449–488.
    // Bad[...Cs] = R[Outer[1].Broken[Cs...]]
    let db = &mut Db::default();
    let [a, source, cs, r, xs, v] = roots(db, [A, B, C, N, X, M]);
    let [left, right, forwarded, owned] = [a, source, cs, xs].map(|p| db.atom(p, Shape));
    let broken = db.zip(PackLengthMismatch, [(1, left), (2, right)]);
    let index = db.site([(a, Use::default()), (source, fields([(Shape, forwarded)]))]);
    let zip = db.project(index, &broken);
    let closed = Dep::default();
    assert_eq!(zip.conditions(), [mismatch(&[(1, closed), (2, forwarded)])]);
    // R1. An unconstrained value R has T = V. A list has no receiver
    // failure. An integer or V used as an integer does.
    let issue = ConstantOperandType(None);
    let r_type = db.atom(r, Value);
    let receiver = Cause::one(issue, r_type);
    let both = db.and(&zip, &receiver);
    assert_eq!(both.conditions()[1].kind, ConditionKind::AnyOf(r_type));
    let mut input = formal(db, v);
    input[Type] = input[Value];
    input[Validity] = input[Type];
    let int = Use::default();
    for (name, actual, body, soft, fault) in [
        ("1", int, &both, false, issue),
        ("[1]", Use::default(), &zip, true, PackLengthMismatch),
        ("V", input, &both, true, PackLengthMismatch),
    ] {
        let call = db.site([(r, actual), (cs, fields([(Shape, owned)]))]);
        let probe = db.project(call, body);
        let mut expected = vec![mismatch(&[(1, closed), (2, owned)])];
        if name != "[1]" {
            expected.push(Condition {
                fault: issue,
                kind: ConditionKind::AnyOf(actual[Value]),
            });
        }
        assert_eq!(probe.conditions(), expected, "receiver {name}");
        let roots: &[u32] = if name == "V" { &[M, X] } else { &[X] };
        boundary(db, &probe, roots, soft, fault);
    }
}
