//! The g6au growth files: `nested_supports_growth` (`negative_wide` :177, `chain` :213,
//! `ambient` :265, `cyclic_fanout` :332, driven by `work` :94), `concept_growth`
//! (`chain` :183, `shared` :257, `ambient` :297, `arithmetic` :352, `scalar_bridge`
//! :373, driven by `work` :103), `requirement_growth` `work` :49, `supports_growth`
//! `work` :68 and `positive_work` :198, the selection file's `work` :259 and the packs
//! file's `count_work` :259.

use super::{Generator, Program, add, names, seq};

/// The nested-supports driver: `Expected` first when it is the outcome, then `Cold`,
/// `Warm` and `Cold`.
fn nested(source: String, expected: Option<&str>, outcome: &str) -> Program {
    let p = Program::new(source);
    let p = if let Some(e) = expected { p.q("Expected", e) } else { p };
    p.q("Cold", outcome).q("Warm", outcome).q("Cold", outcome)
}

fn negative_wide(count: usize) -> Program {
    let mut source = String::from("module Child[value N:Integer];\n");
    source.push_str(&seq(0..count, |i| format!("specialize[value K:Integer] module Child[K] requires evaluate(K > {i}) {{}}\n"), ""));
    source.push_str("module Parent[value N:Integer] {public alias Result = Integer}\n");
    source.push_str(&seq(0..count, |i| format!("specialize[value K:Integer] module Parent[K] requires supports(Child[K + {i} - {i}]) {{}}\n"), ""));
    source.push_str("module Test {public alias Cold = Parent[0].Result; public alias Warm = Parent[0].Result; public alias Expected = Integer}");
    nested(source, Some("Integer"), "Integer")
}

fn chain(count: usize, carried: bool, success: bool) -> Program {
    let argument = if carried { "K" } else { "1" };
    let mut source = seq(0..count, |i| format!("module F{i}[value N:Integer];\nspecialize[value K:Integer] module F{i}[K] requires supports(F{}[{argument}]) {{}}\n", i + 1), "");
    let requirement = if carried { "N > 0" } else if success { "true" } else { "false" };
    source.push_str(&format!("module F{count}[value N:Integer] requires evaluate({requirement}) {{}}\nmodule Parent[value N:Integer] {{public alias Result = Integer}}\nspecialize[value K:Integer] module Parent[K] requires supports(F0[{argument}]) {{public alias Result = Text}}\n"));
    let (input, expected) = if success { (1, "Text") } else { (-1, "Integer") };
    source.push_str(&format!("module Test {{public alias Cold = Parent[{input}].Result; public alias Warm = Parent[{input}].Result; public alias Expected = {expected}}}"));
    if !carried && !success { nested(source, None, "error E_TEMPLATE_REQUIREMENT") } else { nested(source, Some(expected), expected) }
}

fn ambient(count: usize, success: bool) -> Program {
    let flags = seq(0..count, |i| format!("value Flag{i}:Boolean"), ", ");
    let actuals = vec![if success { "true" } else { "false" }; count].join(", ");
    let mut source = format!("module Outer[{flags}] {{\n");
    for i in 0..count {
        if success {
            source.push_str(&format!("public module F{i}[value N:Integer] requires all evaluate(Flag{i}) {{}}\n"));
        } else {
            source.push_str(&format!("public module F{i}[value N:Integer];\nspecialize[value K:Integer] module F{i}[K] requires evaluate(Flag{i}) {{}}\n"));
        }
        if i + 1 < count {
            source.push_str(&format!("specialize[value K:Integer] module F{i}[K] requires supports(F{}[K]) {{}}\n", i + 1));
        } else if !success {
            source.push_str(&format!("specialize[value K:Integer] module F{i}[K] requires evaluate(K > 0) {{}}\n"));
        }
    }
    let input = if success { 1 } else { -1 };
    source.push_str(&format!("public alias Result = F0[{input}]\n}}\nmodule Test {{public alias Cold = Outer[{actuals}].Result; public alias Warm = Outer[{actuals}].Result}}"));
    nested(source, None, if success { "F0[1]" } else { "error E_NO_SPECIALIZATION" })
}

