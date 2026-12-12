//! Reuse a projected failure across consumers and classify it along a chain.
//! Each workload has linear input and a linear number of final conditions.
use super::{At, excess};
use garns_kernel::dependence::{
    Atom, ConditionKind, Db,
    Facet::{Member, Shape, Value},
    Facets, Failure, InputPath, Path, Work,
};

// Check the exact first-occurrence order without asking the algebra to
// construct expected unions. Reading the ordered view can itself do work.
fn check_rows(db: &mut Db, group: &Failure<At>, expected: &[(At, Atom, Option<Path>)]) {
    let rows = db.ordered(group);
    assert_eq!(rows.len(), expected.len());
    for (i, (row, &(fault, atom, list))) in rows.iter().zip(expected).enumerate() {
        assert_eq!(row.fault, fault);
        let ConditionKind::AnyOf(dep) = row.kind else {
            panic!("expected ordinary failure at position {i}");
        };
        let atoms = db.atoms(dep);
        assert_eq!(atoms.len(), 1 + usize::from(list.is_some()), "row {i}");
        assert!(atoms.contains(&atom), "missing {atom:?} at row {i}");
        if let Some(path) = list {
            assert!(atoms.contains(&(path, Shape)), "wrong shape at row {i}");
        }
    }
}

fn fanout(n: usize, indexed: bool, same_site: bool) -> Work {
    let mut db = Db::default();
    let formal = db.path(InputPath::Root(0));
    let caller = db.path(InputPath::Root(1));
    let facet = if indexed { Value } else { Member };
    let mut usage = Facets::default();
    usage[facet] = db.atom(caller, facet);
    let site = db.site([(formal, usage)]);
    let input = db.atom(formal, facet);
    let mut conditions = Vec::new();
    let mut expected = Vec::new();
    for i in 0..n {
        if indexed {
            // R7 shares the index but reads a different list for every row.
            let list = db.path(InputPath::Root(65537 + i as u32));
            let shape = db.atom(list, Shape);
            conditions.push(Failure::one(At(i + 1), db.union(input, shape)));
            expected.push((At(i + 1), (caller, Value), Some(list)));
        } else {
            conditions.push(Failure::one(At(i), input));
            expected.push((At(i), (caller, Member), None));
        }
    }
    let producer = db.and_all(&conditions);
    let mut views = Vec::new();
    for _ in 0..n {
        let target = if same_site {
            site
        } else {
            db.site([(formal, usage)])
        };
        views.push(db.project(target, &producer));
    }
    let result = db.and_all(&views);
    let owner = db.classify(&result, &[1]);
    let stale = db.classify(&result, &[0]);
    assert_eq!((owner.soft, owner.fault), (true, expected[0].0));
    assert_eq!((stale.soft, stale.fault), (false, expected[0].0));
    check_rows(&mut db, &result, &expected);
    db.metrics()
}

