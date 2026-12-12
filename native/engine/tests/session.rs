use garns_decl::{cst::after_token, declarations::Core};
use garns_engine::db::Db;
use garns_kernel::FaultKind;
use garns_syntax::Parser;
#[test]
fn cold_limit_eviction_and_free_completed_root() {
    let parser = Parser::embedded().unwrap();
    let docs = vec![(
        "/main.garns".into(),
        parser
            .parse("module M { public alias T=Integer } module Test { public alias A=M.T }")
            .unwrap_or_else(|_| panic!("syntax"))
            .0,
    )];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    let db = Db::new(core, 1).unwrap();
    let s = db.core.symbols().find(|(_, s)| s.name == "A").unwrap().1;
    let site = db.site(
        after_token(s.origin.node().unwrap(), "=").unwrap(),
        s.members().unwrap(),
    );
    assert_eq!(db.resolve(site).unwrap_err().0, FaultKind::Limit);
    assert!(db.metrics().1.evicted > 0);
    db.store().max_depth = 64;
    let value = db.resolve(site).unwrap();
    let tasks = db.metrics().1.unique_tasks;
    db.store().max_depth = 0;
    assert_eq!(db.resolve(site), Ok(value));
    assert_eq!(db.metrics().1.unique_tasks, tasks);
}
