//! Ordered union alternatives survive argument binding and member lookup.
use garns_decl::{cst::after_token, declarations::Core};
use garns_engine::db::Db;
use garns_kernel::{Category, FaultKind, Term};
use garns_syntax::Parser;

const PROGRAM: &str = "
module Bag[...Xs] { public alias First = Xs...[0] }
module Box[public type T] {}
module Generic[type X] { public alias Result = Bag[X|Text].First }
module type_union[...Xs] {}
module Left { public alias Item = Integer }
module Right { public alias Item = Text }
module Empty {}
module Test {
    public alias Packed = Bag[Integer|Text].First
    public alias Fixed = Box[Integer|Text].T
    public alias Bound = Generic[Integer].Result
    public alias Reversed = Bag[Text|Integer].First
    public alias Repeated = Bag[Integer|Text|Text].First
    public alias Other = Bag[Integer|Boolean].First
    public alias User = type_union[Integer, Text]
    public alias Mapped = Bag[Left|Right].First.Item
    public alias Applied = Bag[Box[Integer]|Box[Text]].First.T
    public alias Nested = Bag[Bag[Left|Right].First|Right].First.Item
    public alias Expected = Bag[Bag[Integer|Text].First|Text].First
    public alias Missing = Bag[Left|Empty].First.Item
    public alias Bad = Bag[Integer|Unknown].First
    record L {item:Integer}
    record R {item:Text}
    public alias Fields = Bag[L|R].First.item
    public alias FieldUnion = Bag[L.item|R.item].First
}";

#[test]
fn contextual_union_identity_and_lookup() {
    let parser = Parser::embedded().unwrap();
    let docs = vec![("/p/union.garns".into(), parser.parse(PROGRAM).ok().expect("parse").0)];
    for reverse in [false, true] {
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
        let file = core.file_scopes().next().unwrap().1;
        let scope = core.symbol(core.lookup("Test", file).unwrap()).members().unwrap();
        let constructor = core.type_union();
        assert_eq!(core.intrinsic(&core.symbol(constructor).name), None);
        assert_eq!(core.lookup(&core.symbol(constructor).name, scope), None);
        assert_ne!(core.lookup("type_union", scope).unwrap(), constructor);
        let db = Db::new(core, 4096).unwrap();
        let query = |name: &str| {
            let alias = db.symbol(db.core.lookup(name, scope).unwrap());
            let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
            let site = db.site(rhs, alias.members().unwrap());
            let answer = db.resolve(site);
            assert_eq!(answer, db.resolve(site), "warm {name}");
            answer.map(|id| db.unalias(id)).map_err(|(kind, _)| kind)
        };
        let mut same = ["Packed", "Fixed", "Bound", "Mapped", "Applied"];
        if reverse {
            same.reverse();
        }
        let union = query(same[0]).unwrap();
        let Term::Application { family, arguments, category: Category::Type } = db.node(union) else {
            panic!("expected union, got {:?}", db.node(union));
        };
        assert!(matches!(db.node(family), Term::Family { symbol, .. } if symbol == constructor));
        let alternatives = db.store().element(arguments, 0).unwrap();
        let Term::Pack(pack) = db.node(alternatives) else { panic!("expected alternatives") };
        assert_eq!(db.store().len(pack), 2);
        for (i, name) in ["Integer", "Text"].into_iter().enumerate() {
            let alt = db.store().element(pack, i).unwrap();
            assert!(
                matches!(db.node(alt), Term::Nominal { symbol, .. } if Some(symbol) == db.core.intrinsic(name))
            );
        }
        for name in same {
            assert_eq!(query(name), Ok(union), "{name}");
        }
        for name in ["Reversed", "Repeated", "Other", "User"] {
            let other = query(name).unwrap();
            assert_ne!(other, union, "{name}");
            assert!(!db.store().equivalent(other, union), "{name}");
        }
        let nested = query("Nested").unwrap();
        assert_eq!(nested, query("Expected").unwrap());
        let flat = query("Repeated").unwrap();
        assert!(!db.store().equivalent(nested, flat));
        assert_eq!(query("Fields").unwrap(), query("FieldUnion").unwrap());
        assert_eq!(query("Bad"), Err(FaultKind::Name));
        assert_eq!(query("Missing"), Err(FaultKind::Member));
    }
}

