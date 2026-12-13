//! `reproductions.rs` `f2_source` :62, `environments.rs` `f2_source` :568 and
//! `deep_source` :714, the local `work` generators of `probe_sources.rs` (:7, :56, :96,
//! :144, :486, :543, :706, :727) and of `template_sources.rs` (:347, :645, :666, :939).

use super::{Generator, Program, add, seq};

fn f2_causal(per_group: usize) -> Program {
    let mut formals: Vec<String> = (0..per_group).map(|i| format!("type A{i}=Integer")).collect();
    formals.extend((0..per_group).map(|i| format!("type B{i}=A{i}")));
    let source = format!(
        "module Target[{}] {{}} \
         module Choose[type T] {{public alias Result=Integer}} \
         specialize[type T] module Choose[T] requires supports(Target[]) \
         {{public alias Result=Text}} \
         module Test {{public alias A=Choose[Integer].Result}}",
        formals.join(",")
    );
    Program::new(source).q("A", "ok")
}

/// `A` alone must resolve; inside a probe, `A` and `B` are `Text`.
fn probed(test: String, probe: bool) -> Program {
    if probe { Program::new(test).q("A", "Text").q("B", "Text") } else { Program::new(test).q("A", "ok") }
}

fn probe_or_direct(application: &str, probe: bool) -> String {
    if probe {
        format!(
            "module Choose[type T] {{public alias Result=Integer}} \
             specialize[type T] module Choose[T] requires supports({application}) \
             {{public alias Result=Text}} \
             module Test {{public alias A=Choose[Integer].Result; public alias B=Text}}"
        )
    } else {
        format!("module Test {{public alias A={application}; public alias B=Integer}}")
    }
}

/// Shapes `defaults`, `constraints` and `families`.
fn f2(shape: &str, per_group: usize, probe: bool) -> Program {
    let first = (0..per_group).map(|i| format!("type A{i}=Integer"));
    let (second, actuals): (Vec<String>, String) = match shape {
        "defaults" => ((0..per_group).map(|i| format!("type B{i}=A{i}")).collect(), String::new()),
        "constraints" => ((0..per_group).map(|i| format!("type B{i}:A{i}=A{i}")).collect(), String::new()),
        _ => {
            let actuals = std::iter::repeat_n("Integer", per_group).chain(std::iter::repeat_n("Box", per_group));
            ((0..per_group).map(|i| format!("module F{i}[type V=A{i}]")).collect(), actuals.collect::<Vec<_>>().join(","))
        }
    };
    let formals = first.chain(second).collect::<Vec<_>>().join(",");
    let test = probe_or_direct(&format!("Target[{actuals}]"), probe);
    probed(format!("module Target[{formals}] {{}} module Box[type T] {{}} {test}"), probe)
}

fn deep(per_group: usize, depth: usize, probe: bool, lookups: bool) -> Program {
    let mut chain = format!("X{depth}...[0]");
    for level in (1..depth).rev() {
        chain = format!("Tuple[X{level}, {chain}]...[0]");
    }
    let mut formals: Vec<String> = (0..per_group).map(|i| format!("module A{i}={chain}")).collect();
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
    let test = probe_or_direct(&format!("{call}Target[]"), probe);
    probed(format!("module Tuple[...Zs] {{}} {target} {test}"), probe)
}

/// `A` is `B` (`Integer`); its own rendering exceeds the size limit, so only success
/// is stated for it. That loses the source test's outcome, not only its identity: `ok`
/// also accepts `Text`, the wrong selection. The outcome is kept by the authoritative
/// case `derivations/shared_constructor_small` (the same program at n = 4).
fn shared_constructor(n: usize) -> Program {
    let mut source = "module Missing {} module Wrap[module X] {} alias A0[module X] = X\n".to_owned();
    source.push_str(&seq(1..n + 1, |i| format!("alias A{i}[module X] = Wrap[A{}[X]]\n", i - 1), ""));
    let pattern = seq(0..n, |_| format!("A{n}[X]"), ",");
    let actuals = seq(0..n, |_| format!("A{n}[Missing]"), ",");
    source.push_str(&format!("module Selected[...Xs] {{}} specialize[module X] module Selected[{pattern}] {{public alias Key = X.Key}} module Choose[...Xs] {{public alias Result = Integer}} specialize[...Xs] module Choose[Xs...] requires supports(Selected[Xs...].Key) {{public alias Result = Text}} module Test {{public alias A = Choose[{actuals}].Result; public alias B = Integer}}"));
    Program::new(source).q("A", "ok").q("B", "Integer")
}

