//! Indexed environment lookup (continuation Stage 4, ledger row P3-002, convergence
//! review F2). The index must answer exactly as the parent walk it replaced, and first
//! lookups of distinct earlier bindings must stay within plan R2: a fourfold increase
//! grows work and retained state at most 4.5 times and coarse time at most 6 times.
mod support;

use garns_resolver::declarations::model::{Id, SymbolId};
use garns_resolver::templates::uses::*;
use garns_resolver::templates::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;
use support::{program, resolve};

/// Tests in this binary run one at a time, so no clock measures another test's work.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn symbol(index: usize) -> SymbolId {
    SymbolId::from_index(index)
}

/// A deterministic generator for systematic environment shapes.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % bound as u64) as usize
    }
}

/// The semantic lookup the index replaced: walk parent layers, caching each one.
#[derive(Default)]
struct SemanticWalk(HashMap<(EnvironmentId, SymbolId), Option<TermId>>);

impl SemanticWalk {
    fn binding(
        &mut self,
        store: &Store,
        environment: EnvironmentId,
        symbol: SymbolId,
    ) -> Option<TermId> {
        let mut current = environment;
        let mut traversed = Vec::new();
        let result = loop {
            if let Some(&cached) = self.0.get(&(current, symbol)) {
                break cached;
            }
            traversed.push(current);
            let local = store.bindings(current);
            if let Ok(index) = local.binary_search_by_key(&symbol, |&(key, _)| key) {
                break Some(local[index].1);
            }
            let Some(parent) = store.parent_environment(current) else {
                break None;
            };
            current = parent;
        };
        for environment in traversed {
            self.0.insert((environment, symbol), result);
        }
        result
    }
}

/// The causal lookup the index replaced: walk parent layers, then decorate the found
/// argument with each traversed layer's decoration, caching each layer's answer.
#[derive(Default)]
struct CausalWalk(HashMap<(UseEnvironmentId, SymbolId), Option<UseId>>);

impl CausalWalk {
    fn binding(
        &mut self,
        uses: &mut Uses,
        environment: UseEnvironmentId,
        symbol: SymbolId,
    ) -> Option<UseId> {
        let mut current = environment;
        let mut path = Vec::new();
        let mut answer = loop {
            if let Some(&answer) = self.0.get(&(current, symbol)) {
                break answer;
            }
            path.push(current);
            let local = uses.local_bindings(current);
            if let Ok(index) = local.binary_search_by_key(&symbol, |&(key, _)| key) {
                break Some(local[index].1);
            }
            let Some(parent) = uses.parent_environment(current) else {
                break None;
            };
            current = parent;
        };
        for environment in path.into_iter().rev() {
            let decoration = uses.decoration(environment);
            answer = answer.map(|argument| uses.decorate_argument(argument, decoration));
            self.0.insert((environment, symbol), answer);
        }
        answer
    }
}

const SYMBOLS: usize = 6;
/// Symbols at or above `SYMBOLS` are never bound: every lookup of one is absent.
const QUERIED: usize = SYMBOLS + 2;

fn layer<T: Copy>(random: &mut Lcg, values: &[T]) -> Vec<(SymbolId, T)> {
    let first = random.below(SYMBOLS);
    let mut bindings = vec![(symbol(first), values[random.below(values.len())])];
    if random.below(3) == 0 {
        let second = (first + 1 + random.below(SYMBOLS - 1)) % SYMBOLS;
        bindings.push((symbol(second), values[random.below(values.len())]));
    }
    bindings
}

/// Mostly a recent layer, so prefixes grow; sometimes an older one, so layers branch.
fn parent<T: Copy>(random: &mut Lcg, layers: &[T]) -> T {
    if random.below(5) == 0 {
        layers[random.below(layers.len())]
    } else {
        layers[layers.len() - 1 - random.below(layers.len().min(4))]
    }
}

