//! Step 1.2c. Measure standalone cause algebra work, including formation.
//! Both sizes must return the expected projected atoms and boundary outcomes.
use garns_kernel::dependence::{
    Boolean, ConditionKind, Db, Dep,
    Facet::{Kind, Member, Shape, Type, Validity, Value},
    Facets, Failure, Fault, InputPath, Operand, Path, Work,
};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct At(usize);

impl Fault for At {
    fn permits_rejection(&self) -> bool {
        true
    }
}

// Destructure the whole record so adding a metric requires checking its bound.
fn counters(work: Work) -> [(&'static str, u64); 5] {
    let Work {
        unions,
        node_visits,
        projection_misses,
        path_steps,
        classification_steps,
    } = work;
    [
        ("unions", unions),
        ("node_visits", node_visits),
        ("projection_misses", projection_misses),
        ("path_steps", path_steps),
        ("classification_steps", classification_steps),
    ]
}

fn excess(name: &str, n: usize, run: impl Fn(usize) -> Work) -> Vec<&'static str> {
    let a = run(n);
    let b = run(4 * n);
    println!("{name} {n} -> {}: {a:?} -> {b:?}", 4 * n);
    let mut failures = Vec::new();
    for ((metric, small), (_, large)) in counters(a).into_iter().zip(counters(b)) {
        // Every generator exercises every counter, including the control.
        assert!(small > 0 && large > 0, "{name}: missing work for {metric}");
        if 2 * u128::from(large) > 9 * u128::from(small.max(1)) {
            failures.push(metric);
        }
    }
    failures
}

const WIDTH: usize = 64;
type Binding = (Path, Facets<Dep>);

fn indexed(db: &mut Db, source: Dep, bindings: Vec<Binding>) -> Dep {
    let site = db.site(bindings);
    db.project(site, &source)
}

// Alternate between the two halves of the caller's inputs. Test both
// growing prefixes and whole sets so sharing must extend into subtrees.
fn interleaved<const PREFIXES: bool>(db: &mut Db, source: Dep, mut bindings: Vec<Binding>) -> Dep {
    let mut halves = [Dep::default(); 2];
    for (i, (_, usage)) in bindings.iter_mut().enumerate() {
        halves[i % 2] = db.union(halves[i % 2], usage[Member]);
        usage[Member] = halves[i % 2];
    }
    if !PREFIXES {
        for (i, (_, usage)) in bindings.iter_mut().enumerate() {
            usage[Member] = halves[i % 2];
        }
    }
    indexed(db, source, bindings)
}

// Deliberately quadratic R21 on this input. Each root changes at exactly
// one site. Scanning to that match visits 1 + 2 + ... + n distinct pairs.
fn scan(db: &mut Db, source: Dep, bindings: Vec<Binding>) -> Dep {
    let sites: Vec<_> = bindings.into_iter().map(|pair| db.site([pair])).collect();
    let mut result = Dep::default();
    for (path, facet) in db.atoms(source) {
        let atom = db.atom(path, facet);
        let replacement = sites
            .iter()
            .map(|&site| db.project(site, &atom))
            .find(|&mapped| mapped != atom)
            .expect("every formal has a replacement");
        result = db.union(result, replacement);
    }
    let n = sites.len() as u64;
    assert!(db.metrics().projection_misses >= n * (n + 1) / 2);
    result
}

fn wide(n: usize, project: fn(&mut Db, Dep, Vec<Binding>) -> Dep) -> Work {
    let mut db = Db::default();
    let caller = db.path(InputPath::Root(0));
    let mut inputs = Dep::default();
    let mut bindings = Vec::new();
    let mut expected = HashSet::new();
    for i in 0..n {
        let formal = db.path(InputPath::Root(i as u32 + 1));
        let argument = db.path(InputPath::Argument(caller, i));
        let atom = db.atom(formal, Member);
        inputs = db.union(inputs, atom);
        let mut usage = Facets::default();
        usage[Member] = db.atom(argument, Value);
        bindings.push((formal, usage));
        expected.insert((argument, Value));
    }
    let result = project(&mut db, inputs, bindings);
    let failure = Failure::one(At(0), result);
    let owned = db.classify(&failure, &[0]);
    assert_eq!((owned.soft, owned.fault), (true, At(0)));
    let work = db.metrics();
    let observed = db.atoms(result);
    assert_eq!(observed.len(), n);
    assert_eq!(observed.into_iter().collect::<HashSet<_>>(), expected);
    work
}