fn cyclic_fanout(count: usize) -> Program {
    let mut source = String::from("module Loop[value N:Integer];\nspecialize[value K:Integer] module Loop[K] requires supports(Loop[K]) {}\nmodule Parent[value N:Integer] {}\n");
    source.push_str(&seq(0..count, |i| format!("specialize[value K:Integer] module Parent[K] requires supports(Loop[K + {i} - {i}]) {{}}\n"), ""));
    source.push_str("module Test {public alias Cold = Parent[1]; public alias Warm = Parent[1]}");
    nested(source, None, "error E_ALIAS_CYCLE")
}

/// The concept driver: `Expected`, `Cold0..`, then `Warm` and `Cold` in reverse.
fn concept(mut source: String, aliases: Option<(&str, &str)>, queries: usize, expected: &str, outcome: &str) -> Program {
    if let Some((expression, expected)) = aliases {
        source.push_str(&format!("module Test {{public alias Cold0 = {expression}; public alias Warm0 = {expression}; public alias Expected = {expected}}}"));
    }
    let p = Program::new(source).q("Expected", expected).all(names("Cold", queries, false), outcome);
    p.all(names("Warm", queries, true), outcome).all(names("Cold", queries, true), outcome)
}

fn concept_chain(count: usize, carried: bool, value: bool, mixed: bool) -> Program {
    let argument = if carried { "N" } else { "1" };
    let mut source = String::new();
    for i in 0..count - 1 {
        let next = i + 1;
        if mixed {
            source.push_str(&format!("concept C{i}[value N:Integer] = supports(M{i}[{argument}])\nmodule M{i}[value N:Integer];\nspecialize[value K:Integer] module M{i}[K] requires evaluate(C{next}[K]) {{}}\n"));
        } else {
            source.push_str(&format!("concept C{i}[value N:Integer] = evaluate(C{next}[{argument}])\n"));
        }
    }
    let leaf = if carried { "N > 0" } else if value { "true" } else { "false" };
    source.push_str(&format!("concept C{}[value N:Integer] = evaluate({leaf})\n", count - 1));
    let input = if value { 1 } else { -1 };
    let expected = if value { "true" } else { "false" };
    let outcome = if mixed && !carried && !value { "error E_NO_SPECIALIZATION" } else { expected };
    concept(source, Some((&format!("C0[{input}]"), expected)), 1, expected, outcome)
}

fn shared(count: usize, validity: bool) -> Program {
    let mut source = String::from("concept Shared[value N:Integer] = evaluate(N > 0)\nmodule Parent[value N:Integer] {public alias Result = Integer}\n");
    if validity {
        source.push_str("specialize[value K:Integer] module Parent[K] requires supports(Shared[0]) {public alias Result = Text}\nmodule Test {public alias Expected = Text\n");
        source.push_str(&seq(0..count, |i| format!("public alias Cold{i} = Parent[{i}].Result; public alias Warm{i} = Parent[{i}].Result;\n"), ""));
        source.push('}');
        concept(source, None, count, "Text", "Text")
    } else {
        source.push_str(&seq(0..count, |i| format!("specialize[value K:Integer] module Parent[K] requires evaluate(Shared[K + {i} - {i}]) {{public alias Result = Text}}\n"), ""));
        concept(source, Some(("Parent[0].Result", "Integer")), 1, "Integer", "Integer")
    }
}

fn concept_ambient(count: usize, validity: bool, value: bool) -> Program {
    let flags = seq(0..count, |i| format!("value Flag{i}:Boolean"), ", ");
    let actuals = vec![if validity || value { "true" } else { "false" }; count].join(", ");
    let mut source = format!("module Outer[{flags}] {{\n");
    for i in 0..count {
        let tail = if i + 1 == count { "N > 0".to_owned() } else { format!("C{}[N]", i + 1) };
        if validity {
            source.push_str(&format!("public concept C{i}[value N:Integer] requires all evaluate(Flag{i}) = evaluate({tail})\n"));
        } else {
            let operator = if value { "and" } else { "or" };
            source.push_str(&format!("public concept C{i}[value N:Integer] = evaluate(Flag{i} {operator} ({tail}))\n"));
        }
    }
    source.push_str(&format!("public alias Result = C0[{}]\n}}\n", if value { 1 } else { -1 }));
    let expected = if value { "true" } else { "false" };
    concept(source, Some((&format!("Outer[{actuals}].Result"), expected)), 1, expected, expected)
}