#[test]
fn semantic_lookup_matches_the_parent_walk_on_systematic_chains() {
    let _serial = serial();
    for seed in 0..300 {
        let mut random = Lcg(seed);
        let mut store = Store::new(4096).unwrap();
        let mut walk = SemanticWalk::default();
        let terms: Vec<TermId> = (0..12)
            .map(|index| {
                store.intern(Term::Nominal {
                    symbol: symbol(100 + index),
                    category: Category::Type,
                })
            })
            .collect();
        let mut environments = vec![store.empty_environment()];
        for _ in 0..60 {
            let parent = parent(&mut random, &environments);
            let environment = match random.below(8) {
                0 => store.owned_environment(parent, symbol(50), Vec::new()),
                1 => {
                    let bindings = layer(&mut random, &terms);
                    store.owned_environment(parent, symbol(51), bindings)
                }
                2 => store.environment(layer(&mut random, &terms)),
                _ => {
                    let bindings = layer(&mut random, &terms);
                    store.extend_environment(parent, bindings)
                }
            };
            environments.push(environment);
            for _ in 0..2 {
                let environment = environments[random.below(environments.len())];
                for index in 0..QUERIED {
                    assert_eq!(
                        store.binding(environment, symbol(index)),
                        walk.binding(&store, environment, symbol(index)),
                        "seed {seed}"
                    );
                }
            }
        }
        for &environment in &environments {
            for index in 0..QUERIED {
                assert_eq!(
                    store.binding(environment, symbol(index)),
                    walk.binding(&store, environment, symbol(index)),
                    "seed {seed}"
                );
            }
        }
    }
}

/// Builds the same systematic use environments in a fresh `Uses` and records every
/// lookup's argument and evidence, through the index or through the replaced walk.
fn causal_lookups(seed: u64, indexed: bool) -> Vec<Option<(UseId, EvidenceId)>> {
    let mut random = Lcg(seed);
    let mut store = Store::new(4096).unwrap();
    let term = store.intern(Term::Nominal {
        symbol: symbol(100),
        category: Category::Module,
    });
    let mut uses = Uses::default();
    let mut walk = CausalWalk::default();
    let site = uses.site(Site {
        file: "/p/synthetic.garns".to_owned(),
        line: 1,
        column: 1,
    });
    let mut scopes = Substitution::default();
    let evidence: Vec<EvidenceId> = (0..6)
        .map(|_| {
            let token = scopes.interface().1;
            uses.token(token)
        })
        .collect();
    let mut arguments: Vec<UseId> = evidence
        .iter()
        .map(|&evidence| uses.argument(term, site, evidence))
        .collect();
    let closed = uses.closed();
    arguments.push(uses.argument(term, site, closed));
    let mut environments = vec![uses.empty_environment()];
    let mut answers = Vec::new();
    for _ in 0..60 {
        let parent = parent(&mut random, &environments);
        match random.below(6) {
            0 => {
                let decoration = evidence[random.below(evidence.len())];
                environments.push(uses.decorate_environment(parent, decoration));
            }
            1 => {
                // A decorated argument's environment adds a decorated and a fallback layer.
                let base = uses.get(arguments[random.below(arguments.len())]);
                let inner = uses.derived(ArgumentUse {
                    environment: parent,
                    ..base
                });
                let decoration = evidence[random.below(evidence.len())];
                let decorated = uses.decorate_argument(inner, decoration);
                environments.push(uses.get(decorated).environment);
                arguments.push(decorated);
            }
            _ => {
                let bindings = layer(&mut random, &arguments);
                environments.push(uses.extend_environment(parent, bindings));
            }
        }
        for _ in 0..2 {
            let environment = environments[random.below(environments.len())];
            for index in 0..QUERIED {
                let answer = if indexed {
                    uses.binding(environment, symbol(index))
                } else {
                    walk.binding(&mut uses, environment, symbol(index))
                };
                if let Some(answer) = answer
                    && random.below(4) == 0
                {
                    arguments.push(answer);
                }
                answers.push(answer.map(|answer| (answer, uses.get(answer).evidence)));
            }
        }
    }
    for &environment in &environments {
        for index in 0..QUERIED {
            let answer = if indexed {
                uses.binding(environment, symbol(index))
            } else {
                walk.binding(&mut uses, environment, symbol(index))
            };
            answers.push(answer.map(|answer| (answer, uses.get(answer).evidence)));
        }
    }
    answers
}

/// Two identical constructions, one looked up through the index and one through the
/// replaced walk, must create the same decorated arguments in the same order.
#[test]
fn causal_lookup_matches_the_parent_walk_on_systematic_chains() {
    let _serial = serial();
    for seed in 0..300 {
        assert_eq!(
            causal_lookups(seed, true),
            causal_lookups(seed, false),
            "seed {seed}"
        );
    }
}

