//! R14, R18 and D-19. Exercise both consumers of the same shared answers.
use garns_decl::{cst::after_token, declarations::Core};
use garns_engine::db::Db;
use garns_kernel::{FaultKind, Term};
use garns_syntax::Parser;

#[derive(Debug, Eq, PartialEq)]
enum Expected {
    Pending,
    Error(FaultKind),
    ErrorAt(FaultKind, usize, usize),
    Named(&'static str),
}

fn check(source: &str, queries: &[(&str, Expected)]) {
    let parser = Parser::embedded().unwrap();
    let root = parser.parse(source).unwrap_or_else(|_| panic!("test syntax")).0;
    let docs = vec![("/main.garns".into(), root)];
    for reverse in [false, true] {
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        let db = Db::new(core, 4096).unwrap();
        let mut ordered = queries.iter().collect::<Vec<_>>();
        if reverse {
            ordered.reverse();
        }
        for _ in 0..2 {
            for &(name, expected) in &ordered {
                let symbol = db.core.symbols().find(|(_, s)| s.name == *name).unwrap().1;
                let site = db.site(
                    after_token(symbol.origin.node().unwrap(), "=").unwrap(),
                    symbol.members().unwrap(),
                );
                let answer = db.resolve(site);
                match (expected, answer) {
                    (Expected::Error(want), Err((got, _))) => assert_eq!(*want, got, "{name}"),
                    (Expected::ErrorAt(want, line, col), Err((got, at))) => {
                        let position = garns_decl::cst::position(db.loc(at).at);
                        assert_eq!((*want, (*line, *col)), (got, position), "{name}");
                    }
                    (Expected::Named(want), Ok(term)) => {
                        let Term::Nominal { symbol, .. } = db.node(db.unalias(term)) else {
                            panic!("expected nominal {want} for {name}")
                        };
                        assert_eq!(*want, db.symbol(symbol).name, "{name}");
                    }
                    (Expected::Pending, Ok(term)) => {
                        assert!(db.store().contains_dependent(term), "{name}");
                    }
                    _ => panic!("{name}: expected {expected:?}, got {answer:?}"),
                }
            }
        }
    }
}

#[test]
fn pending_entry_checks_candidates_and_only_reached_fallbacks() {
    use Expected::{Error, Pending};
    let program = "module Outer[value Flag:Boolean] {
        public module Pick[type T] requires all evaluate(Flag) requires evaluate(false) {}
        specialize module Pick[Text] {public alias Item=IllFormedBody}
        specialize[type T, value K:Integer=IllFormedDefault] module Pick[list[T]] {}
        public alias Candidate=Pick[Text].Item
        public alias Bad=Pick[list[Integer]]
        public alias Fallback=Pick[Integer]
    }
    module Test {
        public alias OpenCandidate=Outer.Candidate
        public alias OpenBad=Outer.Bad
        public alias OpenFallback=Outer.Fallback
        public alias Closed=Outer[false].Bad
    }";
    check(
        program,
        &[
            ("OpenCandidate", Pending),
            ("OpenBad", Error(FaultKind::Name)),
            ("OpenFallback", Error(FaultKind::NoSpecialization)),
            ("Closed", Error(FaultKind::TemplateRequirement)),
        ],
    );
}

#[test]
fn nested_probe_uses_interface_proof_without_lending_payload() {
    use Expected::{Error, Named};
    for (condition, want) in [("true", Error(FaultKind::Member)), ("N > 0", Named("Integer"))] {
        let program = format!("module Leaf[value N:Integer] requires evaluate({condition}) {{}}
            module Mid[value M:Integer] {{public alias Present=Text}}
            specialize[value K:Integer] module Mid[K] requires supports(Leaf[K]) {{}}
            module Outer[value M:Integer] {{public alias Result=Integer}}
            specialize[value K:Integer] module Outer[K] requires supports(Mid[K].Present) {{public alias Result=Text}}
            module Test {{
                public alias Bound=Outer[1].Result
                public alias Direct=Mid[1].Present
            }}");
        check(&program, &[("Bound", want), ("Direct", Error(FaultKind::Member))]);
    }
}

#[test]
fn candidate_does_not_own_an_inherited_flag() {
    use Expected::{Error, Named, Pending};
    let program = "module Outer[value Flag:Boolean] {
        public module Leaf[type T] requires all evaluate(Flag) {}
        public module Pick[type T] {public alias Item=Integer}
        specialize[type U] module Pick[U] requires supports(Leaf[U]) {public alias Item=Text}
        public alias Result=Pick[Integer].Item
    }
    module Test {
        public alias Unknown=Outer.Result
        public alias Valid=Outer[true].Result
        public alias Invalid=Outer[false].Result
    }";
    check(
        program,
        &[("Unknown", Pending), ("Valid", Named("Text")), ("Invalid", Error(FaultKind::TemplateRequirement))],
    );
}

