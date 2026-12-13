// Independent check of a proposed optimization against the existing R21 API.
use garns_kernel::{
    Facet::Validity,
    InputPath::{Root, Slice},
    dependence::{Db, Dep, Facets, Failure, Fault},
};
#[derive(Clone, Eq, PartialEq, Hash)]
struct Probe;
impl Fault for Probe {
    fn permits_rejection(&self) -> bool {
        true
    }
}
fn main() {
    let db = &mut Db::default();
    let f = db.path(Root(1));
    let tail = db.path(Slice(f, 1, 4));
    let g = db.path(Root(2));
    let all = db.atom(f, Validity);
    let suffix = db.atom(tail, Validity);
    let combined = db.union(all, suffix);
    let mut observed = Facets::<Dep>::default();
    observed[Validity] = db.atom(g, Validity);
    let site = db.site([(f, Facets::default()), (tail, observed)]);
    let before = db.project(site, &combined);
    let after = db.project(site, &all);
    assert_eq!(before, observed[Validity]);
    assert_eq!(after, Dep::default());
    assert!(db.classify(&Failure::one(Probe, before), &[2]).soft);
    assert!(!db.classify(&Failure::one(Probe, after), &[2]).soft);
    let ambient = db.site([]);
    let unchanged = db.project(ambient, &combined);
    assert_eq!(db.set_len(unchanged), 2);
}