/// A side segment formed after a prefix layer, then the next prefix layers, with side
/// segments shorter than, at and longer than the old chain index's eviction limit.
#[test]
fn side_segments_after_a_prefix_layer_never_change_an_answer() {
    let _serial = serial();
    for side in 0..=7 {
        let mut store = Store::new(4096).unwrap();
        let mut walk = SemanticWalk::default();
        let terms: Vec<TermId> = (0..100)
            .map(|index| {
                store.intern(Term::Nominal {
                    symbol: symbol(100 + index),
                    category: Category::Type,
                })
            })
            .collect();
        let mut environments = vec![store.empty_environment()];
        let mut prefix = store.empty_environment();
        let mut next = 0;
        for step in 0..6 {
            prefix = store.extend_environment(prefix, vec![(symbol(step), terms[next])]);
            next += 1;
            environments.push(prefix);
            let mut segment = prefix;
            for depth in 0..side {
                // Side layers rebind both a prefix symbol and their own element symbol.
                segment = store.extend_environment(
                    segment,
                    vec![
                        (symbol(depth % 6), terms[next]),
                        (symbol(20), terms[next + 1]),
                    ],
                );
                next += 2;
                environments.push(segment);
            }
        }
        for &environment in &environments {
            for index in [0, 1, 2, 3, 4, 5, 20, 21] {
                assert_eq!(
                    store.binding(environment, symbol(index)),
                    walk.binding(&store, environment, symbol(index)),
                    "side segment of {side} layers"
                );
            }
        }
    }
}

/// Named cases with their expected answers: shadowing, nearest and oldest bindings,
/// branching children of one parent, missing symbols, and a decoration applied only to
/// bindings above it, both before and after the prefix grows past it.
#[test]
fn causal_lookup_applies_only_the_decorations_between_binding_and_use() {
    let _serial = serial();
    let mut store = Store::new(4096).unwrap();
    let term = store.intern(Term::Nominal {
        symbol: symbol(100),
        category: Category::Module,
    });
    let mut uses = Uses::default();
    let site = uses.site(Site {
        file: "/p/synthetic.garns".to_owned(),
        line: 1,
        column: 1,
    });
    let mut scopes = Substitution::default();
    let tokens: Vec<Token> = (0..4).map(|_| scopes.interface().1).collect();
    let evidence: Vec<EvidenceId> = tokens.iter().map(|&token| uses.token(token)).collect();
    let closed = uses.closed();
    let oldest = uses.argument(term, site, closed);
    let shadowed = uses.argument(term, site, closed);
    let nearest = uses.argument(term, site, closed);
    let (a, b, c, absent) = (symbol(1), symbol(2), symbol(3), symbol(9));
    let root = uses.extend_environment(uses.empty_environment(), vec![(a, oldest), (b, shadowed)]);
    let decorated = uses.decorate_environment(root, evidence[0]);
    let left = uses.extend_environment(decorated, vec![(b, nearest)]);
    let right = uses.extend_environment(decorated, vec![(c, nearest)]);
    let found = |uses: &mut Uses, environment, symbol| uses.binding(environment, symbol);
    let contains = |uses: &mut Uses, store: &mut Store, argument: UseId, token: Token| {
        let evidence = uses.get(argument).evidence;
        uses.contains(evidence, token, store).unwrap()
    };
    // Before extension: the decoration applies to the bindings above it only.
    let before = found(&mut uses, decorated, a).unwrap();
    assert!(contains(&mut uses, &mut store, before, tokens[0]));
    assert_eq!(found(&mut uses, root, a), Some(oldest));
    // After extension: the nearest binding shadows, and is not decorated.
    assert_eq!(found(&mut uses, left, b), Some(nearest));
    let through_right = found(&mut uses, right, b).unwrap();
    assert!(contains(&mut uses, &mut store, through_right, tokens[0]));
    assert_eq!(found(&mut uses, left, a), Some(before));
    assert_eq!(found(&mut uses, right, c), Some(nearest));
    assert_eq!(found(&mut uses, left, c), None);
    assert_eq!(found(&mut uses, right, absent), None);
    // A second decoration below the prefix applies after the first.
    let below = uses.decorate_environment(left, evidence[1]);
    let twice = found(&mut uses, below, a).unwrap();
    assert!(contains(&mut uses, &mut store, twice, tokens[0]));
    assert!(contains(&mut uses, &mut store, twice, tokens[1]));
    assert!(!contains(&mut uses, &mut store, twice, tokens[2]));
    let once = found(&mut uses, below, b).unwrap();
    assert!(contains(&mut uses, &mut store, once, tokens[1]));
    assert!(!contains(&mut uses, &mut store, once, tokens[0]));
}

