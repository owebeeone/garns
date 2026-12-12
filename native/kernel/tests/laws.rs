//! §2.5 laws over synthetic bindings. No resolver or diagnostic renderer.
use garns_kernel::dependence::{
    Boolean::{And, Implies, Or},
    ConditionKind::{AnyOf, Zip},
    Db, Dep,
    Facet::{Kind, Member, Shape, Type, Validity, Value},
    Facets, Failure, Fault,
    InputPath::*,
    Operand::{self, Failed, Known, Pending, PendingValidation},
    Path,
};
use std::hash::{Hash, Hasher};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Cause {
    Missing(u32),
    Length,
    Exhausted,
    Limit,
}

use Cause::*;

// Force collisions between faults, including different anchors. Equality
// must still be structural when collecting mandatory operands.
impl Hash for Cause {
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

impl Fault for Cause {
    fn permits_rejection(&self) -> bool {
        *self != Limit
    }
}

fn inputs(db: &mut Db, p: Path) -> Facets<Dep> {
    let mut facts = Facets::default();
    for facet in [Value, Kind, Type, Validity, Shape, Member] {
        facts[facet] = db.atom(p, facet);
    }
    facts
}

#[test]
fn join_is_a_semilattice_in_each_facet() {
    let mut db = Db::default();
    let [p, q, r] = [0, 1 << 31, u32::MAX].map(|i| db.path(Root(i)));
    let [a, b, c] = [p, q, r].map(|p| inputs(&mut db, p));
    let ab = db.join(a, b);
    let bc = db.join(b, c);
    assert_eq!(db.join(a, a), a);
    assert_eq!(db.join(a, Facets::default()), a);
    assert_eq!(db.join(b, a), ab);
    assert_eq!(db.join(ab, c), db.join(a, bc));
    for facet in [Value, Kind, Type, Validity, Shape, Member] {
        let atoms = db.atoms(ab[facet]);
        assert_eq!(atoms.len(), 2);
        assert!(atoms.contains(&(p, facet)) && atoms.contains(&(q, facet)));
    }
    let site = db.site([(p, c), (q, a)]);
    assert_eq!(db.project(site, &ab), db.join(c, a));
    assert_eq!(db.project(site, &a), c);
    assert_eq!(db.project(site, &b), a);
}

#[test]
fn substitute_exact_paths_once_and_compose_at_the_next_site() {
    let mut db = Db::default();
    let [p, q, ambient] = [0, 1, 2].map(|i| db.path(Root(i)));
    let view = db.path(Slice(p, 2, 7));
    let suffix = db.path(Slice(view, 1, 4));
    assert_eq!(suffix, db.path(Slice(p, 3, 6)));
    assert_eq!(db.path(Element(suffix, 1)), db.path(Element(p, 4)));
    let paths = [
        p,
        db.path(Element(p, 0)),
        db.path(Element(p, 1)),
        suffix,
        db.path(Binding(p, 1)),
        db.path(Argument(p, 1)),
        db.path(Family(p)),
        db.path(Target(p)),
        db.path(Reference(p)),
        db.path(Surface(p)),
    ];
    let bindings = paths
        .into_iter()
        .enumerate()
        .map(|(i, x)| {
            let arg = db.path(Argument(q, i));
            let mut usage = Facets::default();
            usage[Member] = db.atom(arg, Type);
            (x, usage)
        })
        .collect::<Vec<_>>();
    let site = db.site(bindings.clone());
    let closed = db.site(paths.map(|x| (x, Facets::default())));
    let inherited = db.atom(ambient, Validity);
    for (path, usage) in bindings {
        let producer = inputs(&mut db, path);
        assert_eq!(db.project(site, &producer), usage);
        assert_eq!(db.project(closed, &producer), Facets::default());
        let combined = db.union(producer[Member], inherited);
        let expected = db.union(usage[Member], inherited);
        assert_eq!(db.project(site, &combined), expected);
        assert_eq!(db.project(closed, &combined), inherited);
        let next = db.site([(db.atoms(usage[Member])[0].0, Facets::default())]);
        assert_eq!(db.project(next, &expected), inherited);
        let misses = db.metrics().projection_misses;
        assert_eq!(db.project(site, &combined), expected);
        assert_eq!(db.metrics().projection_misses, misses);
    }
}

#[test]
#[should_panic(expected = "missing bound input path")]
fn an_incomplete_binding_cannot_be_treated_as_ambient_or_closed() {
    let mut db = Db::default();
    let p = db.path(Root(0));
    let element = db.path(Element(p, 0));
    let member = db.atom(element, Member);
    let site = db.site([(p, Facets::default())]);
    db.project(site, &member);
}

#[test]
#[should_panic(expected = "missing mandatory failure")]
fn conjunction_cannot_publish_an_empty_failure() {
    Db::default().and_all::<Cause>([]);
}

#[test]
#[should_panic(expected = "zip requires a length mismatch")]
fn equal_lengths_do_not_form_a_failure() {
    Db::default().zip(Length, [(0, Dep::default()), (0, Dep::default())]);
}

#[test]
fn conjunction_is_associative_and_deduplicates_exact_conditions_in_order() {
    let mut db = Db::default();
    let p = db.path(Root(1));
    let x = db.atom(p, Type);
    let y = db.atom(p, Value);
    let a = Failure::one(Missing(3), x);
    let b = Failure::one(Missing(4), x);
    let c = Failure::one(Missing(3), y);
    let ab = db.and(&a, &b);
    let bc = db.and(&b, &c);
    let combined = db.and_all([&a, &b, &c, &a, &bc]);
    assert_eq!(db.and(&ab, &c), combined);
    assert_eq!(db.and(&a, &bc), combined);
    assert_eq!(db.and(&combined, &combined), combined);
    assert_ne!(db.and(&b, &a), ab);
    let conditions = combined.conditions();
    assert_eq!(conditions.len(), 3);
    assert_eq!(conditions[0], a.conditions()[0]);
    assert_eq!(conditions[1], b.conditions()[0]);
    assert_eq!(conditions[2], c.conditions()[0]);
    let barrier = db.close(&combined);
    assert_eq!(db.close(&barrier), barrier);
    let site = db.site([(p, Facets::default())]);
    assert_eq!(db.project(site, &combined), barrier);
    assert_eq!(db.project(site, &barrier), barrier);
    assert_eq!(barrier.conditions().len(), 3);
    for (before, after) in conditions.iter().zip(barrier.conditions()) {
        assert_eq!(before.fault, after.fault);
        assert_eq!(after.kind, AnyOf(Dep::default()));
    }
    let remap = db.site([(p, inputs_for_both(x))]);
    let projected = db.project(remap, &combined);
    assert_eq!(projected.conditions().len(), 3);
    let operands = [Failed(projected.clone()), Pending];
    assert_eq!(db.decisive(And, operands), Failed(projected));
}

fn inputs_for_both(dep: Dep) -> Facets<Dep> {
    let mut usage = Facets::default();
    usage[Type] = dep;
    usage[Value] = dep;
    usage
}

#[test]
fn classification_is_local_and_reports_first_unsatisfied_condition() {
    let mut db = Db::default();
    let [p, q] = [4, u32::MAX].map(|i| db.path(Root(i)));
    let a = Failure::one(Missing(1), db.atom(p, Member));
    let b = Failure::one(Missing(2), db.atom(q, Member));
    let f = db.and(&a, &b);
    for (owners, soft, fault) in [
        (&[4, u32::MAX][..], true, Missing(1)),
        (&[4], false, Missing(2)),
        (&[u32::MAX], false, Missing(1)),
        (&[], false, Missing(1)),
    ] {
        let result = db.classify(&f, owners);
        assert_eq!((result.soft, result.fault), (soft, fault));
    }
    let never = Failure::one(Limit, db.atom(p, Value));
    let mixed = db.and(&a, &never);
    let result = db.classify(&mixed, &[4]);
    assert_eq!((result.soft, result.fault), (false, Limit));
    let fixed = db.close(&f);
    assert!(!db.classify(&fixed, &[4, u32::MAX]).soft);
}

#[test]
fn zip_keeps_lengths_and_only_shape_atoms_until_exhaustion() {
    let mut db = Db::default();
    let [p, q, r] = [0, 1, 2].map(|i| db.path(Root(i)));
    let [x, y, z] = [p, q, r].map(|p| db.atom(p, Shape));
    let value = db.atom(q, Value);
    let zip = db.zip(Length, [(0, x), (1, y), (1, Dep::default())]);
    let mut usage = Facets::default();
    usage[Shape] = db.union(value, z);
    usage[Value] = value;
    let site = db.site([(p, usage)]);
    let result = db.project(site, &zip);
    let entries = [(0, z), (1, y), (1, Dep::default())];
    assert_eq!(result.conditions()[0].kind, Zip(entries.into()));
    assert!(!db.classify(&result, &[1]).soft);
    assert!(db.classify(&result, &[2]).soft);
    let blocked = db.zip(Limit, entries);
    assert!(!db.classify(&blocked, &[1, 2]).soft);
    let other = Failure::one(Missing(7), value);
    let all = db.and(&result, &other);
    let shapes = db.union(y, z);
    let expected = db.union(shapes, value);
    assert_eq!(db.causes(&all), expected);
    let exhausted = db.any(Exhausted, &[result, other]);
    assert_eq!(exhausted, Failure::one(Exhausted, expected));
    assert!(db.classify(&exhausted, &[1]).soft);
    assert!(!db.classify(&all, &[1]).soft);
    let closed = db.close(&all);
    assert_eq!(db.causes(&closed), Dep::default());
}

#[test]
#[should_panic(expected = "zip requires shape atoms")]
fn value_cannot_substitute_for_shape() {
    let mut db = Db::default();
    let p = db.path(Root(0));
    let value = db.atom(p, Value);
    db.zip(Length, [(2, value), (1, Dep::default())]);
}

#[test]
fn boolean_values_use_only_decisive_inputs_and_validity_uses_all_visited() {
    let mut db = Db::default();
    let [p, q] = [1, 2].map(|i| db.path(Root(i)));
    let [a, b] = [p, q].map(|p| inputs(&mut db, p));
    let both = db.join(a, b);
    for (op, lhs, rhs, answer, decisive) in [
        (And, true, true, true, both),
        (And, true, false, false, b),
        (Or, false, true, true, b),
        (Or, false, false, false, both),
        (Implies, true, true, true, b),
        (Implies, true, false, false, both),
    ] {
        let mut expected = Facets::default();
        expected[Value] = decisive[Value];
        expected[Validity] = both[Validity];
        let result = db.decisive::<Cause>(op, [Known(lhs, a), Known(rhs, b)]);
        assert_eq!(result, Known(answer, expected));
    }
    for (op, lhs, answer) in [
        (And, false, false),
        (Or, true, true),
        (Implies, false, true),
    ] {
        let mut expected = Facets::default();
        expected[Value] = a[Value];
        expected[Validity] = a[Validity];
        let operands =
            std::iter::once(Known(lhs, a)).chain(std::iter::from_fn(|| panic!("short circuit")));
        assert_eq!(db.decisive::<Cause>(op, operands), Known(answer, expected));
    }
}

#[test]
fn boolean_validation_continues_after_a_failure_unless_every_condition_is_fixed() {
    let mut db = Db::default();
    let p = db.path(Root(0));
    let a = Failure::one(Missing(1), db.atom(p, Member));
    let b = Failure::one(Missing(2), Dep::default());
    let c = Failure::one(Limit, db.atom(p, Kind));
    let mixed = db.and(&b, &a);
    let all = db.and(&mixed, &c);
    let operands = [
        Failed(mixed),
        Pending,
        Known(false, Facets::default()),
        Failed(c.clone()),
    ];
    assert_eq!(db.decisive(And, operands), Failed(all));
    assert_eq!(
        db.decisive(Or, [Pending, Failed(a.clone())]),
        PendingValidation(a)
    );
    let fixed = db.and(&b, &c);
    let first = Operand::Failed(fixed.clone());
    let operands = std::iter::once(first).chain(std::iter::from_fn(|| panic!("fixed")));
    assert_eq!(db.decisive(Or, operands), Failed(fixed));
}

#[test]
fn pending_boolean_validates_fixed_siblings_without_committing_a_value() {
    let mut db = Db::default();
    let fixed = Failure::one(Missing(2), Dep::default());
    for op in [And, Or, Implies] {
        for rhs in [true, false] {
            let answer = db.decisive::<Cause>(op, [Pending, Known(rhs, Facets::default())]);
            assert_eq!(answer, Pending);
        }
        let answer = db.decisive(op, [Pending, Failed(fixed.clone())]);
        assert_eq!(answer, Failed(fixed.clone()));
    }
    for (op, stop) in [(And, false), (Or, true)] {
        let values = [Pending, Known(stop, Facets::default())]
            .into_iter()
            .chain(std::iter::from_fn(|| panic!("past short circuit")));
        assert_eq!(db.decisive::<Cause>(op, values), Pending);
    }
}

#[test]
fn pending_guard_can_defer_only_caller_dependent_validation() {
    let mut db = Db::default();
    let formal = db.path(Root(1));
    let caller = db.path(Root(2));
    let argument = inputs(&mut db, caller);
    let supplied = db.site([(formal, argument)]);
    let literal = db.site([(formal, Facets::default())]);
    let first = Failure::one(Missing(1), db.atom(formal, Member));
    let check = db.decisive(And, [Pending, Failed(first)]);
    let PendingValidation(reasons) = &check else {
        panic!("validation lost")
    };
    let owned = db.project(supplied, reasons);
    assert!(db.classify(&owned, &[2]).soft);
    let closed = db.project(literal, reasons);
    let result = db.classify(&closed, &[2]);
    assert_eq!((result.soft, result.fault), (false, Missing(1)));

    let sibling = Failure::one(Missing(2), Dep::default());
    let combined = db.decisive(And, [check, Failed(sibling)]);
    let PendingValidation(reasons) = combined else {
        panic!("validation lost")
    };
    assert_eq!(reasons.conditions().len(), 2);
    let owned = db.project(supplied, &reasons);
    let result = db.classify(&owned, &[2]);
    assert_eq!((result.soft, result.fault), (false, Missing(2)));
}

#[test]
fn sparse_projection_can_exchange_or_merge_causes_without_reordering_faults() {
    let mut db = Db::default();
    let [p, q, r, s] = [0, 1, u32::MAX, 1 << 31].map(|i| db.path(Root(i)));
    let [x, y, a, b] = [p, q, r, s].map(|path| db.atom(path, Member));
    let ambient = db.union(a, b);
    let first = Failure::one(Missing(1), x);
    let second = Failure::one(Missing(2), ambient);
    let third = Failure::one(Missing(1), y);
    let table = db.and_all([&first, &second, &third]);
    let [left, right] = [p, q].map(|path| inputs(&mut db, path));
    let swap = db.site([(p, right), (q, left)]);
    let swapped = db.project(swap, &table);
    assert_eq!(swapped, db.and_all([&third, &second, &first]));
    let merge = db.site([(p, right)]);
    let merged = db.project(merge, &swapped);
    assert_eq!(db.ordered(&merged).len(), 3);
    assert_eq!(merged.conditions()[0], merged.conditions()[2]);
    let prepended = db.and(&second, &merged);
    assert_eq!(prepended, db.and(&second, &third));
    let hard = db.classify(&prepended, &[1]);
    assert_eq!((hard.soft, hard.fault), (false, Missing(2)));
    assert!(db.classify(&prepended, &[1, u32::MAX]).soft);
    let barrier = db.close(&table);
    assert_eq!(barrier.conditions().len(), 3);
    assert_eq!(db.and_all([&barrier]).conditions().len(), 2);
}

#[test]
fn zip_identity_includes_repeated_lengths_and_positions_after_a_round_trip() {
    let mut db = Db::default();
    let [p, q, r] = [0, 1, 2].map(|i| db.path(Root(i)));
    let [x, y, z] = [p, q, r].map(|path| db.atom(path, Shape));
    let original = db.zip(Length, [(1, x), (2, z), (3, x)]);
    let reversed = db.zip(Length, [(3, x), (2, z), (1, x)]);
    let forwarded = db.zip(Length, [(1, y), (2, z), (3, y)]);
    let [left, right] = [p, q].map(|path| inputs(&mut db, path));
    let go = db.site([(p, right)]);
    let back = db.site([(q, left)]);
    let projected = db.project(go, &original);
    assert_eq!(projected, forwarded);
    let restored = db.project(back, &projected);
    assert_eq!(restored, original);
    let joined = db.and_all([&original, &restored, &reversed]);
    assert_eq!(db.ordered(&joined).len(), 2);
    assert_eq!(joined.conditions()[1], reversed.conditions()[0]);
    assert!(!db.classify(&joined, &[2]).soft);
    assert!(db.classify(&joined, &[0]).soft);
}

#[test]
fn a_pending_operand_does_not_cancel_the_validation_duty_after_a_failure() {
    for (op, stop) in [(And, false), (Or, true)] {
        for pending_first in [false, true] {
            let mut db = Db::default();
            let formal = db.path(Root(1));
            let own = Failed(Failure::one(Missing(1), db.atom(formal, Member)));
            let fixed = Failed(Failure::one(Missing(2), Dep::default()));
            let pair = if pending_first {
                [Pending, own]
            } else {
                [own, Pending]
            };
            let operands = pair
                .into_iter()
                .chain([Known(stop, Facets::default()), fixed]);
            let reasons = match db.decisive(op, operands) {
                PendingValidation(checks) if pending_first => checks,
                Failed(checks) if !pending_first => checks,
                _ => panic!("the first unresolved value and its checks must survive"),
            };
            assert_eq!(db.ordered(&reasons).len(), 2);
            let hard = db.classify(&reasons, &[1]);
            assert_eq!((hard.soft, hard.fault), (false, Missing(2)));
            let other = db.classify(&reasons, &[]);
            assert_eq!((other.soft, other.fault), (false, Missing(1)));
        }
    }
}

#[test]
fn a_discarded_zip_value_cannot_become_shape_at_a_later_site() {
    let mut db = Db::default();
    let [formal, middle, owner] = [0, 1, 2].map(|i| db.path(Root(i)));
    let shape = db.atom(formal, Shape);
    let value = db.atom(middle, Value);
    let final_shape = db.atom(owner, Shape);
    let zip = db.zip(Length, [(0, shape), (1, Dep::default())]);
    let plain = Failure::one(Missing(1), shape);
    let both = db.and(&plain, &zip);
    let mut a = Facets::default();
    a[Shape] = value;
    let mut b = Facets::default();
    b[Value] = final_shape;
    let first = db.site([(formal, a)]);
    let second = db.site([(middle, b)]);
    let inner = db.project(first, &both);
    let outer = db.project(second, &inner);
    // Neither intermediate view was rendered. The two conditions started
    // from the same shape but only the ordinary cause could keep a value.
    assert_eq!(db.causes(&outer), final_shape);
    let result = db.classify(&outer, &[2]);
    assert_eq!((result.soft, result.fault), (false, Length));
    let rows = db.ordered(&outer);
    assert_eq!(rows[0].kind, AnyOf(final_shape));
    assert_eq!(
        rows[1].kind,
        Zip([(0, Dep::default()), (1, Dep::default())].into())
    );
    let projected_zip = db.project(first, &zip);
    assert_eq!(db.causes(&projected_zip), Dep::default());
    // An all-closed mismatch is still a Zip. Only a barrier turns it into
    // an ordinary fixed condition for mandatory sibling validation.
    let sibling = Failure::one(Missing(2), Dep::default());
    let barrier = db.close(&projected_zip);
    for (reason, expected) in [(projected_zip, 2), (barrier, 1)] {
        let Failed(group) = db.decisive(And, [Failed(reason), Failed(sibling.clone())]) else {
            panic!("lost mismatch");
        };
        assert_eq!(db.ordered(&group).len(), expected);
    }
}

#[test]
fn delayed_projection_deduplicates_at_the_last_conjunction_only() {
    let mut db = Db::default();
    let [p, q, r, s] = [0, 1, 2, 3].map(|i| db.path(Root(i)));
    let [a, b, c, d] = [p, q, r, s].map(|p| db.atom(p, Value));
    let one = |dep| Failure::one(Missing(1), dep);
    let calls = db.and(&one(a), &one(b));
    let merge = db.site([(p, inputs_for_both(b))]);
    let inner = db.project(merge, &calls);
    let prepend = db.and(&one(c), &inner);
    let interloper = Failure::one(Missing(2), c);
    let group = db.and_all([&interloper, &prepend, &one(b)]);
    let finish = db.site([(q, inputs_for_both(d)), (r, inputs_for_both(d))]);
    let outer = db.project(finish, &group);
    let rows = db.ordered(&outer);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].fault, Missing(2));
    assert_eq!(rows[1].fault, Missing(1));
    assert_eq!(rows[1], rows[2]);
    assert!(rows.iter().all(|row| row.kind == AnyOf(d)));
    assert_eq!(db.and_all([&outer]).conditions().len(), 2);
}

