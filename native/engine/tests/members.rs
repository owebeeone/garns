//! Member selection, lexical access and caller-specific failure evidence.
use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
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
    db.resolve(db.site(rhs, alias.members().unwrap())).map(|t| db.unalias(t))
}

#[test]
fn private_access_stays_lexical_and_a_surface_is_always_public_only() {
    let source = "module M {
        private alias Hidden = Text
        public alias Exposed = M.Hidden
        public alias Denied = M.Surface.Hidden
    }
    module Test {
        public alias A = M.Hidden
        public alias B = M.Exposed
        public alias C = M.Surface.Hidden
        public alias D = M.Denied
        public alias E = M.Hidden
        public alias T = Text
    }";
    for order in [["B", "A", "C", "D", "E"], ["E", "D", "C", "A", "B"]] {
        session(source, |db| {
            let text = resolve(db, "T").unwrap();
            for _ in 0..2 {
                for name in order {
                    let result = resolve(db, name);
                    let (expected, line) = match name {
                        "A" => (FaultKind::Visibility, 7),
                        "C" => (FaultKind::Member, 9),
                        "D" => (FaultKind::Member, 4),
                        "E" => (FaultKind::Visibility, 11),
                        _ => {
                            assert_eq!(result, Ok(text));
                            continue;
                        }
                    };
                    let (kind, at) = result.unwrap_err();
                    assert_eq!(kind, expected);
                    let column = source.lines().nth(line - 1).unwrap().find(".Hidden").unwrap() + 1;
                    assert_eq!(position(db.loc(at).at), (line, column));
                }
            }
        });
    }
}

#[test]
fn a_public_primary_parameter_survives_specialization_and_forwarding() {
    let source = "module Box[public type Item] {}
    specialize module Box[Text] { public alias Marker = Integer }
    module Read[module H] { public alias R = H.Item }
    module Test {
        public alias A = Read[Box[Text]].R
        public alias B = Read[Box[Integer]].R
        public alias C = Box[Text].Marker
        public alias D = Box[Text].Surface.Item
        public alias E = Box.Surface
        public alias T = Text
        public alias I = Integer
    }";
    session(source, |db| {
        let text = resolve(db, "T").unwrap();
        let integer = resolve(db, "I").unwrap();
        for _ in 0..2 {
            assert_eq!(resolve(db, "E").unwrap_err().0, FaultKind::FamilySurface);
            assert_eq!(resolve(db, "A"), Ok(text));
            assert_eq!(resolve(db, "B"), Ok(integer));
            assert_eq!(resolve(db, "C"), Ok(integer));
            assert_eq!(resolve(db, "D"), Ok(text));
        }
    });
}

#[test]
fn an_open_formal_keeps_the_member_path_until_bound() {
    let source = "module Good { public module Nested {public alias Type = Integer} }
    module Empty {}
    module Outer[module M] {public alias R = M.Nested.Type}
    module Test { public alias A = Outer.R
        public alias B = Outer[Good].R
        public alias C = Outer[Empty].R
        public alias I = Integer
    }";
    session(source, |db| {
        for _ in 0..2 {
            let mut value = resolve(db, "A").unwrap();
            assert!(db.store().contains_dependent(value));
            for field in ["Type", "Nested"] {
                let Term::Member { receiver, name } = db.node(value) else { panic!("deferred member") };
                assert_eq!(db.store().name_text(name), field);
                value = receiver;
            }
            assert!(matches!(db.node(value), Term::Variable { .. }));
            assert_eq!(resolve(db, "C").unwrap_err().0, FaultKind::Member);
            assert_eq!(resolve(db, "B"), Ok(resolve(db, "I").unwrap()));
        }
    });
}

#[test]
fn a_member_probe_projects_its_body_for_each_consumer() {
    let source = "module Empty {}
    module Read[module M] {public alias R = M.Missing}
    module Relay[module M] { public alias R = Read[M].R }
    module Probe[module M] { public alias R = Integer }
    specialize[module M] module Probe[M] requires supports(Read[M].R) {public alias R = Text}
    module Nested[module M] {public alias R = Integer}
    specialize[module M] module Nested[M] requires supports(Relay[M].R) {public alias R = Text}
    module Plain[module M] {public alias R = Integer}
    specialize[module M] module Plain[M] requires evaluate(Read[M].R==1) {public alias R = Text}
    module Closed[module M] { public alias R = Integer }
    specialize[module M] module Closed[M] requires supports(Read[Empty].R) {public alias R = Text}
    module Test {
        public alias A = Probe[Empty].R
        public alias D = Nested[Empty].R
        public alias E = Plain[Empty].R
        public alias B = Closed[Empty].R
        public alias C = Read[Empty].R
        public alias I = Integer
    }";
    for order in [["A", "B", "C", "D", "E"], ["E", "D", "C", "B", "A"]] {
        session(source, |db| {
            let integer = resolve(db, "I").unwrap();
            for _ in 0..2 {
                for name in order {
                    if matches!(name, "A" | "D") {
                        assert_eq!(resolve(db, name), Ok(integer));
                    } else {
                        assert_eq!(resolve(db, name).unwrap_err().0, FaultKind::Member);
                    }
                }
            }
        });
    }
}