#[test]
fn substitute_each_alternative_of_a_dependent_union() {
    let parser = Parser::embedded().unwrap();
    let source = "
        module Generic[type A, type B] { public alias U = pack_element[0, A|Text|B] }
        module Closed { public alias U = pack_element[0, Integer|Text|Boolean] }";
    let docs = vec![("/p/union.garns".into(), parser.parse(source).ok().expect("parse").0)];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
    let file = core.file_scopes().next().unwrap().1;
    let db = Db::new(core, 4096).unwrap();
    let read = |name: &str| {
        let owner = db.symbol(db.core.lookup(name, file).unwrap());
        let alias = db.symbol(db.core.lookup("U", owner.members().unwrap()).unwrap());
        let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
        let site = db.site(rhs, alias.members().unwrap());
        (db.unalias(db.resolve(site).unwrap()), &owner.formals)
    };
    let (open, formals) = read("Generic");
    let (closed, _) = read("Closed");
    assert!(db.store().contains_dependent(open));
    assert!(!db.store().contains_dependent(closed));
    let mut bindings = garns_kernel::intern::map();
    for (&formal, name) in formals.iter().zip(["Integer", "Boolean"]) {
        let symbol = db.core.intrinsic(name).unwrap();
        let term = db.intern(Term::Nominal { symbol, category: Category::Type });
        bindings.insert(formal, term);
    }
    let result = db.store().substitute(open, &bindings).unwrap();
    assert_eq!(result, closed);
}

