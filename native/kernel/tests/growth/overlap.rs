//! Overlapping projected views have one or two shared prefixes. Every
//! view also adds its own caller to the final condition.
use super::{At, excess};
use garns_kernel::dependence::{
    ConditionKind, Db,
    Facet::{Member, Shape, Value},
    Facets, Failure, InputPath, Work,
};

fn overlap(n: usize, indexed: bool, renames: usize) -> Work {
    let mut db = Db::default();
    let common = db.path(InputPath::Root(0));
    let last = db.path(InputPath::Root(1));
    let facet = if indexed { Value } else { Member };
    let mut conditions = Vec::new();
    let mut lists = Vec::new();
    for i in 0..=n {
        let formal = if i == n { last } else { common };
        let input = db.atom(formal, facet);
        let cause = if indexed {
            let list = db.path(InputPath::Root(65536 + i as u32));
            lists.push(list);
            let shape = db.atom(list, Shape);
            db.union(input, shape)
        } else {
            input
        };
        conditions.push(Failure::one(At(i), cause));
    }
    let producer = db.and_all(&conditions);
    let owners: Vec<_> = (2..2 + (n + renames) as u32).collect();
    let callers: Vec<_> = owners
        .iter()
        .map(|&id| db.path(InputPath::Root(id)))
        .collect();
    let mut views = Vec::new();
    for i in 0..n {
        let mut shared = Facets::default();
        shared[facet] = db.atom(callers[i % renames], facet);
        let mut varying = Facets::default();
        varying[facet] = db.atom(callers[renames + i], facet);
        let site = db.site([(common, shared), (last, varying)]);
        views.push(db.project(site, &producer));
    }
    let group = db.and_all(&views);
    let full = db.classify(&group, &owners);
    let partial = db.classify(&group, &owners[..renames]);
    assert_eq!((full.soft, full.fault), (true, At(0)));
    assert_eq!((partial.soft, partial.fault), (false, At(n)));

    // The first use of each rename contributes a complete view, including
    // its own final row. Subsequent uses contribute only their final row.
    let (prefixes, tails) = callers.split_at(renames);
    let mut expected = Vec::new();
    for (i, &tail) in tails.iter().enumerate() {
        if let Some(&prefix) = prefixes.get(i) {
            expected.extend((0..n).map(|fault| (fault, prefix)));
        }
        expected.push((n, tail));
    }
    let rows = db.ordered(&group);
    assert_eq!(rows.len(), (renames + 1) * n);
    assert_eq!(rows.len(), expected.len());
    for (pos, (row, (fault, caller))) in rows.iter().zip(expected).enumerate() {
        assert_eq!(row.fault, At(fault), "row {pos}");
        let ConditionKind::AnyOf(dep) = row.kind else {
            panic!("expected ordinary failure at row {pos}");
        };
        let atoms = db.atoms(dep);
        assert_eq!(atoms.len(), 1 + usize::from(indexed), "row {pos}");
        assert!(
            atoms.contains(&(caller, facet)),
            "wrong caller at row {pos}"
        );
        if indexed {
            assert!(
                atoms.contains(&(lists[fault], Shape)),
                "wrong list at row {pos}"
            );
        }
    }
    db.metrics()
}

#[test]
fn one_shared_member_rename() {
    let over = excess("overlap member one", 64, |n| overlap(n, false, 1));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn alternating_shared_member_renames() {
    let over = excess("overlap member alternating", 64, |n| overlap(n, false, 2));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn one_shared_index_rename() {
    let over = excess("overlap index one", 64, |n| overlap(n, true, 1));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn alternating_shared_index_renames() {
    let over = excess("overlap index alternating", 64, |n| overlap(n, true, 2));
    assert!(over.is_empty(), "{over:?}");
}
