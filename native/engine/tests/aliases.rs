//! Applications keep the selected alias body and its caller-local evidence.
use garns_decl::{cst::after_token, declarations::Core};
use garns_engine::{catalogue::Site, db::Db};
use garns_kernel::{FaultKind, Term, TermId};
use garns_syntax::Parser;

fn session(source: &str, check: impl FnOnce(&Db<'_>)) {
    let parser = Parser::embedded().unwrap();
    let docs =
        [("/p/main.garns".into(), parser.parse(source).unwrap_or_else(|_| panic!("invalid source")).0)];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    let db = Db::new(core, 4096).unwrap();
    check(&db);
}

fn resolve(db: &Db<'_>, name: &str) -> Result<TermId, (FaultKind, Site)> {
    let file = db.core.file_scopes().next().unwrap().1;
    let scope = db.symbol(db.core.lookup("Test", file).unwrap()).members().unwrap();
    let alias = db.symbol(db.core.names(scope).get(name).unwrap());
    let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
    db.resolve(db.site(rhs, alias.members().unwrap()))
}

#[test]
fn applied_aliases_keep_the_selected_body_and_inner_application() {
    let source = "alias Inner[type T] = T
    specialize alias Inner[Integer] = Text
    alias Outer[type T] = Inner[T]
    module Test {
        public alias A = Outer[Integer]
        public alias B = Inner[Integer]
        public alias C = Outer[Boolean]
        public alias D = Text
        public alias E = Boolean
    }";
    session(source, |db| {
        let text = resolve(db, "D").unwrap();
        let boolean = resolve(db, "E").unwrap();
        for _ in 0..2 {
            let Term::Alias { reference: a, target: inner } = db.node(resolve(db, "A").unwrap()) else {
                panic!("outer alias")
            };
            assert!(db.selected(a).is_some());
            assert_eq!(inner, resolve(db, "B").unwrap());
            let Term::Alias { reference: b, target } = db.node(inner) else { panic!("inner alias") };
            assert!(db.selected(b).is_some());
            assert_eq!(target, text);
            assert_eq!(db.unalias(resolve(db, "C").unwrap()), boolean);
        }
    });
}

#[test]
fn selected_types_retain_their_constraints() {
    let source = "module Test {
        public type Wrapper[type T] = T
        specialize type Wrapper[Integer] requires evaluate(true) = Text
        public alias A = Wrapper[Integer]
        public alias B = Wrapper[Boolean]
        public alias C = Text
        public alias D = Boolean
    }";
    session(source, |db| {
        for (name, expected, equivalent) in [("A", "C", false), ("B", "D", true), ("A", "C", false)] {
            let Term::Declared { reference, target, transparent } = db.node(resolve(db, name).unwrap())
            else {
                panic!("declared type")
            };
            assert!(db.selected(reference).is_some());
            assert_eq!(target, resolve(db, expected).unwrap());
            assert_eq!(transparent, equivalent);
        }
    });
}