#[derive(Clone, Copy)]
enum Expect {
    Builtin(&'static str),
    Fault(FaultKind, &'static str),
}

fn check(parser: &Parser, source: &str, cases: &[(&str, Expect)]) {
    let docs = vec![("/p/union.garns".into(), parser.parse(source).ok().expect("parse").0)];
    let mut core = Core::new(parser, &docs).unwrap();
    core.link_all();
    assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
    let file = core.file_scopes().next().unwrap().1;
    let scope = core.symbol(core.lookup("Test", file).unwrap()).members().unwrap();
    let db = Db::new(core, 4096).unwrap();
    for &(name, expected) in cases.iter().chain(cases.iter().rev()) {
        let alias = db.symbol(db.core.lookup(name, scope).unwrap());
        let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
        let answer = db.resolve(db.site(rhs, alias.members().unwrap()));
        match expected {
            Expect::Builtin(builtin) => {
                let symbol = db.core.intrinsic(builtin).unwrap();
                let term = db.intern(Term::Nominal { symbol, category: Category::Type });
                assert_eq!(answer.map(|t| db.unalias(t)), Ok(term), "{name} in {source}");
            }
            Expect::Fault(kind, marker) => {
                let prefix = &source[..source.rfind(marker).unwrap()];
                let line = prefix.matches('\n').count() + 1;
                let col = prefix.rsplit('\n').next().unwrap().len() + 1;
                let error = answer.map_err(|(code, at)| (code, garns_decl::cst::position(db.loc(at).at)));
                assert_eq!(error, Err((kind, (line, col))), "{name} in {source}");
            }
        }
    }
}

#[test]
fn registration_uses_structural_patterns_for_type_constructors() {
    use Expect::Builtin;
    let parser = Parser::embedded().unwrap();
    for (parameters, pattern, actual, result) in [
        ("", "Integer|Text", "Integer|Text", "Integer"),
        ("[type T]", "T|Text", "Integer|Text", "T"),
        ("[type T]", "list[T]|Text", "list[Integer]|Text", "T"),
        ("", "optional Integer", "optional[Integer]", "Integer"),
        ("", "optional[Integer]", "optional Integer", "Integer"),
    ] {
        let source = format!(
            "module Pick[type X] {{public alias Answer=Boolean}}
             specialize{parameters} module Pick[{pattern}] {{public alias Answer={result}}}
             module Test {{alias A=Pick[{actual}].Answer; alias B=Pick[Text|Integer].Answer}}"
        );
        check(&parser, &source, &[("A", Builtin("Integer")), ("B", Builtin("Boolean"))]);
    }
}

const PRELUDE: &str = "
    module Empty {}
    module Has {public alias Item=Integer}
    module Broken {public alias Item=UnknownName}
    module Bag[...Xs] {public alias First=Xs...[0]}
    module Box[public type T] {}
    alias Id[type T]=T
    module OuterHas {public alias Child=Has}
    module OuterEmpty {public alias Child=Empty}
";

#[test]
fn only_the_missing_alternative_can_supply_a_member_failure() {
    use Expect::{Builtin, Fault};
    let parser = Parser::embedded().unwrap();
    let missing = Fault(FaultKind::Member, ".Item");
    let invalid = Fault(FaultKind::Name, "UnknownName");
    for (expression, argument, expected) in [
        ("Bag[M|Empty].First.Item", "Has", missing),
        ("Bag[Empty|M].First.Item", "Empty", missing),
        ("Bag[Has|M].First.Item", "Empty", Builtin("Text")),
        ("Box[M|Empty].T.Item", "Has", missing),
        ("Box[M|Has].T.Item", "Has", Builtin("Integer")),
        ("Id[M|Broken].Item", "Empty", invalid),
        ("Id[Broken|M].Item", "Empty", invalid),
        ("Id[M|OuterEmpty].Child.Item", "OuterHas", missing),
        ("Id[M|OuterHas].Child.Item", "OuterEmpty", Builtin("Text")),
        ("M.Missing[Integer|Text]", "Empty", Builtin("Text")),
        ("M.Missing[optional Integer]", "Empty", Builtin("Text")),
        ("M.Missing[Integer|Undef]", "Empty", Fault(FaultKind::Name, "Undef")),
    ] {
        let source = format!(
            "{PRELUDE}
             module Pick[module X] {{public alias Result=Text}}
             specialize[module M] module Pick[M] requires supports({expression}) {{public alias Result=Integer}}
             module Test {{alias A=Pick[{argument}].Result}}"
        );
        check(&parser, &source, &[("A", expected)]);
    }
}

#[test]
fn receiver_choice_affects_lookup_but_never_hides_an_independent_error() {
    use Expect::{Builtin, Fault};
    let parser = Parser::embedded().unwrap();
    let fallback = Builtin("Text");
    let selected = Builtin("Integer");
    let missing = Fault(FaultKind::Member, ".Item");
    let invalid = Fault(FaultKind::Name, "UnknownName");
    for (receiver, zero, one) in [
        ("pack_element[I,Has|Empty,Has|Has]", fallback, selected),
        ("Get[I,Has|Empty,Has|Has].At", fallback, selected),
        ("Get[I,Has|Empty,Has|Has].ViaBuiltin", fallback, selected),
        ("Box[pack_element[I,Empty|Empty,Has|Has]].T", fallback, selected),
        ("pack_element[0,Has|Empty,Has|Has]", missing, missing),
        ("Get[0,Has|Empty,Has|Has].At", missing, missing),
        ("pack_element[I,Empty|Broken,Has|Has]", invalid, selected),
        ("Get[I,Broken|Empty,Has|Has].At", invalid, selected),
        ("Source[I].U", fallback, selected),
        ("Source[0].U", missing, missing),
        ("Constant[I].U", missing, missing),
        ("Choice[I]", fallback, selected),
    ] {
        let source = format!(
            "{PRELUDE}
             module Get[value I:Integer,...Xs] {{
                 public alias At=Xs...[I]
                 public alias ViaBuiltin=pack_element[I,Xs...]
             }}
             module Source[value K:Integer] {{public alias U=Id[Has|Empty]}}
             specialize module Source[1] {{public alias U=Id[Has|Has]}}
             module Constant[value K:Integer] {{public alias U=Id[Has|Empty]}}
             alias Choice[value K:Integer]=Id[Has|Empty]
             specialize alias Choice[1]=Id[Has|Has]
             module Pick[value N:Integer] {{public alias Result=Text}}
             specialize[value I:Integer] module Pick[I] requires supports({receiver}.Item) {{
                 public alias Result=Integer
             }}
             module Test {{alias A=Pick[0].Result; alias B=Pick[1].Result}}"
        );
        check(&parser, &source, &[("A", zero), ("B", one)]);
    }
}
