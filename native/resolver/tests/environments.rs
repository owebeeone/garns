//! Resolve earlier bindings through defaults, nested signatures and pack indices.
mod support;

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

#[derive(Default)]
struct F2Run {
    steps: u64,
    names: u64,
    seconds: f64,
}

fn f2_run(shape: Shape, per_group: usize, probe: bool) -> F2Run {
    let source = f2_source(shape, per_group, probe);
    let start = Instant::now();
    let mut run = F2Run::default();
    program(&source, |s, scope| {
        let a = resolve(s, scope, "A").expect("the F2 program is valid");
        if probe {
            assert_eq!(Some(a), resolve(s, scope, "B").ok(), "the probe succeeds");
        }
        let (store, _, declarations) = s.metrics();
        run.steps = store.work.environment_steps;
        run.names = declarations[0];
    });
    run.seconds = start.elapsed().as_secs_f64();
    run
}

fn check_steps(small: u64, large: u64) {
    assert!(small > 0, "environment lookups must do counted work");
    assert!(
        large * 2 <= small * 9,
        "environment steps grew from {small} to {large}"
    );
}

fn check_f2(shape: Shape, sizes: &[(usize, usize)]) {
    for probe in [false, true] {
        for &(small, large) in sizes {
            let a = f2_run(shape, small, probe);
            let b = f2_run(shape, large, probe);
            check_steps(a.steps, b.steps);
        }
    }
}

#[test]
fn defaults_resolve_distinct_earlier_bindings() {
    let _serial = serial();
    check_f2(Shape::Defaults, &[(128, 512), (256, 1_024)]);
}

#[test]
fn constraints_and_nested_signatures_resolve_earlier_bindings() {
    let _serial = serial();
    check_f2(Shape::Constraints, &[(128, 512)]);
    check_f2(Shape::Families, &[(128, 512)]);
}

/// Use the minimum of three alternating samples at each size.
#[test]
fn f2_programs_keep_coarse_time_linear() {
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
                    b.names * 2 <= a.names * 9,
                    "{label}: name lookups grew from {} to {}",
                    a.names,
                    b.names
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

fn deep_steps(per_group: usize, depth: usize, probe: bool, lookups: bool) -> u64 {
    let mut steps = 0;
    program(
        &deep_source(per_group, depth, probe, lookups),
        |s, scope| {
            let a = resolve(s, scope, "A").expect("the deep program is valid");
            if probe {
                assert_eq!(Some(a), resolve(s, scope, "B").ok(), "the probe succeeds");
            }
            steps = s.metrics().0.work.environment_steps;
        },
    );
    steps
}

/// State P2-1: side branches of six and eight binding layers under every prefix layer,
/// directly and inside `supports(...)`, at 64 to 256 and 128 to 512 per group.
#[test]
fn long_side_branches_preserve_earlier_bindings() {
    let _serial = serial();
    for (depth, lookups) in [(6, false), (8, false), (6, true)] {
        for probe in [false, true] {
            for (small, large) in [(64, 256), (128, 512)] {
                check_steps(
                    deep_steps(small, depth, probe, lookups),
                    deep_steps(large, depth, probe, lookups),
                );
            }
        }
    }
}