fn selected_peeling(n: usize) -> Program {
    let actuals = vec!["Known"; n].join(",");
    let source = format!("module Known {{}} module Count[...Xs] {{public alias Result = 0}} specialize[module Head, ...Tail] module Count[Head, Tail...] {{public alias Result = Count[Tail...].Result + 1}} module Choose[...Xs] {{public alias Result = Integer}} specialize[...Xs] module Choose[Xs...] requires supports(Count[Xs...].Result + 1) {{public alias Result = Text}} module Test {{public alias A = Choose[{actuals}].Result; public alias B = Text}}");
    Program::new(source).q("A", "Text").q("B", "Text")
}

fn pack_indices(n: usize, builtin: bool) -> Program {
    let expression = if builtin { format!("pack_element[{}, Xs...].Key", n - 1) } else { format!("Box[Xs]...[{}].Item.Key", n - 1) };
    let actuals = vec!["Present"; n].join(",");
    let source = format!("module Present {{public type Key = Integer}} module Box[module M] {{public alias Item = M}} module Choose[...Xs] {{public alias Result = Integer}} specialize[...Xs] module Choose[Xs...] requires supports({expression}) {{public alias Result = Text}} module Test {{public alias A = Choose[{actuals}].Result; public alias B = Text}}");
    Program::new(source).q("A", "Text").q("B", "Text")
}

fn nested_guards(n: usize, shape: usize) -> Program {
    let (formal, forwarded, probe) = match shape {
        4 => ("value Items:list[Integer]", "Items", "Items[0] > 0"),
        2 => ("...Xs", "Xs...", "Xs...[0].Key"),
        3 => ("module M", "M", "Captured.Key"),
        _ => ("module M", "M", "M.Key"),
    };
    let (owner_start, visibility) = if shape == 3 { ("module Outer[module Captured] {", "public ") } else { ("", "") };
    let guard = if shape == 4 { format!("evaluate({probe})") } else { format!("supports({probe})") };
    let mut source = format!("module Known {{}} module Container[module X, module Y] {{public alias Key = Y.Key}} {owner_start}{visibility}module G0[{formal}] requires {guard} {{}}\n");
    source.push_str(&seq(1..n + 1, |i| format!("{visibility}module G{i}[{formal}] requires supports(G{}[{forwarded}]) {{}}\n", i - 1), ""));
    let actual = ["Known", "Container[Known, Known]", "Known, Known", "Known", "[-1, 1]"][shape];
    let call = if shape == 3 {
        source.push_str("}\n");
        format!("Outer[M].G{n}[Known]")
    } else {
        format!("G{n}[{forwarded}]")
    };
    source.push_str(&format!("module Choose[{formal}] {{public alias Result = Integer}} specialize[{formal}] module Choose[{forwarded}] requires supports({call}) {{public alias Result = Text}} module Test {{public alias A = Choose[{actual}].Result; public alias B = Integer}}"));
    Program::new(source).q("A", "Integer").q("B", "Integer")
}

fn value_validation(n: usize, failed: bool) -> Program {
    let (formal, first, parameter, actual) = if failed { ("module V", "V.Missing", "module N", "Known") } else { ("value V:Integer", "V", "value N:Integer", "1") };
    let mut source = format!("module Known {{}} alias A0[{formal}] = {first}\n");
    source.push_str(&seq(1..n + 1, |i| format!("alias A{i}[{formal}] = A{}[V] + 1\n", i - 1), ""));
    source.push_str(&format!("module Choose[{parameter}] {{}} specialize[{parameter}] module Choose[N] requires supports(A{n}[N]) {{}} module Test {{public alias A = Choose[{actual}]}}"));
    Program::new(source).q("A", "ok")
}

fn captured_arguments(n: usize, defaults: bool) -> Program {
    let source = if defaults {
        let formals = seq(0..n, |i| format!("value V{i}:Integer = {}", if i == 0 { "1".to_owned() } else { format!("V{}", i - 1) }), ", ");
        format!("alias Defaults[{formals}] = V{} module Choose[type T] {{}} specialize[type T] module Choose[T] requires supports(Defaults[]) {{}} module Test {{public alias A = Choose[Integer]}}", n - 1)
    } else {
        let arguments = vec!["Known"; n].join(", ");
        format!("module Known {{}} module Holder[...Ys] {{}} alias Forward[...Xs] = Holder[Xs...] module Choose[...Xs] {{}} specialize[...Ys] module Choose[Ys...] requires supports(Forward[Ys...]) {{}} module Test {{public alias A = Choose[{arguments}]}}")
    };
    Program::new(source).q("A", "ok")
}

