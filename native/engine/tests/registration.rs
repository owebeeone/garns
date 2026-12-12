//! Invalid headers participate in ordered registration even when their
//! family cannot be identified and the entry uses an unrelated symbol.
use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
use garns_engine::{catalogue::Site, db::Db};
use garns_kernel::FaultKind;
use garns_syntax::Parser;

fn program(source: &str, test: impl FnOnce(&Db<'_>)) {
    let parser = Parser::embedded().unwrap();
    let docs = vec![("/p/main.garns".into(), parser.parse(source).ok().unwrap().0)];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    let db = Db::new(core, 128).unwrap();
    test(&db);
}

fn site(db: &Db<'_>, name: &str) -> Site {
    let alias = db
        .core
        .symbols()
        .find(|(_, s)| s.name == name && s.kind() == garns_decl::declarations::kinds::Kind::NameAlias)
        .unwrap()
        .1;
    let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
    db.site(rhs, alias.members().unwrap())
}

fn check(declarations: &str, expected: FaultKind, line: usize, column: usize) {
    let source = format!("{declarations} module Test {{ public alias A = Integer }}");
    program(&source, |db| {
        let site = site(db, "A");
        for _ in 0..2 {
            let (kind, at) = db.resolve(site).unwrap_err();
            assert_eq!((kind, position(db.loc(at).at)), (expected, (line, column)));
        }
    });
}

#[test]
fn unresolved_specialization_headers_point_to_the_failing_segment() {
    check("specialize module Absent[Integer] {}", FaultKind::Name, 1, 19);
    check("specialize module Absent.Box[Integer] {}", FaultKind::Name, 1, 19);
    check("module Box {}\nspecialize module Box.Missing[Integer] {}", FaultKind::Member, 2, 22);
    check(
        "module Box {public module Container {}}\nspecialize module Box.Container.Missing[Integer] {}",
        FaultKind::Member,
        2,
        32,
    );
    check("specialize module Absent {}", FaultKind::SpecializationFamily, 1, 19);
}

#[test]
fn registration_preserves_the_first_failure_in_collection_order() {
    let unresolved = "specialize module Absent[Integer] {}";
    let duplicate = "module Choice[type T] {}\nspecialize module Choice[Integer] {}\nspecialize module Choice[Integer] {}";
    check(&format!("{duplicate}\n{unresolved}"), FaultKind::DuplicateSpecialization, 3, 1);
    check(&format!("{unresolved}\n{duplicate}"), FaultKind::Name, 1, 19);
    let nested = "module Choice[type T] {}\nspecialize module Choice[Integer] {specialize module NestedMissing[Text] {}}";
    check(nested, FaultKind::Name, 2, 54);
    check(&format!("{nested}\n{unresolved}"), FaultKind::Name, 3, 19);
}

#[test]
fn registration_reports_alias_targets_and_visibility_in_their_own_scopes() {
    check("alias Redirect=Missing\nspecialize module Redirect[Integer] {}", FaultKind::Name, 1, 16);
    let private = "module Box {private module Hidden[type T] {}}";
    check(&format!("{private}\nspecialize module Box.Hidden[Integer] {{}}"), FaultKind::Visibility, 2, 22);
    check(
        &format!("{private}\nalias Name=Box.Hidden\nspecialize module Name[Text] {{}}"),
        FaultKind::Visibility,
        2,
        15,
    );
    check(
        "alias First=Second\nalias Second=Third\nalias Third=Second\nspecialize module First[Integer] {}",
        FaultKind::AliasCycle,
        2,
        14,
    );
    check(
        "module Box {public alias Entry=Loop}\nalias Loop=Box.Entry\nspecialize module Loop[Integer] {}",
        FaultKind::AliasCycle,
        1,
        32,
    );
}

#[test]
fn qualified_aliases_register_on_the_underlying_family() {
    program(
        "module Box {
            public module Inner[type T] { public alias Result=Boolean }
            public alias Forward=Inner
        }
        alias Other=Box
        alias Redirect=Other.Forward
        specialize module Other.Inner[Integer] { public alias Result=Text }
        specialize module Redirect[Text] { public alias Result=Integer }
        module Test {
            public alias A=Box.Inner[Integer].Result
            public alias B=Box.Inner[Text].Result
            public alias T=Text
            public alias I=Integer
        }",
        |db| {
            for (name, target) in [("A", "T"), ("B", "I"), ("A", "T")] {
                let value = db.resolve(site(db, name)).unwrap();
                let expected = db.resolve(site(db, target)).unwrap();
                assert!(db.store().equivalent(value, expected));
            }
        },
    );
}

#[test]
fn repeated_static_aliases_share_discovery_within_one_header() {
    // Expanding both edges afresh takes over 16 million visits at 24.
    for depth in [4, 24] {
        let mut source = String::from("module R { public alias A0 = R\n");
        for i in 1..=depth {
            let prev = i - 1;
            source.push_str(&format!("public alias A{i} = A{prev}.A{prev}\n"));
        }
        source.push_str(&format!(
            "public module M[type T] {{ public alias Item = Boolean }} }}\n\
             specialize module R.A{depth}.M[Integer] {{ public alias Item = Text }}\n\
             module Test {{ public alias Q = R.M[Integer].Item public alias Expected = Text }}"
        ));
        program(&source, |db| {
            let selected = db.resolve(site(db, "Q")).unwrap();
            let target = db.resolve(site(db, "Expected")).unwrap();
            assert!(db.store().equivalent(selected, target));
        });
    }
}
