//! Registration diagnostics belong to a declaration, even on unrelated entry queries.
use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
use garns_engine::db::{Db, Detail};
use garns_kernel::FaultKind;
use garns_syntax::Parser;

#[test]
fn repeated_registration_failure_preserves_both_declaration_notes() {
    let parser = Parser::embedded().unwrap();
    let source = "module Pair[...Args];
  specialize[value X:Integer,value Y:Text] module Pair[X,Y] {}
    specialize[value T:Text,value N:Integer] module Pair[N,T] {}
module Test {public alias First=Integer; public alias Second=Text}";
    let file = "/p/notes.garns";
    let docs = vec![(file.into(), parser.parse(source).ok().expect("diagnostic fixture").0)];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    let db = Db::new(core, 128).unwrap();
    for name in ["First", "Second", "Second", "First"] {
        let alias = db.core.symbols().find(|(_, s)| s.name == name).unwrap().1;
        let site = db.site(after_token(alias.origin.node().unwrap(), "=").unwrap(), alias.members().unwrap());
        let (kind, at, detail) = db.resolve_in(site, db.empty()).unwrap_err();
        assert_eq!(kind, FaultKind::DuplicateSpecialization);
        assert_eq!(position(db.loc(at).at), (3, 5));
        assert_eq!(db.duplicate_notes(detail), vec![(file.into(), 2, 3), (file.into(), 1, 1)]);
        assert!(db.duplicate_notes(Detail::Plain).is_empty());
    }
}
