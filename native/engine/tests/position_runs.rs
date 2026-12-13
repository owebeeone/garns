use garns_kernel::dependence::Facet::{Kind, Shape, Type, Validity, Value};
use garns_kernel::dependence::InputPath::{Argument, Element, Family, Root, Slice};
use garns_kernel::dependence::{Db, Dep, Facets, Failure, Fault};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Issue;
impl Fault for Issue {
    fn permits_rejection(&self) -> bool {
        true
    }
}

#[test]
fn overlapping_runs_equal_the_concrete_set_in_either_order() {
    let mut db = Db::default();
    let root = db.path(Root(0));
    for column in 0..6 {
        let row = |db: &mut Db, i| {
            let p = db.path(Element(root, i));
            let a = db.path(Argument(p, 0));
            let b = db.path(Argument(a, 0));
            [
                (p, Kind),
                (p, Type),
                (db.path(Slice(root, 2 * i, 24)), Validity),
                (db.path(Family(b)), Value),
                (a, Value),
                (b, Kind),
            ][column]
        };
        let first = row(&mut db, 3);
        let left = db.run(first, 5, false);
        let middle = row(&mut db, 6);
        let right = db.run(middle, 4, false);
        let full = db.union(left, right);
        assert_eq!(full, db.union(right, left));
        assert_eq!(db.runs(full), [(first, 7, false)]);
        let mut expected = HashSet::new();
        let mut concrete = Dep::default();
        for i in (3..10).rev() {
            let (p, f) = row(&mut db, i);
            expected.insert((p, f));
            let single = db.atom(p, f);
            concrete = db.union(concrete, single);
        }
        assert_eq!(full, concrete);
        assert_eq!(db.set_len(full), expected.len());
        let mut cursor = db.cursor(full);
        while let Some(atom) = db.next(&mut cursor) {
            assert!(expected.remove(&atom));
            assert!(db.contains(full, atom));
        }
        assert!(expected.is_empty());
        let hole = db.remove(full, middle);
        assert!(!db.contains(hole, middle));
        assert_eq!(db.set_len(hole), 6);
        let single = db.atom(middle.0, middle.1);
        assert_eq!(db.union(hole, single), full);
    }
}

#[test]
fn only_the_second_position_supplies_an_owned_cause_and_zip_filters_it() {
    let mut db = Db::default();
    let [input, caller, ambient] = [1, 2, 3].map(|i| db.path(Root(i)));
    for constructor in [false, true] {
        let position = |db: &mut Db, i| {
            if constructor {
                let p = db.path(Element(input, i));
                let a = db.path(Argument(p, 0));
                (db.path(Family(a)), Value)
            } else {
                (db.path(Slice(input, 2 * i, 10)), Validity)
            }
        };
        let start = position(&mut db, 1);
        let rest = db.run(start, 3, false);
        let fixed = db.atom(ambient, Shape);
        let first = db.path(Element(caller, 0));
        let owned = db.run((first, Type), 3, false);
        let mixed = db.union(owned, fixed);
        let mut uses = Facets::default();
        uses[Shape] = mixed;
        let mut rows = vec![(input, uses)];
        for i in 1..4 {
            let mut fields = Facets::default();
            if i == 2 {
                fields[start.1] = owned;
            }
            rows.push((position(&mut db, i).0, fields));
        }
        let site = db.site(rows);
        let original = db.union(rest, fixed);
        let ordinary = Failure::one(Issue, original);
        let shape = db.atom(input, Shape);
        let empty = Dep::default();
        let zip = db.zip(Issue, [(1, shape), (2, empty)]);
        let both = db.and(&ordinary, &zip);
        let deferred = db.project(site, &both);
        assert_eq!(db.project(site, &original), mixed);
        let projected = db.project(site, &ordinary);
        assert!(db.classify(&projected, &[2]).soft);
        assert_eq!(projected, Failure::one(Issue, mixed));
        let filtered = db.zip(Issue, [(1, fixed), (2, empty)]);
        assert_eq!(deferred, db.and(&projected, &filtered));
        assert!(!db.classify(&deferred, &[2]).soft);
        assert!(db.classify(&deferred, &[3]).soft);
    }
}
#[test]
fn crossing_slice_runs_and_holes_match_explicit_coordinates() {
    let mut seed = 0x5eed_1234_u32;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as usize % n
    };
    for _ in 0..48 {
        let mut db = Db::default();
        let root = db.path(Root(1));
        let mut expected = Vec::new();
        let mut full = Dep::default();
        // Include equal starts with different ends, a crossing, and even and odd starts.
        let mut spans = vec![(0, 24, 5, true), (0, 26, 5, false), (1, 24, 3, true)];
        spans.extend((0..5).map(|_| (pick(9), 24 + pick(5), 1 + pick(6), pick(2) == 1)));
        for (start, end, n, rise) in spans {
            let first = db.path(Slice(root, start, end));
            let run = db.run((first, Validity), n, rise);
            full = db.union(full, run);
            for i in 0..n {
                let path = db.path(Slice(root, start + 2 * i, end + i * usize::from(rise)));
                if !expected.contains(&path) {
                    expected.push(path);
                }
            }
        }
        for _ in 0..4 {
            let mut concrete = Dep::default();
            for &path in expected.iter().rev() {
                let atom = db.atom(path, Validity);
                concrete = db.union(concrete, atom);
            }
            assert_eq!(full, concrete);
            assert_eq!(db.set_len(full), expected.len());
            let mut remaining: HashSet<_> = expected.iter().map(|&p| (p, Validity)).collect();
            let mut cursor = db.cursor(full);
            while let Some(atom) = db.next(&mut cursor) {
                assert!(remaining.remove(&atom));
                assert!(db.contains(full, atom));
            }
            assert!(remaining.is_empty());
            let hole = (expected.swap_remove(pick(expected.len())), Validity);
            full = db.remove(full, hole);
            assert!(!db.contains(full, hole));
        }
    }
}