/// Runs both sizes alternately, five times, so a load spike cannot favor one size, and
/// keeps each size's work, retained state and best seconds.
fn alternated(run: impl Fn(usize) -> (u64, u64), sizes: [usize; 2]) -> [(u64, u64, f64); 2] {
    let mut measures = [(0, 0, f64::MAX); 2];
    for _ in 0..5 {
        for (measure, size) in measures.iter_mut().zip(sizes) {
            let start = Instant::now();
            let (work, retained) = run(size);
            *measure = (work, retained, measure.2.min(start.elapsed().as_secs_f64()));
        }
    }
    measures
}

/// The plan's coarse clock: at most 6 times per fourfold increase. Under State P3-2 a
/// small case shorter than 50 ms is load noise, so it is reported and not asserted.
fn assert_clock(label: &str, small: f64, large: f64) {
    if small < 0.05 {
        eprintln!("{label}: small case {small:.4}s is under 50 ms; clock not asserted");
        return;
    }
    assert!(
        large <= 6.0 * small,
        "{label}: time grew {large:.4}s / {small:.4}s"
    );
}

/// Work and retained state, at most 4.5 times per fourfold increase. No clock: a run of a
/// few milliseconds is load noise (State P3-2); the held-back test below times large runs.
fn assert_bounded(label: &str, small: (u64, u64), large: (u64, u64)) {
    assert!(small.0 > 0, "{label}: lookups must do counted work");
    assert!(
        large.0 as f64 <= 4.5 * small.0 as f64,
        "{label}: work grew {} / {} = {:.2}x for 4x the size",
        large.0,
        small.0,
        large.0 as f64 / small.0 as f64
    );
    assert!(
        large.1 as f64 <= 4.5 * small.1.max(1) as f64,
        "{label}: retained state grew {} / {} = {:.2}x",
        large.1,
        small.1,
        large.1 as f64 / small.1 as f64
    );
}

/// First lookups of distinct present and absent symbols, oldest, nearest and nested
/// shadowed bindings, through a prefix that grows one binding at a time with a side
/// layer after each step, as default formation leaves expansion elements. Returns the
/// semantic work and retained lookup state.
fn growing_prefix_semantic(n: usize) -> (u64, u64) {
    let mut store = Store::new(4096).unwrap();
    let terms: Vec<TermId> = (0..8)
        .map(|index| {
            store.intern(Term::Nominal {
                symbol: symbol(index),
                category: Category::Type,
            })
        })
        .collect();
    let shadowed = symbol(3 * n + 1);
    let mut prefix = store.extend_environment(
        store.empty_environment(),
        vec![(symbol(0), terms[0]), (shadowed, terms[1])],
    );
    for step in 1..n {
        let side = store.extend_environment(prefix, vec![(symbol(3 * n), terms[2])]);
        assert!(store.binding(side, symbol(step / 2)).is_some());
        let mut bindings = vec![(symbol(step), terms[step % 8])];
        if step % 16 == 0 {
            bindings.push((shadowed, terms[step % 8]));
        }
        prefix = store.extend_environment(prefix, bindings);
        assert!(store.binding(prefix, symbol(step / 2)).is_some());
        assert!(store.binding(prefix, symbol(n + step)).is_none());
        assert!(store.binding(prefix, symbol(0)).is_some());
        assert!(store.binding(prefix, symbol(step)).is_some());
        assert!(store.binding(prefix, shadowed).is_some());
    }
    (
        store.counters.environment_steps.get(),
        store.environment_lookup_state(),
    )
}

