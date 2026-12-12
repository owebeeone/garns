//! End-to-end scalar checks on one linked session, repeating each query.
use garns_decl::{cst::after_token, declarations::Core};
use garns_engine::db::{Db, Scalar};
use garns_kernel::{FaultKind, TermId};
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