#[test]
fn joining_sibling_projections_keeps_each_first_occurrence_in_call_order() {
    let mut db = Db::default();
    let [p, q, r, s] = [0, 1, 2, 3].map(|v| db.path(Root(v)));
    let [x, y, a, b] = [p, q, r, s].map(|path| db.atom(path, Shape));
    let joined = db.union(x, y);
    let zip = db.zip(Length, [(1, x), (2, y)]);
    let shared = Failure::one(Missing(1), joined);
    let left = Failure::one(Missing(2), x);
    let right = Failure::one(Missing(3), y);
    let original = db.and_all([&zip, &shared, &left, &right]);
    let mut use_a = Facets::default();
    use_a[Shape] = a;
    let mut use_b = Facets::default();
    use_b[Shape] = b;
    let first = db.site([(p, use_a)]);
    let equivalent = db.site([(p, use_a), (s, Facets::default())]);
    let second = db.site([(q, use_b)]);
    let third = db.site([(p, use_b)]);
    let swap = db.site([(p, use_b), (q, use_a)]);
    let rev = db.site([(p, use_a), (q, use_b)]);
    let extra = Failure::one(Missing(4), a);
    let mut siblings = Vec::new();
    for site in [first, second, equivalent, third, swap, rev] {
        siblings.push(db.project(site, &original));
    }
    // One sibling is already observed. The two last siblings have
    // equal aggregate supports but different ordered zip positions.
    assert_eq!(db.ordered(&siblings[1]).len(), 4);
    siblings.insert(2, extra);
    let combined = db.and_all(&siblings);
    let mut expected = Vec::new();
    for view in &siblings {
        for row in db.ordered(view) {
            if !expected.contains(row) {
                expected.push(row.clone());
            }
        }
    }
    assert_eq!(db.ordered(&combined), expected);
    let soft = db.classify(&combined, &[0, 1, 2, 3]);
    assert_eq!((soft.soft, soft.fault), (true, Length));
    let hard = db.classify(&combined, &[2, 3]);
    assert_eq!((hard.soft, hard.fault), (false, Missing(3)));
}
