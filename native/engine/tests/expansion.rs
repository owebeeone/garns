//! Cross-form checks run with the same session in both query orders.
use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
use garns_engine::db::Db;
use garns_kernel::{Category, FaultKind, Term};
use garns_syntax::Parser;

enum Expect<'a> {
    Equal(&'a str),
    Error(FaultKind),
    At(FaultKind, usize),
    Type,
    Pending,
}

fn check(program: &str, cases: &[(&str, Expect<'_>)]) {
    let parser = Parser::embedded().unwrap();
    let docs = vec![("/p/main.garns".into(), parser.parse(program).ok().expect("parse").0)];
    for reverse in [false, true] {
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
        let file = core.file_scopes().next().unwrap().1;
        let scope = core.symbol(core.lookup("Test", file).unwrap()).members().unwrap();
        let db = Db::new(core, 4096).unwrap();
        let query = |name: &str| {
            let alias = db.symbol(db.core.lookup(name, scope).unwrap());
            let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
            let site = db.site(rhs, alias.members().unwrap());
            let answer = db.resolve(site);
            assert_eq!(answer, db.resolve(site), "warm {name}");
            answer.map(|id| db.unalias(id))
        };
        for i in 0..cases.len() {
            let (name, expected) = &cases[if reverse { cases.len() - 1 - i } else { i }];
            let got = query(name);
            match expected {
                Expect::Equal(other) => assert_eq!(got, Ok(query(other).unwrap()), "{name}"),
                Expect::Error(kind) => assert_eq!(got.map_err(|(kind, _)| kind), Err(*kind), "{name}"),
                Expect::At(kind, column) => {
                    let (failure, site) = got.unwrap_err();
                    assert_eq!((failure, position(db.loc(site).at)), (*kind, (1, *column)), "{name}");
                    assert_eq!(db.store().instance_count(), 0);
                }
                Expect::Type => assert_eq!(db.store().category(got.unwrap()), Some(Category::Type), "{name}"),
                Expect::Pending => {
                    assert!(
                        matches!(
                            db.node(got.unwrap()),
                            Term::PendingApplication { .. } | Term::PendingPackIndex { .. }
                        ),
                        "{name}"
                    );
                }
            }
        }
    }
}

#[test]
fn explicit_and_builtin_indices_preserve_elements_and_pending_prefixes() {
    use Expect::{Equal, Error, Pending};
    check(
        "module Family[...Ts] {}
         module Pick[...Xs] {
             public alias Direct = Xs...[0]
             public alias Builtin = pack_element[0, Xs...]
             public alias Prefix = pack_element[0, 7, Xs...]
             public alias Suffix = pack_element[1, Xs..., Text, Integer]
             public alias Count = pack_length[Xs..., Text, Xs...]
             public alias FromPack = pack_element[Xs...]
             public alias Invalid = pack_element[true, Xs...]
         }
         module Test {
             public alias A=Pick[Family].Direct; public alias B=Pick[Family].Builtin
             public alias C=Pick[Family[]].Builtin; public alias D=Family[]
             public alias E=Pick[Family].Count; public alias Three=3
             public alias F=Pick[].Suffix; public alias Int=Integer
             public alias G=Pick[1, Text, Integer].FromPack
             public alias Seven=7; public alias Known=Pick.Prefix
             public alias H=Pick.Direct; public alias I=Pick.Builtin
             public alias J=Pick.Count; public alias K=Pick.Invalid
             public alias L=Pick[].Direct; public alias M=Pick[].Builtin
             public alias N=Pick[].FromPack
         }",
        &[
            ("A", Equal("B")),
            ("C", Equal("D")),
            ("E", Equal("Three")),
            ("F", Equal("Int")),
            ("G", Equal("Int")),
            ("Known", Equal("Seven")),
            ("H", Pending),
            ("I", Pending),
            ("J", Pending),
            ("K", Error(FaultKind::PackIndex)),
            ("L", Error(FaultKind::PackIndex)),
            ("M", Error(FaultKind::PackIndex)),
            ("N", Error(FaultKind::Arity)),
        ],
    );
}

#[test]
fn a_zip_selects_only_one_prefix_and_checks_all_known_lengths() {
    use Expect::{Equal, Error, Pending};
    check(
        "module Pair[type A, type B] {public alias Right=B}
         module Outer[...Xs] { public module Inner[...Ys] {
             public alias Nth=Pair[Xs,Ys]...[1].Right
             public alias Same=pack_element[1, Pair[Xs,Ys]...].Right
         }}
         module Test {
             public alias Selected=Outer[7, Text].Inner[8, Integer].Nth
             public alias Expected=Integer
             public alias Normal=Outer[Boolean, Text].Inner[Text, Integer].Same
             public alias Unequal=Outer[Text].Inner[Text, Integer].Nth
             public alias Broken=Outer[Text].Inner[Text, Integer].Same
             public alias Empty=Outer[].Inner[].Nth
             public alias Open=Outer[Text].Inner.Nth
         }",
        &[
            ("Selected", Equal("Expected")),
            ("Normal", Equal("Expected")),
            ("Unequal", Error(FaultKind::PackLengthMismatch)),
            ("Broken", Error(FaultKind::PackLengthMismatch)),
            ("Empty", Error(FaultKind::PackIndex)),
            ("Open", Pending),
        ],
    );
}

#[test]
fn indexed_zip_cannot_borrow_an_unrelated_pack() {
    use Expect::{Equal, Error};
    check(
        "module Triple[type A,type B,type C] {}
         module Outer[...Xs] {public module Inner[...Ys] {
             public alias Zip[...Zs]=Triple[Xs,Ys,Zs]...[0]
             public module Pick[...Zs] {public alias Result=Text}
             specialize[...Zs] module Pick[Zs...] requires supports(Zip[Zs...]) {public alias Result=Integer}
         }}
         module Test {
             public alias Fixed=Outer[Integer].Inner[Text,Text].Pick[Boolean].Result
             public alias Owned=Outer[Integer].Inner[Text].Pick[Boolean,Boolean].Result
             public alias Fallback=Text
             public alias Valid=Outer[Integer].Inner[Text].Pick[Boolean].Result
             public alias Selected=Integer
         }",
        &[
            ("Fixed", Error(FaultKind::PackLengthMismatch)),
            ("Owned", Equal("Fallback")),
            ("Valid", Equal("Selected")),
        ],
    );
}

#[test]
fn consecutive_indices_can_select_different_positions_of_the_same_pack() {
    check(
        "module M {public module Maker[type T] {public alias Result=T}}
         module Both[...Xs] {public alias Item=Xs...[0].Maker[Xs]...[1].Result}
         module Test {
             public alias First=Both[M,Integer].Item
             public alias Expected=Integer
         }",
        &[("First", Expect::Equal("Expected"))],
    );
}

#[test]
fn a_dependent_zip_failure_preserves_the_fixed_index_type_error() {
    check(
        "module Pair[type A, type B] {}
         module Outer[...As] {
             public module Pick[...Xs] {public alias Result=Text}
             specialize[...Xs] module Pick[Xs...] requires supports(Pair[As,Xs]...[true]) {
                 public alias Result=Integer
             }
         }
         module Test {public alias A=Outer[Boolean].Pick[Text,Text].Result}",
        &[("A", Expect::Error(FaultKind::PackIndex))],
    );
}

#[test]
fn a_later_index_cannot_change_ownership_of_an_earlier_member_failure() {
    check(
        "module Missing {}
         alias Pair[...Xs] = Xs...[0].Maker[Xs]...[1].Result
         module Pick[type T] {public alias Result=Text}
         specialize[type T] module Pick[T] requires supports(Pair[Missing,T]) {
             public alias Result=Integer
         }
         module Test {public alias A=Pick[Integer].Result}",
        &[("A", Expect::Error(FaultKind::Member))],
    );
}
#[test]
fn builtin_fixed_index_does_not_disappear_when_another_actual_fails() {
    check(
        "module Missing {}
         module Pick[module M] {public alias Result=Text}
         specialize[module M] module Pick[M] requires supports(pack_element[true,M.Missing]) {
             public alias Result=Integer
         }
         module Test {public alias A=Pick[Missing].Result}",
        &[("A", Expect::Error(FaultKind::PackIndex))],
    );
}
#[test]
fn builtin_and_direct_index_check_only_the_selected_compound_pattern() {
    check(
        "module Box[type A] {public alias Item=A}
         module Pick[...Xs] {
             public alias First=Box[Xs]...[1].Item
             public alias Second=pack_element[1, Box[Xs]...].Item
         }
         module Test {
             public alias A=Pick[7,Integer].First
             public alias B=Pick[7,Integer].Second
             public alias Expected=Integer
         }",
        &[("A", Expect::Equal("Expected")), ("B", Expect::Equal("Expected"))],
    );
}
#[test]
fn single_and_outer_indices_keep_independent_uses_of_a_pack() {
    check(
        "module Missing {}
         module Pair[type A, type B] {public alias Result=A}
         alias Both[...Xs] = Pair[Xs...[0].Maker,Xs]...[1].Result
         module Pick[type T] {public alias Result=Text}
         specialize[type T] module Pick[T] requires supports(Both[Missing,T]) {
             public alias Result=Integer
         }
         module Test {public alias A=Pick[Integer].Result}",
        &[("A", Expect::Error(FaultKind::Member))],
    );
}
#[test]
fn an_index_operand_is_outside_the_pattern_it_indexes() {
    check(
        "module Outer[...Xs] {
             public module Pick[...Is] {
                 public alias First=Xs...[Is]...[1]
                 public alias Second=pack_element[1, Xs...[Is]...]
             }
         }
         module Test {
             public alias A=Outer[Integer,Text].Pick[1,0].First
             public alias B=Outer[Integer,Text].Pick[1,0].Second
             public alias Expected=Integer
         }",
        &[("A", Expect::Equal("Expected")), ("B", Expect::Equal("Expected"))],
    );
}
#[test]
fn an_empty_prefix_decides_which_operand_is_the_index() {
    check(
        "module Pick[...Xs] {public alias Result=Text}
         specialize[...Xs] module Pick[Xs...] requires supports(pack_element[Xs...,true, Integer]) {
             public alias Result=Integer
         }
         module Test {
             public alias A=Pick[].Result
             public alias B=Pick[0].Result
             public alias Fallback=Text
             public alias Success=Integer
         }",
        &[("A", Expect::Equal("Fallback")), ("B", Expect::Equal("Success"))],
    );
}

#[test]
fn written_calls_fail_at_the_pack_element_even_under_supports() {
    use Expect::At;
    use FaultKind::{PackElementRuntime, SchedulerUnsupported};
    for (syntax, fault) in [
        ("Box()", PackElementRuntime),
        ("Missing()", PackElementRuntime),
        ("Box without {Key}", SchedulerUnsupported),
    ] {
        let base = "module Box {} module Bag[...Xs] {}";
        let direct = format!("{base} module Test {{alias A=Bag[{syntax}]}}");
        let probed = format!(
            "{base} module Pick[type T] {{}} specialize[type T] module Pick[T] \
             requires supports(Bag[{syntax}]) {{}} module Test {{alias A=Pick[Text]}}"
        );
        check(&direct, &[("A", At(fault, 61))]);
        check(&probed, &[("A", At(fault, 115))]);
    }
}

#[test]
fn both_optional_spellings_form_the_same_type_and_boolean_arguments_keep_their_values() {
    use Expect::{Equal, Error, Type};
    check(
        "module Bag[...Xs] {public alias First=Xs...[0]}
         module Required[type T] {public alias Item=T}
         module Test {
             alias P=Bag[optional Text].First
             alias G=Bag[optional[Text]].First
             alias F=Required[optional Text].Item
             alias Nested=Bag[optional optional Text].First
             alias Same=Bag[optional[optional[Text]]].First
             alias Bad=Bag[optional[Text,Integer]]
             alias Wrong=Bag[optional[7]]
             alias Yes=Bag[supports(true)].First
             alias No=Bag[evaluate(false)].First
             alias Good=true
             alias Other=false
         }",
        &[
            ("P", Type),
            ("G", Equal("P")),
            ("F", Equal("P")),
            ("Nested", Equal("Same")),
            ("Bad", Error(FaultKind::Arity)),
            ("Wrong", Error(FaultKind::ArgumentKind)),
            ("Yes", Equal("Good")),
            ("No", Equal("Other")),
        ],
    );
}

#[test]
fn a_runtime_index_call_is_hard_for_each_pack_spelling() {
    use Expect::Error;
    use FaultKind::PackElementRuntime;
    for index in ["Box()", "Missing()"] {
        let program = format!(
            "module Box {{}}
             module Bag[...Xs] {{
                 public alias Item=pack_element[{index}, Xs...]
                 public alias Direct=Xs...[{index}]
             }}
             module Test {{
                 alias A=Bag[Integer].Item
                 alias B=pack_element[{index},Integer]
                 alias C=Bag[Integer].Direct
                 alias D=pack_element[0,{index}]
             }}"
        );
        check(
            &program,
            &[
                ("A", Error(PackElementRuntime)),
                ("B", Error(PackElementRuntime)),
                ("C", Error(PackElementRuntime)),
                ("D", Error(PackElementRuntime)),
            ],
        );
    }
}

#[test]
fn distinguish_runtime_receivers_and_indices_from_type_and_constant_errors() {
    use Expect::At;
    use FaultKind::{ArgumentKind, IndexType, PackElementRuntime};
    for (declarations, element, fault, column) in [
        ("record Row {ids:list[Integer]}", "Row.ids[0]", PackElementRuntime, 78),
        ("record Row {ids:list[Integer]} alias Items=Row.ids", "Items[0]", PackElementRuntime, 98),
        ("record Row {id:Integer}", "[1,2][Row.id]", PackElementRuntime, 71),
        ("", "[1,2][f()]", PackElementRuntime, 48),
        (
            "record Row {id:Integer} resource Items of Row {catalogue by_id {}}",
            "Items.by_id[1]",
            PackElementRuntime,
            114,
        ),
        ("", "[1,2][true]", IndexType, 54),
        ("record Row {id:Integer}", "Row.id[0]", ArgumentKind, 77),
    ] {
        let program = format!("module Bag[...Xs] {{}} module Test {{{declarations} alias A=Bag[{element}]}}");
        check(&program, &[("A", At(fault, column))]);
    }
    check(
        "module Bag[...Xs] {public alias First=Xs...[0]}
         module Box[value N:Integer] {}
         module Test {
             alias A=Bag[[1,2][0]].First
             alias B=Bag[Box[0]].First
             alias One=1
             alias Bound=Box[0]
         }",
        &[("A", Expect::Equal("One")), ("B", Expect::Equal("Bound"))],
    );
}

#[test]
fn forwarded_tail_keeps_element_ownership_after_two_prefixes() {
    use Expect::{Equal, Error};
    check(
        "module Has {public alias Key=Integer}
         module Empty {}
         module Bag[...Xs] {public alias Pick=Xs...[2]}
         alias Front[...Ys]=Bag[Has,Ys...]
         alias Forward[type Skip,...Zs]=Front[Has,Zs...]
         module Choose[module M] {public alias Result=Text}
         specialize[module M] module Choose[M] requires supports(Forward[Integer,M,Has].Pick.Key) {
             public alias Result=Integer
         }
         module Fixed[module M] {}
         specialize[module M] module Fixed[M] requires supports(Forward[Integer,Empty,M].Pick.Key) {}
         module Test {
             public alias Owned=Choose[Empty].Result
             public alias FixedFailure=Fixed[Has]
             public alias Valid=Choose[Has].Result
             public alias Expected=Text
             public alias Selected=Integer
         }",
        &[
            ("Owned", Equal("Expected")),
            ("FixedFailure", Error(FaultKind::Member)),
            ("Valid", Equal("Selected")),
        ],
    );
}

#[test]
fn exact_pattern_observes_the_prefixed_tail_payload() {
    use Expect::{Equal, Error};
    check(
        "module Match[...Xs] {public alias Key=Text}
         specialize module Match[0,1,2] {}
         alias Front[...Ys]=Match[0,Ys...]
         alias Forward[value Skip:Integer,...Zs]=Front[1,Zs...]
         module Choose[value K:Integer] {public alias Result=Text}
         specialize[value K:Integer] module Choose[K] requires supports(Forward[2,K].Key) {
             public alias Result=Integer
         }
         module Fixed[value K:Integer] {}
         specialize[value K:Integer] module Fixed[K] requires supports(Forward[K,2].Key) {}
         module Test {
             public alias Owned=Choose[2].Result
             public alias FixedFailure=Fixed[2]
             public alias Valid=Choose[3].Result
             public alias Expected=Text
             public alias Selected=Integer
         }",
        &[
            ("Owned", Equal("Expected")),
            ("FixedFailure", Error(FaultKind::Member)),
            ("Valid", Equal("Selected")),
        ],
    );
}
