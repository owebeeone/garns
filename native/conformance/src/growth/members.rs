//! Argument values `work` :179, formal members `chain` :298, member values `chain`
//! :282, pack expressions (`guarded_tail` :408, `last_element`, `expansion_support`,
//! `non_deduced`, `repeated_certification` :489), structural paths (`written_support`
//! :487, `captured_module_support`, `nested_tail` :500, `fanout_with`, `chain`, `walk`),
//! written constructors `work` :126 and `selection_records.rs` `rejection_work` :140.
//! Except where noted, the driver queries the expected alias and then the subject.

use super::{Generator, Program, add, names, seq};

const SUM: &str = "module Sum[...Xs];
    specialize module Sum[] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Sum[H, T...] { public alias Result = H + Sum[T...].Result }";
const COUNT: &str = "module Count[...Xs];
    specialize module Count[] { public alias Result = 0 }
    specialize[type H, ...Tail] module Count[H, Tail...] { public alias Result = Count[Tail...].Result + 1 }";
const TUPLE: &str = "module Tuple[...Items] {}";
const LEN: &str = "
    module Len[module X];
    specialize module Len[Tuple[]] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Len[Tuple[H, T...]] { public alias Result = Len[Tuple[T...]].Result + 1 }";
const READER: &str = "module ReadOption[value Key:Text, value Default, ...Options];
    specialize[value Key:Text, value Default] module ReadOption[Key, Default] { public alias Count = 0; public alias Value = Default }
    specialize[value Key:Text, value Default, module Head, ...Tail]
    module ReadOption[Key, Default, Head, Tail...] requires evaluate(Head.Key == Key) {
        public alias Count = 1 + ReadOption[Key, Default, Tail...].Count
        public alias Value = Head.Value
    }
    specialize[value Key:Text, value Default, module Head, ...Tail]
    module ReadOption[Key, Default, Head, Tail...] requires evaluate(Head.Key != Key) {
        public alias Count = ReadOption[Key, Default, Tail...].Count
        public alias Value = ReadOption[Key, Default, Tail...].Value
    }
    module Schema[value V:Text] { public alias Key = \"schema\"; public alias Value = V }
    module Prefix[value V:Text] { public alias Key = \"prefix\"; public alias Value = V }";
const LIBRARY: &str = "module Tuple[...Items] {}
    module Len[module X];
    specialize module Len[Tuple[]] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Len[Tuple[H, T...]] { public alias Result = Len[Tuple[T...]].Result + 1 }
    module Box[type T] {}";

fn numbers(size: usize) -> String {
    seq(1..size + 1, |i| i.to_string(), ", ")
}

/// The expected alias, then the subject `A`, both `stated`.
fn pair(source: String, expected: &str, stated: impl ToString) -> Program {
    let stated = stated.to_string();
    Program::new(source).q(expected, &stated).q("A", &stated)
}

/// Each `A{i}` must resolve.
fn arguments(count: usize) -> Program {
    let mut source = String::from(
        "module Pair[value N:Integer, value M:Integer = N * 2, value P:Integer = M + N] requires evaluate(P > N) { public alias R = P }
        module Use[value K:Integer] requires evaluate(true) { public alias R = 0 }
        specialize[value K:Integer] module Use[K] requires supports(Pair[K + 1]) { public alias R = Pair[K + 1].R }
        module Test {\n",
    );
    source.push_str(&seq(0..count, |i| format!("public alias A{i} = Use[{i}].R\n"), ""));
    source.push('}');
    Program::new(source).all(names("A", count, false), "ok")
}

fn formal_chain(size: usize) -> Program {
    let options = seq(0..size, |i| format!("Prefix[\"p{i}\"]"), ", ");
    let source = format!("{READER}\nmodule Test {{ public alias A = ReadOption[\"schema\", \"none\", {options}].Value; public alias E = \"none\" }}");
    pair(source, "E", "\"none\"")
}

fn member_chain(size: usize, sum: bool) -> Program {
    let (family, name, items) = if sum { (SUM, "Sum", vec!["1"; size].join(", ")) } else { (COUNT, "Count", vec!["Integer"; size].join(", ")) };
    pair(format!("{family}\nmodule Test {{ public alias A = {name}[{items}].Result; public alias N = {size} }}"), "N", size)
}

fn guarded_tail(size: usize) -> Program {
    let source = format!("module Count[...Xs];
        specialize module Count[] {{ public alias Result = 0 }}
        specialize[value H:Integer, ...T] module Count[H, T...] requires evaluate(pack_length[T...] >= 0) {{ public alias Result = Count[T...].Result + 1 }}
        module Test {{ public alias A = Count[{}].Result; public alias N = {size} }}", numbers(size));
    pair(source, "N", size)
}

fn last_element(size: usize) -> Program {
    let source = format!("module Last[...Xs] {{ public alias Result = Text }}
        specialize[value H:Integer, ...T] module Last[H, T...] requires evaluate(pack_element[pack_length[T...] - 1, T...] == {size}) {{ public alias Result = Integer }}
        module Test {{ public alias A = Last[{}].Result; public alias I = Integer }}", numbers(size));
    pair(source, "I", "Integer")
}

fn expansion_support(size: usize) -> Program {
    let source = format!("{SUM}
        module Use[...Xs] {{ public alias Result = Text }}
        specialize[...Xs] module Use[Xs...] requires supports(Sum[Xs...]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[{}].Result; public alias I = Integer }}", numbers(size));
    pair(source, "I", "Integer")
}

fn non_deduced(size: usize) -> Program {
    let pattern = seq(1..size, |i| format!("K + {i}"), ", ");
    let source = format!("module Off[...Xs] {{ public alias Result = Text }}
        specialize[value K:Integer, ...Rest] module Off[K, {pattern}, Rest...] {{ public alias Result = Integer }}
        module Test {{ public alias A = Off[{}, Text].Result; public alias I = Integer }}", numbers(size));
    pair(source, "I", "Integer")
}

fn repeated_certification(size: usize) -> Program {
    let uses = seq(0..size, |i| format!("pack_element[{i}, Ys...] > 0"), " and ");
    let source = format!("module Holder[...Ys] {{
            public module P[...Xs] {{ public alias Result = Text }}
            specialize[type H, ...Xs] module P[H, Xs...] requires evaluate({uses}) {{ public alias Result = Integer }}
            public alias Result = P[Integer].Result
        }}
        module Test {{ public alias A = Holder[{}].Result; public alias I = Integer }}", numbers(size));
    pair(source, "I", "Integer")
}

fn written_support(size: usize) -> Program {
    let items = vec!["Integer"; size - 1].join(", ");
    let source = format!("{COUNT}
        module Use[type K] {{ public alias Result = Text }}
        specialize[type K] module Use[K] requires supports(Count[K, {items}]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[Text].Result; public alias I = Integer }}");
    pair(source, "I", "Integer")
}

fn nested_tail(size: usize) -> Program {
    let source = format!(
        "{TUPLE}{LEN}
        module Test {{ public alias A = Len[Tuple[{}]].Result; public alias N = {size} }}",
        numbers(size)
    );
    pair(source, "N", size)
}

fn captured_module_support(size: usize) -> Program {
    let source = format!("{TUPLE}{LEN}
        module Use[module M] {{ public alias Result = Text }}
        specialize[module M] module Use[M] requires supports(Len[M]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[Tuple[{}]].Result; public alias I = Integer }}", numbers(size));
    pair(source, "I", "Integer")
}

/// `I` (or `T` when every parent rejects), then `A0..`.
fn fanout(size: usize, reject: bool) -> Program {
    let mut source = format!(
        "{TUPLE}
        module Chk[module X];
        specialize module Chk[Tuple[{}]] {{ public alias Result = Integer }}\n",
        numbers(size)
    );
    let mut aliases = String::new();
    for j in 0..size {
        source += &format!("module F{j}[module M] {{ public alias Result = Text }}
            specialize[module M] module F{j}[M] requires supports(Chk[M]) {{ public alias Result = Integer }}\n");
        aliases += &format!("public alias A{j} = F{j}[TT].Result; ");
    }
    let actual = if reject { format!("{}, 0", numbers(size - 1)) } else { numbers(size) };
    source += &format!("module Test {{ public alias TT = Tuple[{actual}]; public alias I = Integer; public alias T = Text; {aliases} }}");
    let (expected, stated) = if reject { ("T", "Text") } else { ("I", "Integer") };
    Program::new(source).q(expected, stated).all(names("A", size, false), stated)
}

fn support_chain(size: usize) -> Program {
    let mut source = format!(
        "{TUPLE}
        module C0[module X];
        specialize module C0[Tuple[{}]] {{ public alias Result = Integer }}\n",
        numbers(size)
    );
    for k in 1..=size {
        source += &format!("module C{k}[module M] {{ public alias Result = Text }}
            specialize[module M] module C{k}[M] requires supports(C{}[M]) {{ public alias Result = Integer }}\n", k - 1);
    }
    source += &format!("module Test {{ public alias A = C{size}[Tuple[{}]].Result; public alias I = Integer }}", numbers(size));
    pair(source, "I", "Integer")
}

fn walk(size: usize) -> Program {
    let source = format!("module Walk[...Xs];
        specialize module Walk[] {{ public alias Result = Integer }}
        specialize[value H:Integer, ...T] module Walk[H, T...] requires supports(Walk[T...]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Walk[{}].Result; public alias I = Integer }}", numbers(size));
    pair(source, "I", "Integer")
}

fn written_constructor(size: usize) -> Program {
    let items = seq(1..size, |i| i.to_string(), ", ");
    let source = format!(
        "{LIBRARY}
        module Use[value K] {{ public alias Result = Text }}
        specialize[value K] module Use[K] requires supports(Len[Tuple[K, {items}]]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[0].Result; public alias I = Integer }}"
    );
    pair(source, "I", "Integer")
}

/// `A`, `I`, `B`, `A`.
fn rejection(count: usize) -> Program {
    let mut source = String::from("module F[value N:Integer] {}\n");
    source.push_str(&seq(0..count, |v| format!("specialize module F[{v}] {{}}\n"), ""));
    source.push_str("module Choose[value N:Integer] {public alias R=Integer}\n\
        specialize[value N:Integer] module Choose[N] requires supports(F[N].Missing) {public alias R=Text}\n\
        module Test {public alias A=Choose[-1].R; public alias B=Choose[-1].R; public alias I=Integer}");
    Program::new(source).q("A", "Integer").q("I", "Integer").q("B", "Integer").q("A", "Integer")
}

pub(super) fn add_all(out: &mut Vec<Generator>) {
    add(out, "argument_values/work", 64, 4096, arguments);
    add(out, "formal_members/chain", 64, 4096, formal_chain);
    add(out, "member_values/chain:type", 256, 4096, |n| member_chain(n, false));
    add(out, "member_values/chain:sum", 256, 4096, |n| member_chain(n, true));
    add(out, "pack_expressions/guarded_tail", 256, 4096, guarded_tail);
    add(out, "pack_expressions/last_element", 256, 4096, last_element);
    add(out, "pack_expressions/expansion_support", 256, 4096, expansion_support);
    add(out, "pack_expressions/non_deduced", 256, 4096, non_deduced);
    add(out, "pack_expressions/repeated_certification", 64, 4096, repeated_certification);
    add(out, "structural_paths/written_support", 256, 4096, written_support);
    add(out, "structural_paths/captured_module_support", 256, 4096, captured_module_support);
    add(out, "structural_paths/nested_tail", 256, 4096, nested_tail);
    add(out, "structural_paths/fanout", 64, 4096, |n| fanout(n, false));
    add(out, "structural_paths/fanout:reject", 64, 4096, |n| fanout(n, true));
    add(out, "structural_paths/chain", 64, 4096, support_chain);
    add(out, "structural_paths/walk", 64, 4096, walk);
    add(out, "written_constructors/work", 64, 4096, written_constructor);
    add(out, "selection_records/rejection_work", 64, 4096, rejection);
}