#[test]
fn exhausted_requirement_combines_rejections_and_false_fallback() {
    use Expected::{Error, Named};
    let program = "module Need[value A:Integer,value B:Integer] requires evaluate(B > 0) {}
        specialize[value X:Integer,value Y:Integer] module Need[X,Y] requires evaluate(X > 0) {}
        module Choose[value A:Integer,value B:Integer] {public alias Result=Text}
        specialize[value X:Integer,value Y:Integer] module Choose[X,Y] requires supports(Need[X,Y]) {public alias Result=Integer}
        module Test {
            public alias Closed=Need[0,0]
            public alias Both=Choose[0,0].Result
        }";
    for arguments in ["X,0", "0,Y"] {
        let source = program.replace("supports(Need[X,Y])", &format!("supports(Need[{arguments}])"));
        check(&source, &[("Closed", Error(FaultKind::NoSpecialization)), ("Both", Named("Text"))]);
    }
}

#[test]
fn condition_modes_are_checked_even_on_the_short_circuited_side() {
    let program = "module Filter[type T] requires evaluate(true) or false {}
        module Test {public alias Invalid=Filter[Text]}";
    check(program, &[("Invalid", Expected::Error(FaultKind::ConstantInvalidValue))]);
}

#[test]
fn nested_modes_cannot_act_as_scalar_expressions() {
    let program = "module Inner[type T] {}
        module Twice[type T] requires evaluate(evaluate(true)) {}
        module Nested[type T] requires evaluate(supports(Inner[T])) {}
        module Test {public alias First=Twice[Integer]; public alias Second=Nested[Integer]}";
    check(
        program,
        &[
            ("First", Expected::Error(FaultKind::ConstantUnsupported)),
            ("Second", Expected::Error(FaultKind::ConstantUnsupported)),
        ],
    );
}

#[test]
fn declared_constructor_projects_only_the_selected_argument() {
    use Expected::{Error, Named};
    let program = "module Types {public type Wrapped[type T,module Other]=list[T]}
        module Missing {}
        module Unlist[type T] {}
        specialize[type X] module Unlist[list[X]] {public alias Element=X}
        module Choose[type T,module M] {public alias Result=Integer}
        specialize[type T,module M] module Choose[T,M] requires supports(Unlist[Types.Wrapped[T,M]].Element.Key) {public alias Result=Text}
        module Test {public alias Pick=Choose[Integer,Missing].Result}";
    check(program, &[("Pick", Named("Integer"))]);
    let fixed = program.replace("Wrapped[T,M]", "Wrapped[Integer,M]");
    check(&fixed, &[("Pick", Error(FaultKind::Member))]);
}

#[test]
fn pending_truth_precedes_a_later_deciding_operand() {
    use Expected::{Error, Pending};
    let program = "module Outer[value Flag:Boolean] {
            public module Filter[type T] requires evaluate(Flag) and evaluate(false) {}
            public alias Instance=Filter[Text]
        }
        module Test {
            public alias Open=Outer.Instance
            public alias Bound=Outer[true].Instance
        }";
    check(program, &[("Open", Pending), ("Bound", Error(FaultKind::TemplateRequirement))]);
}

#[test]
fn forwarded_lists_read_only_the_queried_element() {
    use Expected::{Error, Named};
    for argument in ["VALUE", "Identity[VALUE]", "Box[VALUE].Item"] {
        let source = "alias Identity[value T:list[Integer]]=T
            module Box[value T:list[Integer]] {public alias Item=T}
            module Zero {public alias N=(0)}
            module Need[value Items:list[Integer]] requires evaluate(Items[0] > 0) {}
            module Choose[module M] {public alias Result=Integer}
            specialize[module M] module Choose[M] requires supports(Need[ARG]) {public alias Result=Text}
            module Test {public alias Check=Choose[Zero].Result}";
        let source = source.replace("ARG", argument);
        check(&source.replace("VALUE", "[0,M.N]"), &[("Check", Error(FaultKind::TemplateRequirement))]);
        check(&source.replace("VALUE", "[M.N,0]"), &[("Check", Named("Integer"))]);
    }
}

