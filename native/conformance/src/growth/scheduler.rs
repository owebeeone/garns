//! `scheduler_growth.rs`: `work` :83-139, `mixed_cycle_work` :158-183, `causal_source`
//! and `causal_work` :202-276, `causal_failure_work` :466-488 and
//! `recursive_family_forwarding_work` :506-539.

use super::{Generator, Program, add, names, seq};

const DEEP: u64 = 65536;

fn work(n: usize, shape: &str) -> Program {
    let types = seq(0..n, |_| "Text".into(), ",");
    let peel = "module Count[...Xs]; specialize module Count[] { public alias Result = Integer } specialize[type H, ...Tail] module Count[H, Tail...] { public alias Result = Count[Tail...].Result }";
    let prefix = "module Tuple[...Xs] {} module Forward[...Xs] { public alias Result = Tuple[Boolean, Xs..., Integer, Xs...] }";
    let numbers = seq(1..=n, |i| i.to_string(), ",");
    let constructor = "module Len[module X]; specialize module Len[Tuple[]] { public alias Result = 0 } specialize[value H:Integer, ...T] module Len[Tuple[H, T...]] { public alias Result = Len[Tuple[T...]].Result + 1 }";
    let mut source = format!(
        "{peel} {prefix} {constructor} module Test {{ public alias Seed = Count[{types}]; public alias Forwarded = Forward[{types}].Result; public alias Constructed = Len[Tuple[{numbers}]].Result; public alias A = Seed.Result;"
    );
    if shape == "fanout" {
        source.push_str(&seq(0..n, |i| format!("public alias A{i} = Seed.Result;"), ""));
    }
    source.push('}');
    let p = Program::new(source);
    match shape {
        "constructor" => p.q("Constructed", n).q("Constructed", n),
        "forward" => {
            let texts = seq(0..n, |_| "Text".into(), ", ");
            let tuple = format!("Tuple[Boolean, {texts}, Integer, {texts}]");
            p.q("Forwarded", &tuple).q("Forwarded", &tuple)
        }
        "fanout" => p.all(names("A", n, false), "Integer").all(names("A", n, true), "Integer"),
        _ => p.q("A", "Integer").q("A", "Integer"),
    }
}

fn mixed_cycle(n: usize) -> Program {
    let mut source = "module Base {} module Some[module T = Base] {} ".to_owned();
    source.push_str(&seq(0..n, |i| format!("module M{i}[type X, module F[module T]]; "), ""));
    source.push_str(&seq(0..n, |i| format!("specialize[type X, module F[module T = M{}[X, Some]]] module M{i}[X, F] {{ public alias R = Integer }} ", (i + 1) % n), ""));
    source.push_str("module Test { public alias A = M0[Integer, Some].R; public alias Good = Integer }");
    Program::new(source).q("A", "error E_ALIAS_CYCLE").q("Good", "Integer")
}

fn causal_source(n: usize, shape: &str) -> (String, Vec<String>) {
    let numbers = seq(1..=n, |i| i.to_string(), ",");
    if shape == "x15_fixed" {
        let text = format!(
            "module Rec[value K:Integer,...Xs]; specialize[value K:Integer] module Rec[K] {{public alias Result=Integer}} specialize[value K:Integer,value H:Integer,...T] module Rec[K,H,T...] requires supports(Aux[K,0,T...]) {{public alias Result=Integer}} module Aux[value K:Integer,...Xs]; specialize[value K:Integer,value Z:Integer,...T] module Aux[K,Z,T...] requires supports(Rec[K,T...]) {{public alias Result=Integer}} module Test {{public alias A=Rec[7,{numbers}].Result}}"
        );
        return (text, vec!["A".into()]);
    }
    if shape == "x15" {
        let text = format!(
            "module Rec[...Xs]; specialize module Rec[] {{public alias Result=Integer}} specialize[value H:Integer,...T] module Rec[H,T...] requires supports(Aux[0,T...]) {{public alias Result=Integer}} module Aux[...Xs]; specialize[value Z:Integer,...T] module Aux[Z,T...] requires supports(Rec[T...]) {{public alias Result=Integer}} module Test {{public alias A=Rec[{numbers}].Result}}"
        );
        return (text, vec!["A".into()]);
    }
    let mut source = format!("module Tuple[...Xs] {{}} module Chk[module X]; specialize module Chk[Tuple[{numbers}]] {{public alias Result=Integer}} ");
    let mut aliases = String::new();
    for i in 0..n {
        source.push_str(&format!("module F{i}[module M] {{public alias Result=Text}} specialize[module M] module F{i}[M] requires supports(Chk[M]) {{public alias Result=Integer}} "));
        if shape.starts_with("x14_projected") {
            source.push_str(&format!("module G{i}[module M] {{public alias Result=Text}} specialize[module M] module G{i}[M] requires supports(F{i}[M].Result) {{public alias Result=Integer}} "));
            aliases.push_str(&format!("public alias A{i}=G{i}[TT].Result;"));
        } else {
            source.push_str(&format!("module G{i}[value K] {{public alias Result=Text}} specialize[value K] module G{i}[K] requires supports(F{i}[Test.TT].Result) {{public alias Result=Integer}} "));
            aliases.push_str(&format!("public alias A{i}=G{i}[0].Result;"));
        }
    }
    let actual = if shape.ends_with("failure") { seq(1..=n, |i| if i == n { i + 1 } else { i }.to_string(), ",") } else { numbers };
    source.push_str(&format!("module Test {{public alias TT=Tuple[{actual}];{aliases}}}"));
    (source, names("A", n, false))
}

/// Two passes, the names reversed on the second.
fn causal_work(n: usize, shape: &str) -> Program {
    let (source, names) = causal_source(n, shape);
    let reversed: Vec<String> = names.iter().rev().cloned().collect();
    Program::new(source).all(names, "Integer").all(reversed, "Integer")
}

fn causal_failure(n: usize) -> Program {
    let source = causal_source(n, "x15").0.replace(
        "specialize module Rec[] {public alias Result=Integer}",
        "specialize module Rec[] requires evaluate(false) {public alias Result=Integer}",
    );
    Program::new(source).q("A", "error E_NO_SPECIALIZATION").q("A", "error E_NO_SPECIALIZATION")
}

fn family_forwarding(n: usize) -> Program {
    let input = seq(0..n, |_| "Text".into(), ",");
    let source = format!(
        "alias Call[module F[...Args],...Xs]=F[Xs...]
         module Count[...Xs];
         specialize module Count[] {{public alias Result=Integer}}
         specialize[type H,...T] module Count[H,T...] {{public alias Result=Call[Count,T...].Result}}
         module Test {{public alias A=Count[{input}].Result;public alias Expected=Integer}}"
    );
    Program::new(source).q("A", "Integer").q("Expected", "Integer").q("A", "Integer")
}

pub(super) fn add_all(out: &mut Vec<Generator>) {
    for shape in ["peel", "forward", "fanout", "constructor"] {
        add(out, &format!("scheduler/work:{shape}"), 64, 4096, move |n| work(n, shape));
    }
    add(out, "scheduler/mixed_cycle", 64, DEEP, mixed_cycle);
    for shape in ["x14", "x14_failure", "x14_projected", "x14_projected_failure", "x15", "x15_fixed"] {
        add(out, &format!("scheduler/causal_work:{shape}"), 64, DEEP, move |n| causal_work(n, shape));
    }
    add(out, "scheduler/causal_failure", 64, DEEP, causal_failure);
    add(out, "scheduler/family_forwarding", 64, DEEP, family_forwarding);
}
