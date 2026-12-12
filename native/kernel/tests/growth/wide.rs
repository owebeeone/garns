//! Reuse one wide inherited shape set while an index is rebound at each
//! layer. There is one distinct position per condition and only one final read.
use super::{At, excess};
use garns_kernel::dependence::{
    ConditionKind, Db, Dep,
    Facet::{Shape, Value},
    Facets, Failure, InputPath, Work,
};

fn inherited(n: usize) -> Work {
    let mut db = Db::default();
    let mut formal = db.path(InputPath::Root(0));
    let mut current = db.atom(formal, Value);
    let mut group = Failure::one(At(0), current);
    let delta = db.path(InputPath::Root(10000));
    let addend = db.atom(delta, Value);
    let mut shapes = Dep::default();
    for i in 1..=n {
        let list = db.path(InputPath::Root(65536 + i as u32));
        let dep = db.atom(list, Shape);
        shapes = db.union(shapes, dep);
    }
    for i in 1..=n {
        let caller = db.path(InputPath::Root(i as u32));
        current = db.atom(caller, Value);
        let mut usage = Facets::default();
        usage[Value] = db.union(current, addend);
        let site = db.site([(formal, usage)]);
        let earlier = db.project(site, &group);
        let sibling = Failure::one(At(i), db.union(current, shapes));
        group = db.and(&earlier, &sibling);
        formal = caller;
    }
    let owner = db.classify(&group, &[n as u32]);
    assert_eq!((owner.soft, owner.fault), (true, At(0)));
    let rows = db.ordered(&group);
    let work = db.metrics();
    assert_eq!(rows.len(), n + 1);
    let first = db.union(current, addend);
    let middle = db.union(first, shapes);
    let last = db.union(current, shapes);
    for (i, row) in rows.iter().enumerate() {
        let expected = match i {
            0 => first,
            i if i == n => last,
            _ => middle,
        };
        assert_eq!(row.fault, At(i));
        assert_eq!(row.kind, ConditionKind::AnyOf(expected));
    }
    work
}

#[test]
fn growing_group_with_one_shared_inherited_shape_set() {
    let over = excess("wide inherited", 64, inherited);
    assert!(over.is_empty(), "{over:?}");
}