#[test]
fn forwarded_modules_read_only_the_queried_binding() {
    use Expected::{Error, Named};
    for argument in ["VALUE", "Identity[VALUE]", "Box[VALUE].Item"] {
        let source = "alias Identity[module T]=T
            module Box[module T] {public alias Item=T}
            module Missing {}
            module Pair[module X,module Y] {public alias Key=Y.Key}
            module Need[module Item] requires supports(Item.Key) {}
            module Choose[module M] {public alias Result=Integer}
            specialize[module M] module Choose[M] requires supports(Need[ARG]) {public alias Result=Text}
            module Test {public alias Check=Choose[Missing].Result}";
        let source = source.replace("ARG", argument);
        check(
            &source.replace("VALUE", "Pair[M,Missing]"),
            &[("Check", Error(FaultKind::TemplateRequirement))],
        );
        check(&source.replace("VALUE", "Pair[Missing,M]"), &[("Check", Named("Integer"))]);
    }
}

#[test]
fn alias_of_an_application_keeps_the_written_family_closed() {
    let source = "alias Identity[module T]=T
        module Present {}
        module Holder[module V] {}
        module Selected[module T] {}
        specialize[module V] module Selected[Holder[V]] {}
        module Need[module T] requires supports(Selected[T].Key) {}
        module Choose[module M] {}
        specialize[module M] module Choose[M] requires supports(Need[Identity[Holder[M]]]) {}
        module Test {public alias Check=Choose[Present]}";
    check(source, &[("Check", Expected::Error(FaultKind::TemplateRequirement))]);
}

#[test]
fn an_inner_probe_keeps_the_diagnostic_it_selected() {
    use Expected::ErrorAt;
    let program = "module Empty {}
module Pair[...Items] {}
module Inner[module X] {}
specialize[module X] module Inner[X] requires supports(Pair[X.Missing, FAULT]) {}
module Outer[module M] {}
specialize[module M] module Outer[M] requires supports(Pair[M.Other, Inner[M]]) {}
module Reverse[module M] {}
specialize[module M] module Reverse[M] requires supports(Pair[Inner[M], M.Other]) {}
module Mixed[module M] {}
specialize[module M] module Mixed[M] requires evaluate(M.Other) and supports(Inner[M]) {}
module Test {
    public alias Direct=Inner[Empty]
    public alias Later=Outer[Empty]
    public alias Earlier=Reverse[Empty]
    public alias BooleanGuard=Mixed[Empty]
}";
    for (fault, kind, column) in [("Empty.Bad", FaultKind::Member, 77), ("UnknownName", FaultKind::Name, 72)]
    {
        check(
            &program.replace("FAULT", fault),
            &[
                ("Direct", ErrorAt(kind, 4, column)),
                ("Later", ErrorAt(kind, 4, column)),
                ("Earlier", ErrorAt(kind, 4, column)),
                ("BooleanGuard", ErrorAt(kind, 4, column)),
            ],
        );
    }
}

#[test]
fn projecting_an_ordinary_failure_onto_literals_does_not_close_it() {
    let source = "module Empty {}
module Inner[module X,module Y] {}
specialize[module X,module Y] module Inner[X,Y] requires evaluate(X.Missing==1) and evaluate(UnknownName==1) and evaluate(Y.Another==1) {}
module Outer[module M] {}
specialize[module M] module Outer[M] requires supports(Inner[Empty,Empty]) {}
module Test {public alias A=Outer[Empty]}";
    for args in ["Empty,Empty", "Empty,M", "M,Empty", "M,M"] {
        let program = source.replace("Inner[Empty,Empty]", &format!("Inner[{args}]"));
        let want = if args.starts_with("Empty") {
            Expected::ErrorAt(FaultKind::Member, 3, 68)
        } else {
            Expected::ErrorAt(FaultKind::Name, 3, 94)
        };
        check(&program, &[("A", want)]);
    }
}