/// The same lookups over use environments, with a decoration before the prefix and one
/// after each step. Returns the causal work and retained lookup state.
fn growing_prefix_causal(n: usize) -> (u64, u64) {
    let mut store = Store::new(4096).unwrap();
    let term = store.intern(Term::Nominal {
        symbol: symbol(1),
        category: Category::Module,
    });
    let mut uses = Uses::default();
    let site = uses.site(Site {
        file: "/p/synthetic.garns".to_owned(),
        line: 1,
        column: 1,
    });
    let mut scopes = Substitution::default();
    let before = scopes.interface().1;
    let after = scopes.interface().1;
    let (before, after) = (uses.token(before), uses.token(after));
    let argument = uses.argument(term, site, uses.closed());
    let shadowed = symbol(3 * n + 1);
    let oldest = uses.extend_environment(
        uses.empty_environment(),
        vec![(symbol(0), argument), (shadowed, argument)],
    );
    let mut prefix = uses.decorate_environment(oldest, before);
    for step in 1..n {
        let side = uses.extend_environment(prefix, vec![(symbol(3 * n), argument)]);
        assert!(uses.binding(side, symbol(step / 2)).is_some());
        let mut bindings = vec![(symbol(step), argument)];
        if step % 16 == 0 {
            bindings.push((shadowed, argument));
        }
        prefix = uses.extend_environment(prefix, bindings);
        let decorated = uses.decorate_environment(prefix, after);
        assert!(uses.binding(decorated, symbol(step / 2)).is_some());
        assert!(uses.binding(decorated, symbol(n + step)).is_none());
        assert!(uses.binding(decorated, symbol(0)).is_some());
        assert!(uses.binding(prefix, symbol(step)).is_some());
        assert!(uses.binding(decorated, shadowed).is_some());
    }
    (uses.environment_steps, uses.environment_lookup_state())
}

/// First lookups through a growing prefix keep work and retained state linear.
#[test]
fn distinct_first_lookups_on_a_growing_prefix_stay_linear() {
    let _serial = serial();
    for (label, run) in [
        (
            "semantic lookup",
            growing_prefix_semantic as fn(usize) -> (u64, u64),
        ),
        ("causal lookup", growing_prefix_causal),
    ] {
        assert_bounded(label, run(256), run(1_024));
    }
}

/// The coarse clock for the same lookups (plan R2: 6 times per fourfold increase), held
/// back under State P3-2: the small case must run long enough, here 16,384 layers and
/// over 50 ms in a debug build, and a busy machine still makes any clock noisy. Its
/// release measurements are recorded with the load average in the Stage 4 checkpoint.
#[test]
#[ignore = "State P3-2: clock evidence is recorded with the load average, not in the normal suite"]
fn growing_prefix_lookups_keep_coarse_time_linear() {
    let _serial = serial();
    for (label, run) in [
        (
            "semantic lookup",
            growing_prefix_semantic as fn(usize) -> (u64, u64),
        ),
        ("causal lookup", growing_prefix_causal),
    ] {
        let [small, large] = alternated(run, [16_384, 65_536]);
        assert_clock(label, small.2, large.2);
    }
}

#[derive(Clone, Copy)]
enum Shape {
    /// The review's F2 generator: `A{i}=Integer`, then `B{i}=A{i}`.
    Defaults,
    /// `A{i}=Integer`, then `B{i}:A{i}=A{i}`: each constraint reads the prefix.
    Constraints,
    /// `A{i}`, then `module F{i}[type V=A{i}]`: each nested signature reads the prefix.
    Families,
}

fn f2_source(shape: Shape, per_group: usize, probe: bool) -> String {
    let first = (0..per_group).map(|i| format!("type A{i}=Integer"));
    let (second, actuals): (Vec<String>, String) = match shape {
        Shape::Defaults => (
            (0..per_group).map(|i| format!("type B{i}=A{i}")).collect(),
            String::new(),
        ),
        Shape::Constraints => (
            (0..per_group)
                .map(|i| format!("type B{i}:A{i}=A{i}"))
                .collect(),
            String::new(),
        ),
        Shape::Families => (
            (0..per_group)
                .map(|i| format!("module F{i}[type V=A{i}]"))
                .collect(),
            std::iter::repeat_n("Integer", per_group)
                .chain(std::iter::repeat_n("Box", per_group))
                .collect::<Vec<_>>()
                .join(","),
        ),
    };
    let formals = first.chain(second).collect::<Vec<_>>().join(",");
    let application = format!("Target[{actuals}]");
    let test = if probe {
        format!(
            "module Choose[type T] {{public alias Result=Integer}} \
             specialize[type T] module Choose[T] requires supports({application}) \
             {{public alias Result=Text}} \
             module Test {{public alias A=Choose[Integer].Result; public alias B=Text}}"
        )
    } else {
        format!("module Test {{public alias A={application}; public alias B=Integer}}")
    };
    format!("module Target[{formals}] {{}} module Box[type T] {{}} {test}")
}

