//! Alternate two shared bindings while changing the last caller every time.
//! Only the first two views contribute a prefix, giving 3n ordered rows.
use super::{At, excess};
use garns_kernel::dependence::{
    Condition, ConditionKind, Db, Dep, Facet,
    Facet::{Member, Shape, Value},
    Facets, Failure, InputPath, Work,
};

fn usage(db: &mut Db, id: u32, facet: Facet) -> Facets<Dep> {
    let caller = db.path(InputPath::Root(id));
    let mut binding = Facets::default();
    binding[facet] = db.atom(caller, facet);
    binding
}

// The two adjacent formals either straddle 65536 or both fall below it.
fn paired(n: usize, split: bool) -> Work {
    let mut db = Db::default();
    let tail = db.path(InputPath::Root(0));
    let left = db.path(InputPath::Root(65535));
    let right = db.path(InputPath::Root(if split { 65536 } else { 65534 }));
    let changing = db.atom(tail, Value);
    let a = db.atom(left, Value);
    let b = db.atom(right, Value);
    let pair = db.union(a, b);
    let mut conditions = Vec::new();
    let mut shapes = Vec::new();
    for i in 1..=n + 1 {
        let list = db.path(InputPath::Root(65536 + i as u32));
        let shape = db.atom(list, Shape);
        shapes.push(shape);
        let (fault, input) = if i <= n {
            (At(i), pair)
        } else {
            (At(0), changing)
        };
        conditions.push(Failure::one(fault, db.union(input, shape)));
    }
    let producer = db.and_all(&conditions);
    let mut views = Vec::new();
    let mut bindings = Vec::new();
    for i in 0..n as u32 {
        let a = usage(&mut db, 1 + 2 * (i % 2), Value);
        let b = usage(&mut db, 2 + 2 * (i % 2), Value);
        let last = usage(&mut db, i + 5, Value);
        let site = db.site([(tail, last), (left, a), (right, b)]);
        views.push(db.project(site, &producer));
        bindings.push((a[Value], b[Value], last[Value]));
    }
    let group = db.and_all(&views);
    let full = db.classify(&group, &(1..n as u32 + 5).collect::<Vec<_>>());
    let partial = db.classify(&group, &[1, 2, 3, 4]);
    assert_eq!((full.soft, full.fault), (true, At(1)));
    assert_eq!((partial.soft, partial.fault), (false, At(0)));
    let rows = db.ordered(&group);
    let work = db.metrics();
    assert_eq!(rows.len(), 3 * n);
    // Build the expected unions only after measuring the ordered read.
    let mut expected = Vec::new();
    for (i, (a, b, last)) in bindings.into_iter().enumerate() {
        if i < 2 {
            let mapped = db.union(a, b);
            for (j, &shape) in shapes[..n].iter().enumerate() {
                expected.push((At(j + 1), db.union(mapped, shape)));
            }
        }
        expected.push((At(0), db.union(last, shapes[n])));
    }
    assert_eq!(rows.len(), expected.len());
    for (row, (fault, dep)) in rows.iter().zip(expected) {
        assert_eq!(row.fault, fault);
        assert_eq!(row.kind, ConditionKind::AnyOf(dep));
    }
    work
}

fn both_zip_slots(n: usize) -> Work {
    let mut db = Db::default();
    let [left, right, tail] = [0, 1, 2].map(|i| db.path(InputPath::Root(i)));
    let a = db.atom(left, Shape);
    let b = db.atom(right, Shape);
    let mut conditions: Vec<_> = (0..n).map(|i| db.zip(At(i), [(1, a), (2, b)])).collect();
    conditions.push(Failure::one(At(n), db.atom(tail, Member)));
    let producer = db.and_all(&conditions);
    let mut views = Vec::new();
    let mut expected = Vec::new();
    for i in 0..n as u32 {
        let a = usage(&mut db, 3 + i % 2, Shape);
        let b = usage(&mut db, 5 + i % 2, Shape);
        let last = usage(&mut db, 7 + i, Member);
        let site = db.site([(left, a), (right, b), (tail, last)]);
        views.push(db.project(site, &producer));
        if i < 2 {
            expected.extend((0..n).map(|j| Condition {
                fault: At(j),
                kind: ConditionKind::Zip([(1, a[Shape]), (2, b[Shape])].into()),
            }));
        }
        expected.push(Condition {
            fault: At(n),
            kind: ConditionKind::AnyOf(last[Member]),
        });
    }
    let group = db.and_all(&views);
    let full = db.classify(&group, &(3..n as u32 + 7).collect::<Vec<_>>());
    let partial = db.classify(&group, &[3, 4]);
    assert_eq!((full.soft, full.fault), (true, At(0)));
    assert_eq!((partial.soft, partial.fault), (false, At(n)));
    assert_eq!(expected.len(), 3 * n);
    assert_eq!(db.ordered(&group), expected);
    db.metrics()
}

#[test]
fn adjacent_formals_below_boundary() {
    let over = excess("pair together", 64, |n| paired(n, false));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn adjacent_formals_across_boundary() {
    let over = excess("pair split", 64, |n| paired(n, true));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn alternating_both_zip_slots() {
    let over = excess("pair zip", 64, both_zip_slots);
    assert!(over.is_empty(), "{over:?}");
}
