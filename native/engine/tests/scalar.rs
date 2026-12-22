//! End-to-end scalar checks on one linked session, repeating each query.
use garns_decl::{cst::after_token, declarations::Core};
use garns_engine::db::{Db, Scalar};
use garns_kernel::{FaultKind, Term, TermId};
use garns_syntax::Parser;

fn inspect(program: &str, check: impl FnOnce(&Db<'_>)) {
    let parser = Parser::embedded().expect("grammar");
    let syntax = parser.parse(program).unwrap_or_else(|_| panic!("syntax")).0;
    let docs = vec![("/p/main.garns".into(), syntax)];
    let mut core = Core::new(&parser, &docs).expect("declarations");
    core.link_all();
    let db = Db::new(core, 256).expect("session");
    check(&db);
}

fn resolve(db: &Db<'_>, name: &str) -> Result<TermId, FaultKind> {
    let alias = db.core.symbols().find(|(_, s)| s.name == name).unwrap().1;
    let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
    let site = db.site(rhs, alias.members().unwrap());
    let result = db.resolve(site);
    assert_eq!(result, db.resolve(site));
    result.map(|term| db.unalias(term)).map_err(|(kind, _)| kind)
}

#[test]
fn exact_integers_and_nested_arithmetic_keep_the_same_identity() {
    let source = r#"module Test {
        public alias A=9223372036854775808 + 2*3
        public alias B=9223372036854775814
        public alias C=9223372036854775814-9223372036854775808
        public alias D="e" + "́"
        public alias E="é"
    }"#;
    inspect(source, |db| {
        let wide = resolve(db, "A").unwrap();
        assert_eq!(db.scalar(wide).unwrap().integer_text().as_deref(), Some("9223372036854775814"));
        assert_eq!(resolve(db, "B"), Ok(wide));
        assert_eq!(db.scalar(resolve(db, "C").unwrap()), Some(Scalar::Int(6)));
        assert_eq!(resolve(db, "D").unwrap(), resolve(db, "E").unwrap());
    });
}

#[test]
fn empty_lists_keep_their_context_and_nested_elements_survive_indexing() {
    inspect(
        "module Box[public type T, public value Items:list[T] = []] {}
         module Test {
             public alias A=Box[Integer].Items
             public alias B=Box[Text,[]].Items
             public alias C=Box[Integer,[]].Items
             public alias D=[[1],[2,3]][1][1]
             public alias E=[[1], [true]]
         }",
        |db| {
            let a = resolve(db, "A").unwrap();
            let b = resolve(db, "B").unwrap();
            assert_eq!(db.scalar(a), Some(Scalar::List(vec![])));
            assert_ne!(a, b);
            assert!(!db.store().equivalent(a, b));
            assert_eq!(resolve(db, "C"), Ok(a));
            let Term::Constant { ty, .. } = db.node(a) else { panic!("constant") };
            assert!(matches!(db.node(ty), Term::Application { .. }));
            assert_eq!(db.scalar(resolve(db, "D").unwrap()), Some(Scalar::Int(3)));
            assert_eq!(resolve(db, "E"), Err(FaultKind::ConstantOperandType));
        },
    );
}

#[test]
fn empty_and_noninteger_indexes_are_distinct_from_bad_bounds() {
    let source = r#"module Test {
        public alias A=[1][]
        public alias B=[1][true]
        public alias C=[1][-1]
        public alias D=[1][1]
        public alias E="ab"[0]
    }"#;
    inspect(source, |db| {
        for (name, kind) in [
            ("A", FaultKind::IndexEmpty),
            ("B", FaultKind::IndexType),
            ("C", FaultKind::ConstantInvalidValue),
            ("D", FaultKind::ConstantInvalidValue),
            ("E", FaultKind::ConstantOperandType),
        ] {
            assert_eq!(resolve(db, name), Err(kind), "{name}");
        }
    });
}

#[test]
fn decisive_booleans_and_fixed_scalar_failures_skip_a_cyclic_suffix() {
    let source = r#"module Test {
        public alias Loop=Loop
        public alias A=1+"bad"+Loop
        public alias B=true or Loop
        public alias C=false implies Loop
        public alias D=false and Loop
        public alias E=false or true and false
    }"#;
    inspect(source, |db| {
        assert_eq!(resolve(db, "A"), Err(FaultKind::ConstantOperandType));
        for (name, expected) in [("B", true), ("C", true), ("D", false), ("E", false)] {
            assert_eq!(db.scalar(resolve(db, name).unwrap()), Some(Scalar::Bool(expected)));
        }
        assert_eq!(resolve(db, "Loop"), Err(FaultKind::AliasCycle));
    });
}

#[test]
fn transparent_list_types_supply_the_canonical_scalar_identity() {
    inspect(
        "module Types {
            public type Number = Integer
            public type Numbers = list[Number]
         }
         module Box[public type T, public value Items:T] {}
         module Test {
             public alias A=Box[Types.Numbers,[]].Items
             public alias B=Box[list[Integer],[]].Items
             public alias C=Box[list[Types.Number],[]].Items
             public alias D=Box[list[Types.Numbers],[]].Items
             public alias E=Box[list[list[Integer]],[]].Items
         }",
        |db| {
            let canonical = resolve(db, "B").unwrap();
            assert_eq!(resolve(db, "A"), Ok(canonical));
            assert_eq!(resolve(db, "C"), Ok(canonical));
            assert_eq!(resolve(db, "D").unwrap(), resolve(db, "E").unwrap());
        },
    );
}

#[test]
fn nested_conditions_fail_at_the_description_site() {
    for mode in ["evaluate", "supports"] {
        let program = format!(
            "module Pick[type T] {{}} specialize[type T] module Pick[T] requires supports({mode}(true)) {{}} module Test {{alias A=Pick[Text]}}"
        );
        inspect(&program, |db| {
            let alias = db.core.symbols().find(|(_, s)| s.name == "A").unwrap().1;
            let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
            let site = db.site(rhs, alias.members().unwrap());
            let (kind, at) = db.resolve(site).unwrap_err();
            assert_eq!(kind, FaultKind::SchedulerUnsupported, "{mode}");
            assert_eq!(garns_decl::cst::position(db.loc(at).at), (1, 76), "{mode}");
            assert_eq!(db.resolve(site), Err((kind, at)));
        });
    }
}

#[test]
fn constant_concatenation_joins_normalized_text_only() {
    let source = r#"module Test {
        public alias Prefix = "e"
        public alias Joined = Prefix ++ "́" ++ "" ++ "!"
        public alias Expected = "é!"
        public alias Same = "a" ++ "b" == "ab"
        public alias BadLeft = 0 ++ "a"
        public alias BadRight = "a" ++ false
        public alias Integers = 1 ++ 2
        public alias Lists = ["a"] ++ ["b"]
        public alias BadSuffix = "a" ++ "b" ++ 1
        public alias Missing = "a" ++ unknown
    }"#;
    inspect(source, |db| {
        let expected = resolve(db, "Expected").unwrap();
        assert_eq!(resolve(db, "Joined"), Ok(expected));
        assert_eq!(db.scalar(resolve(db, "Same").unwrap()), Some(Scalar::Bool(true)));
        for name in ["BadLeft", "BadRight", "Integers", "Lists", "BadSuffix"] {
            assert_eq!(resolve(db, name), Err(FaultKind::ConstantOperandType), "{name}");
        }
        assert_eq!(resolve(db, "Missing"), Err(FaultKind::Name));
    });
}