fn flat_arithmetic(n: usize) -> Program {
    let expression = vec!["M.enabled"; n].join(" + ");
    Program::new(format!("module Provider {{public alias enabled = (1)}} module Choose[module M] {{}} specialize[module M] module Choose[M] requires supports(Computed) {{public alias Computed = {expression}}} module Test {{public alias A = Choose[Provider]}}")).q("A", "ok")
}

fn boolean_guards(n: usize) -> Program {
    let mut leaves = vec!["evaluate(N > 0)"; n];
    leaves.push("evaluate(false)");
    let guard = leaves.join(" and ");
    let source = format!("module Checked[value N:Integer] requires {guard} {{}} module Choose[value N:Integer] {{}} specialize[value N:Integer] module Choose[N] requires supports(Checked[N]) {{}} module Test {{public alias A = Choose[1]}}");
    Program::new(source).q("A", "error E_TEMPLATE_REQUIREMENT")
}

fn template_sources(n: usize, which: &str) -> Program {
    let integers = vec!["Integer"; n].join(",");
    let (source, stated) = match which {
        "validity_list" => (format!("module Check[type T] requires supports([{}]) {{}} module Test {{ public alias A = Check[Text] }}", vec!["1"; n].join(",")), "ok".to_owned()),
        "index_element" => (format!("module Box[type T] {{}}\nmodule Index[...Args] {{ public alias Item = Box[Args]...[{}] }}\nmodule Test {{ public alias A = Index[{integers}].Item }}", n - 1), "ok".to_owned()),
        "peeling" => (format!("module Count[...Xs];\nspecialize module Count[] {{ public alias Result = 0 }}\nspecialize[type H, ...Tail] module Count[H, Tail...] {{ public alias Result = Count[Tail...].Result + pack_element[0, 1, Tail...] }}\nmodule Test {{ public alias A = Count[{integers}].Result }}"), n.to_string()),
        _ => {
            let mut source = String::from("module Choice[module M];\n");
            source.push_str(&seq(0..n, |i| format!("module M{i} {{}}\nspecialize module Choice[M{i}] {{ public alias Result = Integer }}\n"), ""));
            source.push_str(&format!("module Test {{ public alias A = Choice[M{}].Result }}", n - 1));
            (source, "ok".to_owned())
        }
    };
    Program::new(source).q("A", stated)
}

pub(super) fn add_all(out: &mut Vec<Generator>) {
    add(out, "reproductions/f2", 256, 4096, f2_causal);
    for (shapes, sizes) in [(&["defaults"][..], &[128, 256][..]), (&["constraints", "families"], &[128])] {
        for &shape in shapes {
            for probe in [false, true] {
                for &n in sizes {
                    let kind = if probe { "probe" } else { "direct" };
                    add(out, &format!("environments/f2:{shape}:{kind}:{n}"), n, 4096, move |n| f2(shape, n, probe));
                }
            }
        }
    }
    for (depth, lookups) in [(6, false), (8, false), (6, true)] {
        for probe in [false, true] {
            for n in [64, 128] {
                let kind = if probe { "probe" } else { "direct" };
                add(out, &format!("environments/deep:{depth}:{lookups}:{kind}:{n}"), n, 4096, move |n| deep(n, depth, probe, lookups));
            }
        }
    }
    add(out, "probe_sources/shared_constructor", 256, 32768, shared_constructor);
    add(out, "probe_sources/selected_peeling", 256, 16384, selected_peeling);
    add(out, "probe_sources/pack_indices:box", 256, 4096, |n| pack_indices(n, false));
    add(out, "probe_sources/pack_indices:builtin", 256, 4096, |n| pack_indices(n, true));
    for shape in 0..5 {
        add(out, &format!("probe_sources/nested_guards:{shape}"), 256, 16384, move |n| nested_guards(n, shape));
    }
    add(out, "probe_sources/value_validation:value", 256, 16384, |n| value_validation(n, false));
    add(out, "probe_sources/value_validation:failed", 256, 16384, |n| value_validation(n, true));
    add(out, "probe_sources/captured_arguments:pack", 256, 4096, |n| captured_arguments(n, false));
    add(out, "probe_sources/captured_arguments:defaults", 256, 4096, |n| captured_arguments(n, true));
    add(out, "probe_sources/flat_arithmetic", 256, 4096, flat_arithmetic);
    add(out, "probe_sources/boolean_guards", 256, 4096, boolean_guards);
    for (which, n) in [("validity_list", 256), ("index_element", 256), ("peeling", 64), ("registration", 64)] {
        add(out, &format!("template_sources/{which}"), n, 4096, move |n| template_sources(n, which));
    }
}
