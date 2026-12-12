//! The remaining requirement, admission and concept rows of §2.7.
use super::*;

const FAILED: Issue = Requirement(None);

#[test]
fn e1_to_e5_positive_guards() {
    // probe_sources.rs:331–359. The false fallback is read only after a
    // successful entry requirement. E5 fails at entry instead.
    let db = &mut Db::default();
    let [n, caller] = roots(db, [N, M]);
    let positive = fields([(Value, db.atom(n, Value))]);
    let literal = Use::default();
    let input = formal(db, caller);
    let operands = [
        Operand::<Issue>::Known(true, positive),
        Operand::Known(false, literal),
    ];
    let Operand::Known(false, conjunction) = db.decisive(Boolean::And, operands) else {
        panic!("E3 needs the decisive false operand")
    };
    atoms(db, conjunction[Value], &[]);
    for (case, entry, fallback, argument, soft) in [
        ("E1", None, positive, literal, false),  // Positive[-1]
        ("E2", None, literal, input, false),     // false
        ("E3", None, conjunction, input, false), // N > 0 and false
        ("E4", Some((true, positive)), literal, input, false),
        ("E5", Some((false, positive)), literal, input, true),
    ] {
        let guard = match entry {
            Some((false, cause)) => cause,
            Some((true, cause)) => {
                atoms(db, cause[Value], &[(n, Value)]);
                fallback
            }
            None => fallback,
        };
        let expected = if matches!(case, "E1" | "E5") {
            &[(n, Value)][..]
        } else {
            &[]
        };
        atoms(db, guard[Value], expected);
        let producer = Cause::one(FAILED, guard[Value]);
        let call = db.site([(n, argument)]);
        let failure = db.project(call, &producer);
        let expected = if soft { input[Value] } else { Dep::default() };
        assert_eq!(failure, Cause::one(FAILED, expected), "{case}");
        boundary(db, &failure, &[M], soft, FAILED);
    }
}

#[test]
fn d9_trailing_reuses_need_missing_before_and_after_literal() {
    // probe_sources.rs:312–323. A and C fall back to Integer (D).
    let db = &mut Db::default();
    let [x, m] = roots(db, [X, M]);
    let lookup = Cause::one(MemberAt("X.Key"), db.atom(x, Member));
    let need = requirement(db, &lookup, &[X], &[(x, Member)], None);
    let input = formal(db, m);
    let via_m = db.site([(x, input)]);
    let written = db.site([(x, Use::default())]);
    for (site, expected, soft) in [
        (via_m, input[Member], true),     // A
        (written, Dep::default(), false), // B
        (via_m, input[Member], true),     // C
    ] {
        let failure = db.project(site, &need);
        assert_eq!(failure, Cause::one(FAILED, expected));
        boundary(db, &failure, &[M], soft, FAILED);
    }
}

#[test]
fn admission_reads_the_deciding_facet_in_the_caller() {
    // g6au_admission.rs:63–87,113–127. R3 reads Type for Uses[N]
    // and Member for a structural constraint on Need[A].
    let db = &mut Db::default();
    let [n, m] = roots(db, [N, M]);
    let integer = formal(db, n);
    atoms(db, integer[Value], &[(n, Value)]);
    atoms(db, integer[Type], &[]);
    boundary(
        db,
        &Cause::one(Constraint, integer[Type]),
        &[N],
        false,
        Constraint,
    );
    let direct = formal(db, m);
    let holder = application(direct[Value], Dep::default());
    for (argument, soft) in [(direct, true), (holder, false)] {
        atoms(db, argument[Value], &[(m, Value)]);
        let failure = Cause::one(Constraint, argument[Member]);
        boundary(db, &failure, &[M], soft, Constraint);
    }
}

#[test]
fn boolean_concept_value_cannot_change_its_type() {
    // Concept permissions:143–169. B and not B have the same V and fixed
    // Boolean type for both actuals. C[K]+1 reads T of both operands.
    let db = &mut Db::default();
    let [b, k] = roots(db, [B, M]);
    let body = fields([(Value, db.atom(b, Value))]);
    let input = formal(db, k);
    let call = db.site([(b, input)]);
    let result = db.project(call, &body);
    atoms(db, result[Value], &[(k, Value)]);
    atoms(db, result[Type], &[]);
    let mismatch = db.union(result[Type], Use::default()[Type]);
    let issue = ConstantOperandType(Some(3));
    boundary(db, &Cause::one(issue, mismatch), &[M], false, issue);
}

#[test]
fn revision_3_closed_member_probe() {
    // Read[Missing].Result and the positive control Read[M].Result.
    let db = &mut Db::default();
    let [read, m] = roots(db, [X, M]);
    let alias = Cause::one(MemberAt("M.Key"), db.atom(read, Member));
    let input = formal(db, m);
    for (actual, soft) in [(Use::default(), false), (input, true)] {
        let site = db.site([(read, actual)]);
        let failure = db.project(site, &alias);
        assert_eq!(failure, Cause::one(MemberAt("M.Key"), actual[Member]));
        boundary(db, &failure, &[M], soft, MemberAt("M.Key"));
    }
}

#[test]
fn revision_3_inherited_binding_at_candidate_probe() {
    // Need owns Holder.Y at its instance probe. Select only owns X.
    let db = &mut Db::default();
    let [y, z, x] = roots(db, [Y, Z, X]);
    let lookup = Cause::one(MemberAt("Y.Key"), db.atom(y, Member));
    let need = requirement(db, &lookup, &[Y, Z], &[(y, Member)], None);
    let actual = formal(db, x);
    let call = db.site([(z, actual)]);
    let failure = db.project(call, &need);
    assert_eq!(failure, need);
    boundary(db, &failure, &[X], false, FAILED);
    let closed = db.close(&failure);
    assert_eq!(closed, Cause::one(FAILED, Dep::default()));
}

#[test]
fn candidate_local_default_and_concept_body_barrier() {
    // §2.6. Need[K], Need[0], Need[Z] with candidate Z=0, and Need[].
    // A failing concept fallback requirement may reject under supports.
    // The same failure under evaluate is closed before the guard boundary.
    let db = &mut Db::default();
    let [n, k, z] = roots(db, [N, M, Z]);
    let need = Cause::one(FAILED, db.atom(n, Value));
    let capture = formal(db, k);
    let local = formal(db, z);
    let literal = Use::default();
    for (actual, soft) in [
        (capture, true),
        (literal, false),
        (local, true),
        (literal, false),
    ] {
        let call = db.site([(n, actual)]);
        let support = db.project(call, &need);
        assert_eq!(support, Cause::one(FAILED, actual[Value]));
        boundary(db, &support, &[M, Z], soft, FAILED);
        let evaluated = db.close(&support);
        assert_eq!(evaluated, Cause::one(FAILED, Dep::default()));
        boundary(db, &evaluated, &[M], false, FAILED);
    }
}