#[test]
fn wide_projection() {
    let over = excess("indexed", WIDTH, |n| wide(n, indexed));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn projection_of_two_interleaved_replacements() {
    let over = excess("interleaved", 256, |n| wide(n, interleaved::<false>));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn projection_of_interleaved_prefixes() {
    let over = excess("prefixes", 256, |n| wide(n, interleaved::<true>));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn correct_but_quadratic_projection_is_rejected() {
    let over = excess("scan", WIDTH, |n| wide(n, scan));
    assert!(over.contains(&"projection_misses"), "{over:?}");
}

// One concept forwards its formal to the next. Each site rebinds that
// single formal, leaving the entire suffix of inherited flags unchanged.
fn ambient(n: usize) -> Work {
    let mut db = Db::default();
    let last = db.path(InputPath::Root(2 * n as u32));
    let mut cause = db.atom(last, Value);
    let mut expected = HashSet::new();
    for i in (0..n).rev() {
        let symbol = (n + i) as u32;
        let flag = db.path(InputPath::Root(i as u32));
        let formal = db.path(InputPath::Root(symbol + 1));
        let actual = db.path(InputPath::Root(symbol));
        let mut binding = Facets::default();
        binding[Value] = db.atom(actual, Value);
        let site = db.site([(formal, binding)]);
        let suffix = db.project(site, &cause);
        let atom = db.atom(flag, Value);
        cause = db.union(suffix, atom);
        expected.insert((flag, Value));
        let failure = Failure::one(At(i), cause);
        let current = db.classify(&failure, &[symbol]);
        let stale = db.classify(&failure, &[symbol + 1]);
        assert_eq!((current.soft, current.fault), (true, At(i)));
        assert_eq!((stale.soft, stale.fault), (false, At(i)));
    }
    expected.insert((db.path(InputPath::Root(n as u32)), Value));
    let observed = db.atoms(cause);
    assert_eq!(observed.len(), n + 1);
    assert_eq!(observed.into_iter().collect::<HashSet<_>>(), expected);
    db.metrics()
}

#[test]
fn ambient_flags_across_distinct_sites() {
    let over = excess("ambient", 64, ambient);
    assert!(over.is_empty(), "{over:?}");
}

fn repeated(n: usize) -> Work {
    let mut db = Db::default();
    let formal = db.path(InputPath::Root(0));
    let actual = db.path(InputPath::Root(1));
    let atom = db.atom(formal, Shape);
    let zip = db.zip(At(0), (0..n as u32).map(|i| (i, atom)));
    let singles: Vec<_> = (0..n).map(|i| Failure::one(At(i), atom)).collect();
    let group = db.and_all(&singles);
    assert_eq!(group.conditions().len(), n);
    let mut binding = Facets::default();
    binding[Shape] = db.atom(actual, Shape);
    let site = db.site([(formal, binding)]);
    for original in [zip, group] {
        let copies = vec![original.clone(); n];
        assert_eq!(db.and_all(&copies), original);
        let exhausted = db.any(At(n), &copies);
        assert_eq!(exhausted, Failure::one(At(n), atom));
        let projected = db.project(site, &exhausted);
        assert_eq!(projected, Failure::one(At(n), binding[Shape]));
        let owner = db.classify(&projected, &[1]);
        assert_eq!((owner.soft, owner.fault), (true, At(n)));
    }
    db.metrics()
}

#[test]
fn many_copies_of_one_zip_or_conjunction() {
    let over = excess("repeated", 64, repeated);
    assert!(over.is_empty(), "{over:?}");
}

fn shared(n: usize) -> Work {
    let mut db = Db::default();
    let root = db.path(InputPath::Root(0));
    let mut prefix = root;
    let mut bindings = vec![(root, Facets::default())];
    let mut zip = Vec::new();
    let mut expected_zip = Vec::new();
    let mut expected_atoms = HashSet::new();
    for i in 0..n {
        prefix = db.path(InputPath::Element(prefix, 0));
        let (owner, length) = match n - i {
            1 => (3, 2),
            2 => (2, 1),
            _ => (1, 1),
        };
        let caller = db.path(InputPath::Root(owner));
        let pack = db.path(InputPath::Element(caller, i));
        let mut usage = Facets::default();
        let shape = db.atom(pack, Shape);
        let value = db.atom(pack, Value);
        usage[Shape] = db.union(shape, value);
        bindings.push((prefix, usage));
        zip.push((length, db.atom(prefix, Shape)));
        // Zip keeps shape witnesses only. Ordinary projections keep both.
        expected_zip.push((length, shape));
        expected_atoms.insert((pack, Shape));
        expected_atoms.insert((pack, Value));
    }
    // The middle n siblings share a wide cause. Only the last is closed
    // at the site. The earlier faults still carry distinct source positions.
    let mismatch = db.zip(At(0), zip);
    let cause = db.causes(&mismatch);
    let last = Failure::one(At(n + 1), db.atom(root, Member));
    let operands = [Operand::Failed(mismatch), Operand::Pending]
        .into_iter()
        .chain((1..=n).map(|i| Operand::Failed(Failure::one(At(i), cause))))
        .chain([Operand::Failed(last)]);
    let Operand::Failed(combined) = db.decisive(Boolean::And, operands) else {
        panic!("mandatory operand failure lost");
    };
    let site = db.site(bindings);
    let projected = db.project(site, &combined);
    let mut value = Facets::default();
    let facets = [Value, Kind, Type, Validity, Shape, Member];
    for facet in facets {
        value[facet] = cause;
    }
    let mapped = db.project(site, &value);

    // Owning the first n-2 shapes leaves the last two in conflict. Owning
    // only the last shape permits every condition before the closed sibling.
    let conflict = db.classify(&projected, &[1]);
    assert_eq!((conflict.soft, conflict.fault), (false, At(0)));
    let fixed = db.classify(&projected, &[3]);
    assert_eq!((fixed.soft, fixed.fault), (false, At(n + 1)));
    let work = db.metrics();

    let conditions = projected.conditions();
    assert_eq!(conditions.len(), n + 2);
    for (i, condition) in conditions.iter().enumerate() {
        assert_eq!(condition.fault, At(i));
    }
    assert_eq!(conditions[0].kind, ConditionKind::Zip(expected_zip.into()));
    assert_eq!(conditions[n + 1].kind, ConditionKind::AnyOf(Dep::default()));
    let common = mapped[Shape];
    for condition in &conditions[1..=n] {
        assert_eq!(condition.kind, ConditionKind::AnyOf(common));
    }
    for facet in facets {
        assert_eq!(mapped[facet], common);
    }
    let atoms = db.atoms(common);
    assert_eq!(atoms.len(), 2 * n);
    assert_eq!(atoms.into_iter().collect::<HashSet<_>>(), expected_atoms);
    work
}

#[test]
fn nested_paths_shared_across_facets_zip_and_mandatory_operands() {
    let over = excess("shared", 1024, shared);
    assert!(over.is_empty(), "{over:?}");
}
