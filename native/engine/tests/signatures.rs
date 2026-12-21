use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
use garns_engine::db::Db;
use garns_kernel::{FaultKind, Segment, Term, TermId};
use garns_syntax::Parser;

fn program(source: &str, check: impl FnOnce(&Db<'_>)) {
    let parser = Parser::embedded().unwrap();
    let docs = vec![("/p/main.garns".into(), parser.parse(source).unwrap_or_else(|_| panic!("syntax")).0)];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    let db = Db::new(core, 4096).unwrap();
    check(&db);
}

fn read(db: &Db<'_>, alias: &str) -> Result<TermId, (FaultKind, usize, usize)> {
    let symbol = db.core.symbols().find(|(_, s)| s.name == alias).unwrap().1;
    let body = after_token(symbol.origin.node().unwrap(), "=").unwrap();
    let at = db.site(body, symbol.members().unwrap());
    let result = db.resolve(at);
    assert_eq!(result, db.resolve(at));
    result.map(|term| db.unalias(term)).map_err(|(fault, site)| {
        let (line, column) = position(db.loc(site).at);
        (fault, line, column)
    })
}

#[test]
fn omitted_defaults_use_the_prefix_and_supplied_values_bypass_errors() {
    let source = r#"module Count[value A:Integer, value B:Integer=A+1, value C:Integer=B+A] {public alias Sum=C}
module Broken[value A:Integer=4/0] {public alias N=A}
module Test {
    public alias Omitted=Broken[].N
    public alias Supplied=Broken[7].N
    public alias Chained=Count[3].Sum
    public alias Override=Count[3,6].Sum
    public alias Seven=7
    public alias Nine=9
}"#;
    for reverse in [false, true] {
        program(source, |db| {
            let mut queries = ["Omitted", "Supplied", "Chained", "Override"];
            if reverse {
                queries.reverse();
            }
            for name in queries {
                let result = read(db, name);
                match name {
                    "Omitted" => assert!(matches!(result, Err((FaultKind::ConstantUnsupported, 2, _)))),
                    "Override" => assert_eq!(result.unwrap(), read(db, "Nine").unwrap()),
                    _ => assert_eq!(result.unwrap(), read(db, "Seven").unwrap()),
                }
            }
        });
    }
}

#[test]
fn public_defaults_precede_extra_defaults_in_the_supplied_family() {
    let source = r#"module Seed {}
module Actual[module Head,module Tail=Head] {}
alias Make[module Factory[module X=Seed]]=Factory[]
module Test {
    public alias Rebound=Make[Actual]
    public alias Direct=Actual[Seed,Seed]
}"#;
    program(source, |db| {
        assert_eq!(read(db, "Rebound").unwrap(), read(db, "Direct").unwrap());
    });
}

#[test]
fn member_signature_mismatch_rejects_the_specialization() {
    let source = r#"module Contract[public module Build[type T]] {}
module Supplied[public module Build[type A,type B]] {}
module Pair[type A,type B] {}
module Check[module M:Contract.Surface] {}
module Choose[module M] {public alias Result=Integer}
specialize[module M] module Choose[M] requires supports(Check[M]) {public alias Result=Text}
module Test {
    public alias Picked=Choose[Supplied[Pair]].Result
    public alias Fallback=Integer
}"#;
    program(source, |db| {
        assert_eq!(read(db, "Picked").unwrap(), read(db, "Fallback").unwrap());
    });
}

#[test]
fn a_fixed_signature_mismatch_remains_an_error() {
    let source = r#"module Pair[type A,type B] {}
module Check[module Make[type T]] {}
module Choose[module Make[type A,type B]] {public alias Result=Integer}
specialize[module Make[type A,type B]] module Choose[Make] requires supports(Check[Make]) {public alias Result=Text}
module Test {public alias Picked=Choose[Pair].Result}"#;
    program(source, |db| {
        assert!(matches!(read(db, "Picked"), Err((FaultKind::FamilySignature, 4, _))));
    });
}

#[test]
fn pending_expansions_keep_written_segments_and_check_known_prefixes() {
    let source = r#"module Count[value N:Integer,...Ys] {}
module Open[...Xs] {
    public alias Good=Count[2,Xs...,"tail"]
    public alias Wrong=Count["two",Xs...]
}
module Test {
    public alias Deferred=Open.Good
    public alias Reject=Open.Wrong
}"#;
    program(source, |db| {
        assert_eq!(read(db, "Reject"), Err((FaultKind::ConstantOperandType, 4, 30)));
        let term = read(db, "Deferred").unwrap();
        let Term::PendingApplication { segments, .. } = db.node(term) else { panic!("pending application") };
        assert!(matches!(segments.as_slice(), [Segment::Known(_), Segment::Pending(_), Segment::Known(_)]));
    });
}

#[test]
fn only_a_known_value_slot_can_type_an_empty_list() {
    let source = r#"module Count[value N:list[Integer],...Ys] {}
module Bag[...Xs] {}
module Test {
    public alias Typed=Count[[]]
    public alias Untyped=Bag[[]]
}"#;
    program(source, |db| {
        assert!(read(db, "Typed").is_ok());
        assert_eq!(read(db, "Untyped"), Err((FaultKind::PackElementUntyped, 5, 30)));
    });
}

#[test]
fn a_pack_stores_the_target_of_a_written_alias() {
    let source = r#"module Box[value Number:Integer] {}
module Bag[...Items] {}
module Test {
    public alias Item=Box[3]
    public alias Wrapped=Bag[Item]
    public alias Direct=Bag[Box[3]]
}"#;
    program(source, |db| {
        assert_eq!(read(db, "Wrapped").unwrap(), read(db, "Direct").unwrap());
    });
}

#[test]
fn a_known_excess_precedes_a_slot_kind_error_inside_a_probe() {
    let source = r#"module Seed {}
module Needs[type T] {}
module Choose[module M] {}
specialize[module M] module Choose[M] requires supports(Needs[M,M]) {}
module Test {public alias Check=Choose[Seed]}"#;
    program(source, |db| {
        assert!(matches!(read(db, "Check"), Err((FaultKind::Arity, 4, _))));
    });
}

#[test]
fn an_unrelated_pack_cannot_hide_an_explicit_excess() {
    let source = r#"module Needs[type T] {}
module Choose[...Items] {public alias Result=Integer}
specialize[...Items] module Choose[Items...] requires supports(Needs[Integer,Text,Items...]) {public alias Result=Text}
module Test {public alias Check=Choose[Boolean].Result; public alias Fallback=Integer}"#;
    program(source, |db| {
        assert!(matches!(read(db, "Check"), Err((FaultKind::Arity, 3, _))));
    });
    let dependent = source.replace("Integer,Text,Items...", "Integer,Items...");
    program(&dependent, |db| {
        assert_eq!(read(db, "Check").unwrap(), read(db, "Fallback").unwrap());
    });
}

#[test]
fn required_member_conditions_are_refused_after_matching_the_member() {
    let source = r#"module Required {public module Build[type T] requires evaluate(false) {}}
module Supplied {public module Build[type T] {}}
module Missing {}
module Need[module X:Required.Surface] {}
module Test {
    public alias Matching=Need[Supplied]
    public alias Absent=Need[Missing]
}"#;
    program(source, |db| {
        assert_eq!(read(db, "Matching"), Err((FaultKind::ConstantUnsupported, 6, 31)));
        let column = source.lines().nth(6).unwrap().find("Missing").unwrap() + 1;
        assert_eq!(read(db, "Absent"), Err((FaultKind::Constraint, 7, column)));
    });
    let unresolved = source.replace("evaluate(false)", "evaluate(NoSuchValue)");
    program(&unresolved, |db| {
        assert_eq!(read(db, "Matching"), Err((FaultKind::ConstantUnsupported, 6, 31)));
    });
    let plain = source.replace(" requires evaluate(false)", "");
    program(&plain, |db| {
        assert!(read(db, "Matching").is_ok());
    });
}

#[test]
fn a_substituted_member_signature_controls_binder_arity() {
    let source = r#"module Known {public module Inner[type A] {}}
module Choose[module M] {public alias Result=Integer}
specialize[module M] module Choose[M] requires supports(M.Inner[Integer,Text]) {public alias Result=Text}
module Test {public alias Check=Choose[Known].Result;public alias Fallback=Integer}"#;
    program(source, |db| {
        assert_eq!(read(db, "Check").unwrap(), read(db, "Fallback").unwrap());
    });
    for hard in ["Known.Inner[Integer,Text]", "M.Inner[Known.Inner[Integer,Text]]"] {
        let closed = source.replace("M.Inner[Integer,Text]", hard);
        program(&closed, |db| {
            assert!(matches!(read(db, "Check"), Err((FaultKind::Arity, 3, _))));
        });
    }
}
