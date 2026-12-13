//! Check indexed lookup against parent traversal and bound its work and space.

use garns_decl::declarations::model::{Id, SymbolId};
use garns_kernel::{Category, EnvironmentId, Store, Term, TermId};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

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

/// Walk parent layers and cache the answer at each step.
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

const SYMBOLS: usize = 6;
/// Include two symbols that are never bound.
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

/// Prefer recent layers for long prefixes and include older ones to force branches.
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

/// For four times the layers, each counter may grow at most 4.5 times.
fn assert_bounded(label: &str, small: (u64, u64), large: (u64, u64)) {
    for (counter, a, b) in [
        ("lookup work", small.0, large.0),
        ("lookup state", small.1, large.1),
    ] {
        assert!(a > 0 && b > 0, "{label} did not count {counter}");
        assert!(2 * b <= 9 * a, "{label} {counter} grew from {a} to {b}");
    }
}

/// Probe hits, misses, shadowed names, and side branches as a prefix grows.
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
        store.metrics().work.environment_steps,
        store.environment_lookup_state(),
    )
}

#[test]
fn distinct_first_lookups_on_a_growing_prefix_stay_linear() {
    let _serial = serial();
    assert_bounded(
        "growing prefix",
        growing_prefix_semantic(256),
        growing_prefix_semantic(1_024),
    );
}

/// Alternate sizes for five rounds and take each minimum to reduce timing noise.
#[test]
#[ignore = "record coarse time separately with machine load"]
fn growing_prefix_lookups_keep_coarse_time_linear() {
    let _serial = serial();
    let mut best = [f64::MAX; 2];
    for _ in 0..5 {
        for (seconds, size) in best.iter_mut().zip([16_384, 65_536]) {
            let start = Instant::now();
            std::hint::black_box(growing_prefix_semantic(size));
            *seconds = seconds.min(start.elapsed().as_secs_f64());
        }
    }
    let [small, large] = best;
    eprintln!("prefix lookup took {small:.4}s and {large:.4}s");
    if small < 0.05 {
        eprintln!("small case was under the 50 ms timing threshold");
        return;
    }
    assert!(
        large <= 6.0 * small,
        "time grew from {small:.4}s to {large:.4}s"
    );
}

/// Extend the tip and branch off a layer `lag` steps back. Probe a missing name
/// on the branch and either the oldest or a different earlier name at the tip.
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
        store.metrics().work.environment_steps,
        store.environment_lookup_state(),
    )
}

#[test]
fn side_branch_orders_keep_lookup_work_linear() {
    let _serial = serial();
    let mut shapes: Vec<(usize, usize, bool)> = (5..=12).map(|side| (side, 0, false)).collect();
    for lag in 1..=5 {
        shapes.extend([(2, lag, false), (8, lag, false)]);
    }
    shapes.extend([(2, 2, true), (8, 0, true), (2, 0, true)]);
    for (side, lag, repeated) in shapes {
        assert_bounded(
            &format!("side {side}, lag {lag}, repeated {repeated}"),
            semantic_order(256, side, lag, repeated),
            semantic_order(1_024, side, lag, repeated),
        );
    }
}