fn arithmetic(count: usize, nested: bool) -> Program {
    let expression = if nested { (0..count).fold("1".to_owned(), |tail, _| format!("(1 + {tail})")) } else { vec!["1"; count + 1].join(" + ") };
    let source = format!("concept Arithmetic[value N:Integer] = evaluate(({expression}) == {})\n", count + 1);
    concept(source, Some(("Arithmetic[0]", "true")), 1, "true", "true")
}

fn scalar_bridge(count: usize) -> Program {
    let prefix = vec!["1"; count].join(" + ");
    let source = format!("concept Flag[value N:Integer] = evaluate(true)\nconcept Arithmetic[value N:Integer] = evaluate({prefix} + Flag[N])\n");
    concept(source, Some(("Arithmetic[0]", "true")), 1, "true", "error E_CONSTANT_OPERAND_TYPE")
}

/// Each `Cold{i}` and `Warm{i}` is the constant `i`.
fn requirement(count: usize) -> Program {
    let mut source = String::from(
        "module Need[value N:Integer] requires all evaluate(N >= 0) requires evaluate(N >= 0) {
            public alias Value = N
         }
         module Test {\n",
    );
    source.push_str(&seq(0..count, |i| format!("public alias Cold{i} = Need[{i}].Value\npublic alias Warm{i} = Need[{i}].Value\n"), ""));
    source.push('}');
    let mut p = Program::new(source);
    for (prefix, reverse) in [("Cold", false), ("Warm", true), ("Cold", true)] {
        for name in names(prefix, count, reverse) {
            let i = &name[prefix.len()..];
            p = p.q(&name, i);
        }
    }
    p
}

fn supports(count: usize, one_root: bool) -> Program {
    let defaults = seq(0..count, |i| format!("value D{i}:Integer = {} + 1", if i == 0 { "X".to_owned() } else { format!("D{}", i - 1) }), ", ");
    let mut source = format!(
        "module Child[value N:Integer];
         specialize[value X:Integer, {defaults}] module Child[X] requires evaluate(X > 0) {{}}
         module Parent[value N:Integer] {{public alias Result = Integer}}\n"
    );
    if one_root {
        source.push_str(&seq(0..count, |i| format!("specialize[value K:Integer] module Parent[K] requires supports(Child[K + {i} - {i}]) {{}}\n"), ""));
        source.push_str("module Test {public alias Cold = Parent[0].Result; public alias Warm = Parent[0].Result; public alias Expected = Integer}");
        return nested(source, Some("Integer"), "Integer");
    }
    source.push_str("specialize[value K:Integer] module Parent[K] requires supports(Child[0]) {}\nmodule Test {public alias ChildFirst = Child[0]\n");
    source.push_str(&seq(0..count, |i| format!("public alias Cold{i} = Parent[{i}].Result\npublic alias Warm{i} = Parent[{i}].Result\n"), ""));
    source.push('}');
    let error = "error E_NO_SPECIALIZATION";
    Program::new(source).q("ChildFirst", error).all(names("Cold", count, false), error).all(names("Warm", count, true), error)
}

fn positive(count: usize) -> Program {
    let mut source = String::from("module Child[value X:Integer] {}\n");
    source.push_str(&seq(1..count + 1, |i| format!("specialize[value X:Integer] module Child[X] requires evaluate(X > {i}) {{}}\n"), ""));
    source.push_str("module Parent[value N:Integer] {public alias Result = Integer}\nspecialize[value K:Integer] module Parent[K] requires supports(Child[0]) {public alias Result = Text}\nmodule Test {public alias Expected = Text\n");
    source.push_str(&seq(0..count, |i| format!("public alias Cold{i} = Parent[{i}].Result\npublic alias Warm{i} = Parent[{i}].Result\n"), ""));
    source.push('}');
    Program::new(source).q("Expected", "Text").all(names("Cold", count, false), "Text").all(names("Warm", count, true), "Text")
}

