//! Grow a conjunction across distinct sites. Every condition shares one
//! moving shape and reads its own inherited shape, starting with a Zip.
use super::{At, excess};
use garns_kernel::dependence::{ConditionKind, Db, Facet::Shape, Facets, Failure, InputPath, Work};

fn growing(n: usize, all_zip: bool) -> Work {
    let mut db = Db::default();
    let mut formal = db.path(InputPath::Root(0));
    let mut moving = db.atom(formal, Shape);
    let first = db.path(InputPath::Root(65536));
    let fixed = db.atom(first, Shape);
    let mut inherited = vec![(first, fixed)];
    let mut group = db.zip(At(0), [(1, moving), (2, fixed)]);
    for i in 1..=n {
        let caller = db.path(InputPath::Root(i as u32));
        moving = db.atom(caller, Shape);
        let mut usage = Facets::default();
        usage[Shape] = moving;
        let site = db.site([(formal, usage)]);
        let forwarded = db.project(site, &group);
        let path = db.path(InputPath::Root(65536 + i as u32));
        let local = db.atom(path, Shape);
        inherited.push((path, local));
        let sibling = if all_zip {
            db.zip(At(i), [(1, moving), (2, local)])
        } else {
            Failure::one(At(i), db.union(moving, local))
        };
        group = db.and(&forwarded, &sibling);
        formal = caller;
    }

    let owner = db.classify(&group, &[n as u32]);
    let closed = db.classify(&group, &[]);
    assert_eq!((owner.soft, owner.fault), (true, At(0)));
    assert_eq!((closed.soft, closed.fault), (false, At(0)));
    let rows = db.ordered(&group);
    assert_eq!(rows.len(), n + 1);
    for (i, (row, (path, local))) in rows.iter().zip(inherited).enumerate() {
        assert_eq!(row.fault, At(i));
        if i == 0 || all_zip {
            let expected = [(1, moving), (2, local)];
            assert_eq!(
                row.kind,
                ConditionKind::Zip(expected.into()),
                "condition {i}"
            );
        } else {
            let ConditionKind::AnyOf(dep) = row.kind else {
                panic!("expected an ordinary condition at {i}");
            };
            let atoms = db.atoms(dep);
            assert_eq!(atoms.len(), 2);
            assert!(atoms.contains(&(formal, Shape)));
            assert!(atoms.contains(&(path, Shape)));
        }
    }
    db.metrics()
}

#[test]
fn zip_followed_by_ordinary_shape_conditions() {
    let over = excess("mixed zip", 64, |n| growing(n, false));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn distinct_zips_sharing_one_moving_shape() {
    let over = excess("all zip", 64, |n| growing(n, true));
    assert!(over.is_empty(), "{over:?}");
}
