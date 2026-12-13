//! Revision 4 §2.7, step 1.2b. Synthetic symbols, uses and faults are inputs.
//! The kernel projects and classifies them. These tests end at the boundary
//! decision. Engine formation, source anchoring and rendering need their own tests.

use Facet::{Kind, Member, Shape, Type, Validity, Value};
use InputPath::{Argument, Binding, Element, Family, Root, Target};
use Issue::*;
use garns_kernel::dependence::{
    Atom, Boolean, Classification, Condition, ConditionKind, Db, Dep, Facet, Facets, Failure,
    Fault, InputPath, Operand, Path, Site,
};

#[path = "chains/d9.rs"]
mod d9;
#[path = "chains/probes.rs"]
mod probes;
#[path = "chains/siblings.rs"]
mod siblings;
#[path = "chains/zip.rs"]
mod zip;

// Distinct source symbols within each fixture. X, Y and Z are independent
// of the probing candidate's M, even if their concrete values coincide.
const M: u32 = 1;
const X: u32 = 2;
const Y: u32 = 3;
const Z: u32 = 4;
const N: u32 = 5;
const A: u32 = 6;
const B: u32 = 7;
const C: u32 = 8;

type Use = Facets<Dep>;
type Cause = Failure<Issue>;

// Symbolic sites distinguish failures with the same diagnostic kind.
// Numeric anchors identify pinned lines. All these faults allow rejection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Issue {
    MemberAt(&'static str),
    MemberInGuard { line: u32, column: usize },
    Requirement(Option<u32>),
    Constraint,
    ConstantOperandType(Option<u32>),
    ConstantRuntime,
    PackLengthMismatch,
}

impl Fault for Issue {
    fn permits_rejection(&self) -> bool {
        true
    }
}

fn roots<const K: usize>(db: &mut Db, ids: [u32; K]) -> [Path; K] {
    ids.map(|id| db.path(Root(id)))
}

fn fields(pairs: impl IntoIterator<Item = (Facet, Dep)>) -> Use {
    let mut result = Use::default();
    for (key, dep) in pairs {
        result[key] = dep;
    }
    result
}

// R1, non-pack module or constrained scalar with a fixed declared type.
fn formal(db: &mut Db, path: Path) -> Use {
    fields([Value, Member, Shape].map(|facet| (facet, db.atom(path, facet))))
}

// R19, written module head. The argument payload and the member choice
// are separate, even when both are about the same application.
fn application(payload: Dep, choice: Dep) -> Use {
    fields([
        (Value, payload),
        (Validity, payload),
        (Shape, payload),
        (Member, choice),
    ])
}

#[track_caller]
fn atoms(db: &Db, dep: Dep, expected: &[Atom]) {
    let actual = db.atoms(dep);
    assert_eq!(actual.len(), expected.len(), "{actual:?} vs {expected:?}");
    assert!(
        expected.iter().all(|atom| actual.contains(atom)),
        "{actual:?} vs {expected:?}"
    );
}

#[track_caller]
fn boundary(db: &mut Db, failure: &Cause, owned: &[u32], soft: bool, fault: Issue) {
    assert_eq!(db.classify(failure, owned), Classification { soft, fault });
}

// R14 and R18. A soft failure at an instance probe gives false. Its
// value dependence becomes the cause of the instance's requirement.
#[track_caller]
fn requirement(
    db: &mut Db,
    probe: &Cause,
    env: &[u32],
    expected: &[Atom],
    line: Option<u32>,
) -> Cause {
    boundary(db, probe, env, true, probe.conditions()[0].fault);
    let value = db.causes(probe);
    atoms(db, value, expected);
    Cause::one(Requirement(line), value)
}