/// `Open` is dependent; `Yes` is `Expected` (`count + 1`); `No` is `Zero`.
fn scalar_defaults(count: usize) -> Program {
    let defaults = seq(0..count, |i| format!("value D{i}:Integer = {} + 1", if i == 0 { "K".to_owned() } else { format!("D{}", i - 1) }), ", ");
    let source = format!(
        "module Outer[value Flag:Boolean] {{
                public module Pick[value A:Integer, value B:Integer] {{public alias Result = 0}}
                specialize[value K:Integer, {defaults}]
                    module Pick[K, K + 1] requires evaluate(Flag) {{public alias Result = D{last}}}
                public alias Result = Pick[1, 2].Result
            }}
            module Test {{
                public alias Open = Outer.Result
                public alias Yes = Outer[true].Result
                public alias No = Outer[false].Result
                public alias Expected = {expected}
                public alias Zero = 0
            }}",
        last = count - 1,
        expected = count + 1,
    );
    let outcome = |name: &str| match name {
        "Open" => "dependent".to_owned(),
        "No" => "0".to_owned(),
        _ => (count + 1).to_string(),
    };
    let mut p = Program::new(source).q("Expected", count + 1).q("Zero", 0);
    for name in ["Open", "Open", "Yes", "Yes", "No", "No", "No", "Open", "Yes", "Open", "No"] {
        p = p.q(name, outcome(name));
    }
    p
}

fn count_work(size: usize) -> Program {
    let count = "module Count[...Xs];
    specialize module Count[] { public alias Result = 0 }
    specialize[type H, ...Tail] module Count[H, Tail...] { public alias Result = Count[Tail...].Result + 1 }";
    let items = vec!["Integer"; size].join(", ");
    let source = format!("{count}\nmodule Test {{ public alias Cold = Count[{items}].Result; public alias Expected = {size} }}");
    Program::new(source).q("Expected", size).q("Cold", size)
}

pub(super) fn add_all(out: &mut Vec<Generator>) {
    add(out, "nested/negative_wide", 256, 4096, negative_wide);
    for (carried, success, label) in [(false, true, "closed_success"), (false, false, "closed_failure"), (true, true, "carried_success"), (true, false, "carried_failure")] {
        add(out, &format!("nested/chain:{label}"), 256, 4096, move |n| chain(n, carried, success));
    }
    add(out, "nested/ambient:success", 256, 4096, |n| ambient(n, true));
    add(out, "nested/ambient:rejection", 256, 4096, |n| ambient(n, false));
    add(out, "nested/cyclic_fanout", 256, 4096, cyclic_fanout);
    for mixed in [false, true] {
        for (carried, value, label) in [(false, false, "closed_false"), (false, true, "closed_true"), (true, false, "carried_false"), (true, true, "carried_true")] {
            let group = if mixed { "chain_mixed" } else { "chain" };
            add(out, &format!("concept/{group}:{label}"), 256, 4096, move |n| concept_chain(n, carried, value, mixed));
        }
    }
    add(out, "concept/shared:value", 256, 4096, |n| shared(n, false));
    add(out, "concept/shared:validity", 256, 4096, |n| shared(n, true));
    for (validity, value, label) in [(false, false, "value_false"), (false, true, "value_true"), (true, false, "validity_false"), (true, true, "validity_true")] {
        add(out, &format!("concept/ambient:{label}"), 256, 4096, move |n| concept_ambient(n, validity, value));
    }
    add(out, "concept/scalar_bridge", 256, 4096, scalar_bridge);
    add(out, "concept/arithmetic:flat", 256, 4096, |n| arithmetic(n, false));
    add(out, "concept/arithmetic:nested", 4, 4096, |n| arithmetic(n, true));
    add(out, "requirement/work", 256, 4096, requirement);
    add(out, "supports/work:one_root", 256, 4096, |n| supports(n, true));
    add(out, "supports/work:consumers", 256, 4096, |n| supports(n, false));
    add(out, "supports/positive", 256, 4096, positive);
    add(out, "selection/scalar_defaults", 256, 4096, scalar_defaults);
    add(out, "packs/count", 256, 4096, count_work);
}
