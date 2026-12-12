//! Step 1.2c. Measure standalone cause algebra work, including formation.
//! Both sizes must return the expected projected atoms and boundary outcomes.
use garns_kernel::dependence::{
    Boolean, ConditionKind, Db, Dep, Facet,
    Facet::{Kind, Member, Shape, Type, Validity, Value},
    Facets, Failure, Fault, InputPath, Operand, Path, Site, Work,
};
use std::collections::HashSet;

#[path = "growth/overlap.rs"]
mod overlap;
#[path = "growth/paired.rs"]
mod paired;
#[path = "growth/reuse.rs"]
mod reuse;
#[path = "growth/wide.rs"]
mod wide;
#[path = "growth/zip.rs"]
mod zip;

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
        matcher_steps,
        ordering_pairs,
        environment_steps,
        bindings,
        pack_elements,
        instances,
        frames,
    } = work;
    // Standalone algebra performs no term, matching or binding work.
    assert_eq!(
        [
            matcher_steps,
            ordering_pairs,
            environment_steps,
            bindings,
            pack_elements,
            instances,
            frames
        ],
        [0; 7]
    );
    [
        ("unions", unions),
        ("node_visits", node_visits),
        ("projection_misses", projection_misses),
        ("path_steps", path_steps),
        ("classification_steps", classification_steps),
    ]
}

fn excess(name: &str, n: usize, run: impl Fn(usize) -> Work) -> Vec<&'static str> {
    measured(name, n, run, &[])
}

