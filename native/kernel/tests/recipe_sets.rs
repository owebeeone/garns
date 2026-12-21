use garns_kernel::dependence::{Db, Dep, Facet, InputPath};
use std::collections::HashSet;

#[test]
fn persistent_sets_share_projection_identities_and_preserve_the_input() {
    let mut db = Db::default();
    let left = db.path(InputPath::Root(u32::MAX));
    let right = db.path(InputPath::Root(0));
    let slice = db.path(InputPath::Slice(right, 4, 7));
    let element = db.path(InputPath::Element(slice, 1));
    assert_eq!(db.input(element), InputPath::Element(right, 5));
    let mut set = Dep::default();
    let mut expected = HashSet::new();
    for path in [left, right, element, slice] {
        for facet in [
            Facet::Value,
            Facet::Kind,
            Facet::Type,
            Facet::Validity,
            Facet::Shape,
            Facet::Member,
        ] {
            let atom = db.atom(path, facet);
            set = db.union(set, atom);
            assert_eq!(set, db.union(atom, set));
            expected.insert((path, facet));
        }
    }
    assert_eq!(db.set_len(set), expected.len());
    let mut cursor = db.cursor(set);
    let mut smaller = set;
    let mut seen = Vec::new();
    while let Some(pair) = db.next(&mut cursor) {
        assert!(expected.remove(&pair));
        assert!(db.contains(smaller, pair));
        smaller = db.remove(smaller, pair);
        assert!(!db.contains(smaller, pair));
        assert_eq!(smaller, db.remove(smaller, pair));
        assert_eq!(db.set_len(smaller), expected.len());
        assert!(db.contains(set, pair));
        seen.push(pair);
    }
    assert!(expected.is_empty());
    assert_eq!(seen, db.atoms(set));
    assert_eq!(smaller, Dep::default());
    let metrics = db.set_metrics();
    assert_eq!(metrics.lookups, 72);
    assert!(metrics.nodes_allocated > 0 && metrics.iteration_visits > 0);
}

#[test]
fn repeated_paths_reuse_complete_roots_without_conflating_runs() {
    for root in [0, u32::MAX] {
        let mut db = Db::default();
        let base = db.path(InputPath::Root(root));
        let first = db.path(InputPath::Element(base, 0));
        let second = db.path(InputPath::Element(base, 1));
        let start = db.metrics().node_visits;
        let single = db.atom(first, Facet::Type);
        let cold = db.metrics().node_visits - start;
        let next = db.atom(second, Facet::Type);
        let pair = db.run((first, Facet::Type), 2, false);
        assert_ne!(single, next);
        assert_ne!(single, pair);
        assert_eq!(pair, db.union(single, next));
        assert!(db.contains(pair, (second, Facet::Type)));
        assert!(!db.contains(single, (second, Facet::Type)));
        assert_ne!(single, db.atom(first, Facet::Value));
        assert_eq!(db.run((first, Facet::Type), 0, false), Dep::default());

        let before = db.metrics().node_visits;
        assert_eq!(single, db.atom(first, Facet::Type));
        assert_eq!(pair, db.run((first, Facet::Type), 2, false));
        assert_eq!(next, db.atom(second, Facet::Type));
        let warm = db.metrics().node_visits - before;
        assert!(warm > 0 && warm < cold, "cold {cold}, three hits {warm}");
    }
}