/// One resolution of the F2 program: semantic and causal lookup work, retained lookup
/// state, declaration-scope name lookups and seconds.
struct F2Run {
    semantic: u64,
    causal: u64,
    retained: u64,
    names: u64,
    seconds: f64,
}

fn f2_run(shape: Shape, per_group: usize, probe: bool) -> F2Run {
    let source = f2_source(shape, per_group, probe);
    let start = Instant::now();
    let mut run = None;
    program(&source, |s, scope| {
        let a = resolve(s, scope, "A").expect("the F2 program is valid");
        if probe {
            assert_eq!(Some(a), resolve(s, scope, "B").ok(), "the probe succeeds");
        }
        run = Some(F2Run {
            semantic: s.store.counters.environment_steps.get(),
            causal: s.uses.environment_steps,
            retained: s.store.environment_lookup_state() + s.uses.environment_lookup_state(),
            names: s.core.counters().lookups.get(),
            seconds: 0.0,
        });
    });
    let mut run = run.unwrap();
    run.seconds = start.elapsed().as_secs_f64();
    run
}

fn assert_f2_lookups(shape: Shape, label: &str, sizes: &[(usize, usize)]) {
    for probe in [false, true] {
        for &(small, large) in sizes {
            let (a, b) = (f2_run(shape, small, probe), f2_run(shape, large, probe));
            let label = format!("{label}, probe {probe}, {small} -> {large} per group");
            let checks = [
                ("semantic lookup work", a.semantic, b.semantic),
                ("causal lookup work", a.causal, b.causal),
                ("retained lookup state", a.retained, b.retained),
            ];
            assert!(a.semantic > 0, "{label}: semantic lookups are counted");
            assert!(
                !probe || a.causal > 0,
                "{label}: the probe does causal lookups"
            );
            for (name, x, y) in checks {
                assert!(
                    y as f64 <= 4.5 * x.max(1) as f64,
                    "{label}: {name} grew {y} / {x} = {:.2}x for 4x the formals",
                    y as f64 / x.max(1) as f64
                );
            }
        }
    }
}

/// The review's F2 generator at the plan's 256 and 1,024 total formals and the
/// reproduced 512 and 2,048, applied directly and inside a `supports` probe.
#[test]
fn f2_distinct_earlier_defaults_keep_semantic_and_causal_lookup_linear() {
    let _serial = serial();
    assert_f2_lookups(Shape::Defaults, "defaults", &[(128, 512), (256, 1_024)]);
}

#[test]
fn f2_constraints_and_nested_signatures_reading_the_prefix_keep_lookup_linear() {
    let _serial = serial();
    assert_f2_lookups(Shape::Constraints, "constraints", &[(128, 512)]);
    assert_f2_lookups(Shape::Families, "nested family signatures", &[(128, 512)]);
}

/// The plan's coarse clock (6x per 4x) and name-lookup work (4.5x) on whole F2 programs,
/// whose formal prefix scopes declaration-scope name lookup reads through its index. In
/// a debug build each small case runs about 0.2 s, so the clock is asserted (State P3-2).
#[test]
fn f2_programs_keep_name_lookup_and_time_linear() {
    let _serial = serial();
    let shapes = [
        (Shape::Defaults, "defaults"),
        (Shape::Constraints, "constraints"),
        (Shape::Families, "nested family signatures"),
    ];
    for (shape, label) in shapes {
        for probe in [false, true] {
            for (small, large) in [(128, 512), (256, 1_024)] {
                let (mut a, mut b) = (f2_run(shape, small, probe), f2_run(shape, large, probe));
                for _ in 0..2 {
                    a.seconds = a.seconds.min(f2_run(shape, small, probe).seconds);
                    b.seconds = b.seconds.min(f2_run(shape, large, probe).seconds);
                }
                let label = format!("{label}, probe {probe}, {small} -> {large} per group");
                assert!(
                    b.names as f64 <= 4.5 * a.names as f64,
                    "{label}: name lookups grew {} / {}",
                    b.names,
                    a.names
                );
                assert_clock(&label, a.seconds, b.seconds);
            }
        }
    }
}