#[test]
fn shared_index_at_one_site() {
    let over = excess("index one site", 64, |n| fanout(n, true, true));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn shared_index_at_equivalent_sites() {
    let over = excess("index equal sites", 64, |n| fanout(n, true, false));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn changed_member_at_one_site() {
    let over = excess("member one site", 64, |n| fanout(n, false, true));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn changed_member_at_equivalent_sites() {
    let over = excess("member equal sites", 64, |n| fanout(n, false, false));
    assert!(over.is_empty(), "{over:?}");
}

// The first n conditions are shared. The last keeps its fault and shape
// but gains a distinct caller in every view, so it must occur n times.
fn sparse(n: usize) -> Work {
    let mut db = Db::default();
    let formal = db.path(InputPath::Root(0));
    let common = db.path(InputPath::Root(1));
    let base = db.atom(common, Value);
    let changing = db.atom(formal, Value);
    let mut expected = Vec::new();
    let mut conditions = Vec::new();
    for i in 1..=n {
        let list = db.path(InputPath::Root(65536 + i as u32));
        let shape = db.atom(list, Shape);
        conditions.push(Failure::one(At(i), db.union(base, shape)));
        expected.push((At(i), (common, Value), Some(list)));
    }
    let last = db.path(InputPath::Root(65536));
    let shape = db.atom(last, Shape);
    conditions.push(Failure::one(At(0), db.union(changing, shape)));
    let producer = db.and_all(&conditions);
    let mut views = Vec::new();
    for i in 2..n as u32 + 2 {
        let caller = db.path(InputPath::Root(i));
        let mut usage = Facets::default();
        usage[Value] = db.atom(caller, Value);
        let site = db.site([(formal, usage)]);
        views.push(db.project(site, &producer));
        expected.push((At(0), (caller, Value), Some(last)));
    }
    let group = db.and_all(&views);
    let owners: Vec<_> = (1..n as u32 + 2).collect();
    let owner = db.classify(&group, &owners);
    let partial = db.classify(&group, &[1]);
    assert_eq!((owner.soft, owner.fault), (true, At(1)));
    assert_eq!((partial.soft, partial.fault), (false, At(0)));
    check_rows(&mut db, &group, &expected);
    db.metrics()
}

#[test]
fn one_changing_condition_among_shared_siblings() {
    let over = excess("sparse last", 64, sparse);
    assert!(over.is_empty(), "{over:?}");
}

fn rotating(n: usize) -> Work {
    let mut db = Db::default();
    let mut original = Vec::new();
    let mut conditions = Vec::new();
    for i in 0..n {
        let formal = db.path(InputPath::Root(i as u32));
        let list = db.path(InputPath::Root(65536 + i as u32));
        let index = db.atom(formal, Value);
        let shape = db.atom(list, Shape);
        conditions.push(Failure::one(At(i), db.union(index, shape)));
        original.push((At(i), (formal, Value), Some(list)));
    }
    let producer = db.and_all(&conditions);
    let mut views = Vec::new();
    let mut mapped = Vec::new();
    for (i, &(fault, (formal, _), shape)) in original.iter().enumerate() {
        let caller = db.path(InputPath::Root((n + i) as u32));
        let mut usage = Facets::default();
        usage[Value] = db.atom(caller, Value);
        let site = db.site([(formal, usage)]);
        views.push(db.project(site, &producer));
        mapped.push((fault, (caller, Value), shape));
    }
    let group = db.and_all(&views);
    let owners: Vec<_> = (0..2 * n as u32).collect();
    let full = db.classify(&group, &owners);
    let callers = db.classify(&group, &owners[n..]);
    assert_eq!((full.soft, full.fault), (true, At(0)));
    assert_eq!((callers.soft, callers.fault), (false, At(1)));
    // View zero contributes its replacement and all other original rows.
    // View one adds original zero and replacement one. Later views each
    // contribute only the replacement at their own position.
    std::mem::swap(&mut original[0], &mut mapped[0]);
    original.extend(mapped);
    check_rows(&mut db, &group, &original);
    db.metrics()
}

#[test]
fn each_view_rebinds_a_different_condition() {
    let over = excess("sparse rotating", 64, rotating);
    assert!(over.is_empty(), "{over:?}");
}

fn boundaries(n: usize, intermediate: bool) -> Work {
    let mut db = Db::default();
    let mut formal = db.path(InputPath::Root(0));
    let mut group = Failure::one(At(0), db.atom(formal, Member));
    for i in 1..=n {
        let caller = db.path(InputPath::Root(i as u32));
        let mut usage = Facets::default();
        usage[Member] = db.atom(caller, Member);
        let site = db.site([(formal, usage)]);
        group = db.project(site, &group);
        if intermediate {
            let outside = db.classify(&group, &[(n + i) as u32]);
            assert_eq!((outside.soft, outside.fault), (false, At(0)));
        }
        formal = caller;
    }
    let owner = db.classify(&group, &[n as u32]);
    assert_eq!((owner.soft, owner.fault), (true, At(0)));
    check_rows(&mut db, &group, &[(At(0), (formal, Member), None)]);
    db.metrics()
}

#[test]
fn classify_only_at_the_last_site() {
    let over = excess("final boundary", 64, |n| boundaries(n, false));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn classify_at_every_site() {
    let over = excess("every boundary", 64, |n| boundaries(n, true));
    assert!(over.is_empty(), "{over:?}");
}