fn measured(
    name: &str,
    n: usize,
    run: impl Fn(usize) -> Work,
    can_be_zero: &[&str],
) -> Vec<&'static str> {
    let a = run(n);
    let b = run(4 * n);
    println!("{name} {n} -> {}: {a:?} -> {b:?}", 4 * n);
    let mut failures = Vec::new();
    for ((metric, small), (_, large)) in counters(a).into_iter().zip(counters(b)) {
        // An unchanged use can avoid substitution. The bound still checks
        // every counter, including a zero at either size.
        if !can_be_zero.contains(&metric) {
            assert!(small > 0 && large > 0, "{name}: missing work for {metric}");
        }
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rebind {
    First,
    All,
    Pairs,
}

const AMBIENT: u32 = 9999;

fn next_site(db: &mut Db, i: usize, facet: Facet, extra: Option<Path>) -> (Site, Dep) {
    let previous = db.path(InputPath::Root(i as u32 - 1));
    let next = db.path(InputPath::Root(i as u32));
    let mut binding = Facets::default();
    binding[facet] = db.atom(next, facet);
    let paths = [previous].into_iter().chain(extra);
    (db.site(paths.map(|path| (path, binding))), binding[facet])
}

// Carry a conjunction through n distinct calls. The formal changes at
// each site. Siblings either keep their ambient cause or follow the formal.
fn forwarded(n: usize, growing: bool, rebind: Rebind) -> Work {
    let mut db = Db::default();
    let other = db.path(InputPath::Root(AMBIENT));
    let ambient = db.atom(other, Member);
    let sibling = |formal| {
        if rebind == Rebind::First {
            ambient
        } else {
            formal
        }
    };
    let first = db.path(InputPath::Root(0));
    let mut current = db.atom(first, Member);
    let mut group = Failure::one(At(0), current);
    if !growing {
        let mut inputs = vec![group];
        inputs.extend((1..=n).map(|i| Failure::one(At(i), sibling(current))));
        if rebind == Rebind::Pairs {
            inputs.extend((0..=n).map(|i| Failure::one(At(i), ambient)));
        }
        group = db.and_all(&inputs);
    }
    let mut paired = (rebind == Rebind::Pairs).then_some(other);
    for i in 1..=n {
        let (site, next) = next_site(&mut db, i, Member, paired.take());
        current = next;
        group = db.project(site, &group);
        if growing {
            group = db.and(&group, &Failure::one(At(i), sibling(current)));
        }
    }
    let full = db.classify(&group, &[n as u32, AMBIENT]);
    assert_eq!((full.soft, full.fault), (true, At(0)));
    let local = db.classify(&group, &[n as u32]);
    let local_result = if rebind == Rebind::First {
        (false, At(1))
    } else {
        (true, At(0))
    };
    assert_eq!((local.soft, local.fault), local_result);
    let stale = db.classify(&group, &[n as u32 - 1, AMBIENT]);
    assert_eq!((stale.soft, stale.fault), (false, At(0)));

    let check = |db: &mut Db, result: &Failure<At>, copies| {
        let conditions = db.ordered(result);
        assert_eq!(conditions.len(), copies * (n + 1));
        for (index, condition) in conditions.iter().enumerate() {
            let position = index % (n + 1);
            let cause = if position == 0 {
                current
            } else {
                sibling(current)
            };
            assert_eq!(condition.fault, At(position));
            assert_eq!(condition.kind, ConditionKind::AnyOf(cause));
        }
    };
    if rebind == Rebind::Pairs {
        // Projection can make two conditions equal. Only a later conjunction
        // drops exact duplicates, keeping the first authored occurrence.
        check(&mut db, &group, 2);
        group = db.and(&group, &Failure::one(At(0), current));
    }
    check(&mut db, &group, 1);
    db.metrics()
}

#[test]
fn preformed_group_across_distinct_sites() {
    let over = excess("preformed", 256, |n| forwarded(n, false, Rebind::First));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn growing_group_across_distinct_sites() {
    let over = excess("growing", 256, |n| forwarded(n, true, Rebind::First));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn preformed_group_rebinding_every_condition() {
    let over = excess("preformed all", 256, |n| forwarded(n, false, Rebind::All));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn growing_group_rebinding_every_condition() {
    let over = excess("growing all", 256, |n| forwarded(n, true, Rebind::All));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn projection_merges_causes_without_dropping_conditions() {
    let over = excess("equal pairs", 256, |n| forwarded(n, false, Rebind::Pairs));
    assert!(over.is_empty(), "{over:?}");
}

// The same chain carries a single wide Zip. Its n inherited shape
// witnesses stay distinct and only the final entry changes at each site.
fn forwarded_zip(n: usize) -> Work {
    let mut db = Db::default();
    let ambient = db.path(InputPath::Root(AMBIENT));
    let first = db.path(InputPath::Root(0));
    let mut facts = Vec::new();
    for i in 0..n {
        let pack = db.path(InputPath::Element(ambient, i));
        facts.push((1, db.atom(pack, Shape)));
    }
    let mut current = db.atom(first, Shape);
    let mut zip = db.zip(At(0), facts.iter().copied().chain([(2, current)]));
    for i in 1..=n {
        let (site, next) = next_site(&mut db, i, Shape, None);
        current = next;
        zip = db.project(site, &zip);
    }
    let local = db.classify(&zip, &[n as u32]);
    let stale = db.classify(&zip, &[n as u32 - 1]);
    assert_eq!((local.soft, local.fault), (true, At(0)));
    assert_eq!((stale.soft, stale.fault), (false, At(0)));
    facts.push((2, current));
    let conditions = db.ordered(&zip);
    assert_eq!(conditions.len(), 1);
    assert_eq!(conditions[0].fault, At(0));
    assert_eq!(conditions[0].kind, ConditionKind::Zip(facts.into()));
    db.metrics()
}

#[test]
fn wide_zip_across_distinct_sites() {
    let over = excess("forwarded zip", 64, forwarded_zip);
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
    assert_eq!(db.ordered(&group).len(), n);
    let mut binding = Facets::default();
    binding[Shape] = db.atom(actual, Shape);
    let site = db.site([(formal, binding)]);
    for original in [zip, group] {
        let copies = vec![original.clone(); n];
        let conjunction = db.and_all(&copies);
        assert_eq!(db.ordered(&conjunction), db.ordered(&original));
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
    let conditions = db.ordered(&projected);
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
    db.metrics()
}

#[test]
fn nested_paths_shared_across_facets_zip_and_mandatory_operands() {
    let over = excess("shared", 1024, shared);
    assert!(over.is_empty(), "{over:?}");
}

// A single forwarded root changes at each layer. Each new sibling depends
// on two ambient roots with no common leading bit. Neither gets rebound.
fn split_roots(n: usize) -> Work {
    let mut db = Db::default();
    let first = db.path(InputPath::Root(0));
    let mut condition = db.atom(first, Member);
    let mut group = Failure::one(At(0), condition);
    let mut owners = vec![n as u32];
    let mut siblings = Vec::new();
    for i in 1..=n {
        let left = 0x0080_0000 | i as u32;
        let right = u32::MAX - i as u32;
        let [a, b] = [left, right].map(|root| {
            let path = db.path(InputPath::Root(root));
            db.atom(path, Member)
        });
        owners.push(left);
        siblings.push(db.union(a, b));
    }
    for (i, &dep) in siblings.iter().enumerate() {
        let (site, next) = next_site(&mut db, i + 1, Member, None);
        condition = next;
        let forwarded = db.project(site, &group);
        group = db.and(&forwarded, &Failure::one(At(i + 1), dep));
    }
    let all = db.classify(&group, &owners);
    assert_eq!((all.soft, all.fault), (true, At(0)));
    let local = db.classify(&group, &[n as u32]);
    assert_eq!((local.soft, local.fault), (false, At(1)));
    let observed = db.ordered(&group);
    assert_eq!(observed.len(), n + 1);
    for (index, dep) in std::iter::once(condition).chain(siblings).enumerate() {
        assert_eq!(observed[index].fault, At(index));
        assert_eq!(observed[index].kind, ConditionKind::AnyOf(dep));
    }
    db.metrics()
}

#[test]
fn growing_group_with_two_distant_ambient_roots_per_sibling() {
    let over = excess("split", 64, split_roots);
    assert!(over.is_empty(), "{over:?}");
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fanout {
    EmptySite,
    UnrelatedSites,
    IdentityPerInput,
}

// One producer, n consumers, then one conjunction. Each view has the same
// ordered conditions even when a different input is explicitly rebound.
fn unchanged(n: usize, mode: Fanout) -> Work {
    let mut db = Db::default();
    let owners = if mode == Fanout::IdentityPerInput {
        (0..n as u32).collect::<Vec<_>>()
    } else {
        vec![AMBIENT]
    };
    let inputs: Vec<_> = owners
        .iter()
        .map(|&symbol| {
            let path = db.path(InputPath::Root(symbol));
            (path, db.atom(path, Member))
        })
        .collect();
    let slots = inputs.iter().copied().cycle().take(n);
    let singles: Vec<_> = slots
        .clone()
        .enumerate()
        .map(|(i, (_, atom))| Failure::one(At(i), atom))
        .collect();
    let producer = db.and_all(&singles);
    let empty = db.site([]);
    let mut views = Vec::new();
    for (i, (path, atom)) in slots.clone().enumerate() {
        let site = match mode {
            Fanout::EmptySite => empty,
            Fanout::UnrelatedSites => {
                let path = db.path(InputPath::Root(i as u32));
                db.site([(path, Facets::default())])
            }
            Fanout::IdentityPerInput => {
                let mut binding = Facets::default();
                binding[Member] = atom;
                db.site([(path, binding)])
            }
        };
        views.push(db.project(site, &producer));
    }
    let result = db.and_all(&views);
    let owner = db.classify(&result, &owners);
    assert_eq!((owner.soft, owner.fault), (true, At(0)));
    let rows = db.ordered(&result);
    assert_eq!(rows.len(), n);
    for (i, (row, (_, atom))) in rows.iter().zip(slots).enumerate() {
        assert_eq!(row.fault, At(i));
        assert_eq!(row.kind, ConditionKind::AnyOf(atom));
    }
    db.metrics()
}

fn check_unchanged(name: &str, mode: Fanout) {
    let over = measured(
        name,
        64,
        |n| unchanged(n, mode),
        &["unions", "projection_misses"],
    );
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn unchanged_views_at_one_empty_site() {
    check_unchanged("empty site", Fanout::EmptySite);
}

#[test]
fn unchanged_views_at_distinct_unrelated_sites() {
    check_unchanged("unrelated sites", Fanout::UnrelatedSites);
}

#[test]
fn unchanged_views_explicitly_rebinding_each_input_to_itself() {
    check_unchanged("identity per input", Fanout::IdentityPerInput);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SharedInput {
    Index,
    Member,
    Identity,
}

// R7 reads both the index Value and the list Shape. Every site forwards
// one shared index, and each mandatory failure reads a different shape.
// Also exercise Member witnesses on distinct elements of one ambient pack.
fn combined_inputs(n: usize, mode: SharedInput) -> Work {
    let mut db = Db::default();
    let mut formal = db.path(InputPath::Root(0));
    let facet = if mode == SharedInput::Index {
        Value
    } else {
        Member
    };
    let mut first = db.atom(formal, facet);
    let mut inherited = vec![None];
    if mode == SharedInput::Index {
        let list = db.path(InputPath::Root(65536));
        let shape = db.atom(list, Shape);
        first = db.union(first, shape);
        inherited[0] = Some((list, Shape));
    }
    let mut group = Failure::one(At(0), first);
    let mut symbol = 0;
    for i in 1..=n {
        if mode != SharedInput::Identity {
            symbol = i as u32;
        }
        let caller = db.path(InputPath::Root(symbol));
        let mut usage = Facets::default();
        usage[facet] = db.atom(caller, facet);
        let site = db.site([(formal, usage)]);
        let forwarded = db.project(site, &group);
        let extra = if mode == SharedInput::Index {
            (db.path(InputPath::Root(65536 + i as u32)), Shape)
        } else {
            let pack = db.path(InputPath::Root(AMBIENT));
            (db.path(InputPath::Element(pack, i)), Member)
        };
        inherited.push(Some(extra));
        let ambient = db.atom(extra.0, extra.1);
        let cause = db.union(usage[facet], ambient);
        group = db.and(&forwarded, &Failure::one(At(i), cause));
        formal = caller;
    }
    let owner = db.classify(&group, &[symbol]);
    assert_eq!((owner.soft, owner.fault), (true, At(0)));
    let rows = db.ordered(&group);
    assert_eq!(rows.len(), n + 1);
    for (i, (row, extra)) in rows.iter().zip(inherited).enumerate() {
        assert_eq!(row.fault, At(i));
        let ConditionKind::AnyOf(dep) = row.kind else {
            panic!("expected an ordinary condition at {i}");
        };
        let atoms = db.atoms(dep);
        assert_eq!(atoms.len(), 1 + usize::from(extra.is_some()));
        assert!(atoms.contains(&(formal, facet)));
        if let Some(atom) = extra {
            assert!(atoms.contains(&atom), "missing ambient witness at {i}");
        }
    }
    db.metrics()
}

#[test]
fn moving_index_with_distinct_ambient_shapes() {
    let over = excess("R7", 64, |n| combined_inputs(n, SharedInput::Index));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn moving_member_with_distinct_ambient_elements() {
    let over = excess("mixed members", 64, |n| {
        combined_inputs(n, SharedInput::Member)
    });
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn identity_member_with_distinct_ambient_elements() {
    let over = measured(
        "identity member",
        64,
        |n| combined_inputs(n, SharedInput::Identity),
        &["projection_misses"],
    );
    assert!(over.is_empty(), "{over:?}");
}

// At site i the old index reads two values. The new sibling reads only
// the caller's index and its own shape. Later sites forward both failures.
fn multi_value(n: usize, distinct: bool) -> Work {
    let mut db = Db::default();
    let mut formal = db.path(InputPath::Root(0));
    let mut group = Failure::one(At(0), db.atom(formal, Value));
    let mut uses = Vec::new();
    for i in 1..=n {
        let caller = db.path(InputPath::Root(i as u32));
        let symbol = if distinct { 10000 + i as u32 } else { 10000 };
        let parameter = db.path(InputPath::Root(symbol));
        let other = db.atom(parameter, Value);
        let index = db.atom(caller, Value);
        let mut binding = Facets::default();
        binding[Value] = db.union(index, other);
        let site = db.site([(formal, binding)]);
        let projected = db.project(site, &group);
        let list = db.path(InputPath::Root(65536 + i as u32));
        let shape = db.atom(list, Shape);
        let sibling = Failure::one(At(i), db.union(index, shape));
        group = db.and(&projected, &sibling);
        uses.push((parameter, list));
        formal = caller;
    }
    let rows = db.ordered(&group);
    assert_eq!(rows.len(), n + 1);
    let owner = db.classify(&group, &[n as u32]);
    assert_eq!((owner.soft, owner.fault), (true, At(0)));
    let work = db.metrics();

    // Observe each answer independently. Sibling i must see exactly the
    // parameters of sites i+1 through n, with repeated parameters collapsed.
    let mut expected = HashSet::from([(formal, Value)]);
    for (i, row) in rows.iter().enumerate().rev() {
        if i > 0 {
            expected.insert((uses[i - 1].1, Shape));
        }
        assert_eq!(row.fault, At(i));
        let ConditionKind::AnyOf(dep) = row.kind else {
            panic!("expected an ordinary condition at {i}");
        };
        let atoms = db.atoms(dep);
        assert_eq!(atoms.len(), expected.len(), "condition {i}");
        assert_eq!(
            atoms.into_iter().collect::<HashSet<_>>(),
            expected,
            "condition {i}"
        );
        if i > 0 {
            let (parameter, list) = uses[i - 1];
            expected.remove(&(list, Shape));
            expected.insert((parameter, Value));
        }
    }
    work
}

#[test]
fn multi_value_index_reuses_one_parameter() {
    let over = excess("fixed parameter", 64, |n| multi_value(n, false));
    assert!(over.is_empty(), "{over:?}");
}

#[test]
fn multi_value_index_accumulates_distinct_parameters() {
    let over = excess("distinct parameters", 64, |n| multi_value(n, true));
    assert!(over.is_empty(), "{over:?}");
}