/// The State review's generator for P2-1 (`deep_source`): each `A{i}` default nests
/// `depth` pack indices, so forming it leaves a side branch of `depth` binding layers
/// under the prefix layer it is formed in. `lookups` adds the F2 B group.
fn deep_source(per_group: usize, depth: usize, probe: bool, lookups: bool) -> String {
    let mut chain = format!("X{depth}...[0]");
    for level in (1..depth).rev() {
        chain = format!("Tuple[X{level}, {chain}]...[0]");
    }
    let mut formals: Vec<String> = (0..per_group)
        .map(|i| format!("module A{i}={chain}"))
        .collect();
    if lookups {
        formals.extend((0..per_group).map(|i| format!("module B{i}=A{i}")));
    }
    let (mut open, mut close, mut call) = (String::new(), String::new(), String::new());
    for level in 1..=depth {
        open.push_str(&format!("module O{level}[...X{level}] {{public "));
        close.push('}');
        call.push_str(&format!("O{level}[Integer]."));
    }
    let target = format!("{open}module Target[{}] {{}}{close}", formals.join(","));
    let application = format!("{call}Target[]");
    let test = if probe {
        format!(
            "module Choose[type T] {{public alias Result=Integer}} \
             specialize[type T] module Choose[T] requires supports({application}) \
             {{public alias Result=Text}} \
             module Test {{public alias A=Choose[Integer].Result; public alias B=Text}}"
        )
    } else {
        format!("module Test {{public alias A={application}; public alias B=Integer}}")
    };
    format!("module Tuple[...Zs] {{}} {target} {test}")
}

/// Semantic and causal lookup work and retained lookup state of one deep program.
fn deep_counts(per_group: usize, depth: usize, probe: bool, lookups: bool) -> [u64; 3] {
    let mut counts = [0; 3];
    program(
        &deep_source(per_group, depth, probe, lookups),
        |s, scope| {
            let a = resolve(s, scope, "A").expect("the deep program is valid");
            if probe {
                assert_eq!(Some(a), resolve(s, scope, "B").ok(), "the probe succeeds");
            }
            counts = [
                s.store.counters.environment_steps.get(),
                s.uses.environment_steps,
                s.store.environment_lookup_state() + s.uses.environment_lookup_state(),
            ];
        },
    );
    counts
}

/// State P2-1: side branches of six and eight binding layers under every prefix layer,
/// directly and inside `supports(...)`, at 64 to 256 and 128 to 512 per group.
#[test]
fn long_side_branches_keep_lookup_work_and_state_linear() {
    let _serial = serial();
    for (depth, lookups) in [(6, false), (8, false), (6, true)] {
        for probe in [false, true] {
            for (small, large) in [(64, 256), (128, 512)] {
                let (a, b) = (
                    deep_counts(small, depth, probe, lookups),
                    deep_counts(large, depth, probe, lookups),
                );
                let label = format!(
                    "depth {depth}, B group {lookups}, probe {probe}, {small} -> {large} per group"
                );
                assert!(
                    a[0] > 0 && (!probe || a[1] > 0),
                    "{label}: lookups are counted"
                );
                for (name, x, y) in [
                    ("semantic steps", a[0], b[0]),
                    ("causal steps", a[1], b[1]),
                    ("environment_lookup_state", a[2], b[2]),
                ] {
                    assert!(
                        y as f64 <= 4.5 * x.max(1) as f64,
                        "{label}: {name} grew {y} / {x} = {:.2}x for 4x the formals",
                        y as f64 / x.max(1) as f64
                    );
                }
            }
        }
    }
}

/// Store work under the review's orders: each step extends the prefix tip, hangs a side
/// branch of `side` binding layers `lag` layers behind the tip, looks up an absent name
/// from the branch and a distinct earlier binding from the tip; `repeated` looks up the
/// first binding from the tip instead. Returns work and retained lookup state.
fn semantic_order(n: usize, side: usize, lag: usize, repeated: bool) -> (u64, u64) {
    let mut store = Store::new(4096).unwrap();
    let terms: Vec<TermId> = (0..64)
        .map(|index| {
            store.intern(Term::Nominal {
                symbol: symbol(1_000_000 + index),
                category: Category::Type,
            })
        })
        .collect();
    let mut tips = vec![store.empty_environment()];
    for step in 0..n {
        let tip = *tips.last().unwrap();
        tips.push(store.extend_environment(tip, vec![(symbol(1_000 + step), terms[step % 64])]));
        if tips.len() > lag + 1 {
            let mut at = tips[tips.len() - 1 - lag];
            for depth in 0..side {
                at = store
                    .extend_environment(at, vec![(symbol(500_000 + depth), terms[depth % 64])]);
            }
            assert!(store.binding(at, symbol(999_999)).is_none());
        }
        let tip = *tips.last().unwrap();
        let wanted = if repeated { 1_000 } else { 1_000 + step / 2 };
        assert!(store.binding(tip, symbol(wanted)).is_some());
    }
    (
        store.counters.environment_steps.get(),
        store.environment_lookup_state(),
    )
}

/// The same orders over use environments.
fn causal_order(n: usize, side: usize, lag: usize, repeated: bool) -> (u64, u64) {
    let mut store = Store::new(4096).unwrap();
    let term = store.intern(Term::Nominal {
        symbol: symbol(1_000_000),
        category: Category::Module,
    });
    let mut uses = Uses::default();
    let site = uses.site(Site {
        file: "/p/orders.garns".to_owned(),
        line: 1,
        column: 1,
    });
    let argument = uses.argument(term, site, uses.closed());
    let mut tips = vec![uses.empty_environment()];
    for step in 0..n {
        let tip = *tips.last().unwrap();
        tips.push(uses.extend_environment(tip, vec![(symbol(1_000 + step), argument)]));
        if tips.len() > lag + 1 {
            let mut at = tips[tips.len() - 1 - lag];
            for depth in 0..side {
                at = uses.extend_environment(at, vec![(symbol(500_000 + depth), argument)]);
            }
            assert!(uses.binding(at, symbol(999_999)).is_none());
        }
        let tip = *tips.last().unwrap();
        let wanted = if repeated { 1_000 } else { 1_000 + step / 2 };
        assert!(uses.binding(tip, symbol(wanted)).is_some());
    }
    (uses.environment_steps, uses.environment_lookup_state())
}

fn assert_order_linear(label: &str, order: fn(usize, usize, usize, bool) -> (u64, u64)) {
    let mut shapes: Vec<(usize, usize, bool)> = (5..=12).map(|side| (side, 0, false)).collect();
    for lag in 1..=5 {
        shapes.extend([(2, lag, false), (8, lag, false)]);
    }
    shapes.extend([(2, 2, true), (8, 0, true), (2, 0, true)]);
    for (side, lag, repeated) in shapes {
        let (a, b) = (
            order(256, side, lag, repeated),
            order(1_024, side, lag, repeated),
        );
        let label = format!("{label}: side {side}, lag {lag}, repeated {repeated}");
        assert!(
            b.0 as f64 <= 4.5 * a.0 as f64,
            "{label}: work grew {} / {} = {:.2}x for 4x the layers",
            b.0,
            a.0,
            b.0 as f64 / a.0 as f64
        );
        assert!(
            b.1 as f64 <= 4.5 * a.1 as f64,
            "{label}: retained state grew {} / {} = {:.2}x",
            b.1,
            a.1,
            b.1 as f64 / a.1 as f64
        );
    }
}

/// State P2-1 and Code P3-4: side branches of 5 to 12 layers after each prefix layer,
/// two- and eight-layer branches 1 to 5 layers behind the tip, and repeated lookups of
/// one binding from each new tip, at 256 to 1,024 layers.
#[test]
fn side_branch_orders_keep_lookup_work_linear() {
    let _serial = serial();
    assert_order_linear("semantic", semantic_order);
    assert_order_linear("causal", causal_order);
}
