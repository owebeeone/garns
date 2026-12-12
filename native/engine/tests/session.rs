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

fn twice(program: &str, name: &str) -> Result<String, FaultKind> {
    let parser = Parser::embedded().unwrap();
    let docs = vec![(
        "/p/main.garns".into(),
        parser.parse(program).unwrap_or_else(|_| panic!("syntax")).0,
    )];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    let db = Db::new(core, 4096).unwrap();
    let symbol = db.core.symbols().find(|(_, s)| s.name == name).unwrap().1;
    let at = db.site(
        after_token(symbol.origin.node().unwrap(), "=").unwrap(),
        symbol.members().unwrap(),
    );
    let result = db.resolve(at);
    assert_eq!(result, db.resolve(at));
    let id = result.map_err(|e| e.0)?;
    let garns_kernel::Term::Nominal { symbol, .. } = db.node(db.unalias(id)) else {
        panic!("nominal result")
    };
    Ok(db.symbol(symbol).name.clone())
}

#[test]
fn wrapped_bindings_preserve_their_owner() {
    let program="module Empty {}
    module Bag[...Items] {}
    module Pick[...Xs] {public alias Result=Text}
    module Outer[...As] {public module Inner[...Bs] {
      public alias Broken=Bag[As.Missing..., Bs.AlsoMissing...]
    }}
    module Names {public alias Wrap[...Cs]=Outer[Cs...]}
    specialize[...Xs] module Pick[Xs...] requires supports(Names.Wrap[Xs...].Inner[Xs...].Broken) {public alias Result=Integer}
    module Test {public alias A=Pick[Empty].Result}";
    assert_eq!(twice(program, "A"), Ok("Text".into()));
    for actual in ["Empty, Xs...", "Xs..., Empty"] {
        let mixed = program.replace("Wrap[Xs...]", &format!("Wrap[{actual}]"));
        assert_eq!(twice(&mixed, "A"), Err(FaultKind::Member));
        assert_eq!(
            twice(&mixed.replace("Names.Wrap", "Outer"), "A"),
            Err(FaultKind::Member)
        );
    }
    let fixed = program.replace("Inner[Xs...]", "Inner[Empty]");
    assert_eq!(twice(&fixed, "A"), Err(FaultKind::Member));
}
#[test]
fn index_operand_is_mandatory_after_failed_receiver() {
    let program="module Empty {}
    module Pick[...Xs] {public alias Result=Text}
    specialize[...Xs] module Pick[Xs...] requires supports(Xs...[1][Empty.Missing]) {public alias Result=Integer}
    module Test {public alias A=Pick[[1]].Result}";
    assert_eq!(twice(program, "A"), Err(FaultKind::Member));
    assert_eq!(
        twice(&program.replace("Empty.Missing", "0"), "A"),
        Ok("Text".into())
    );
}

#[test]
fn a_complete_value_match_after_peeling_excludes_the_prefix() {
    let source = "module Tuple[...Xs] {}
    module Chk[module X];
    specialize module Chk[Tuple[2,3]] {}
    module Proxy[module M] {public alias Result=Text}
    specialize[module M] module Proxy[M] requires supports(Chk[M]) {public alias Result=Integer}
    module Inner[...Xs] {public alias Result=Text}
    specialize[value H:Integer,...Tail] module Inner[H,Tail...] requires supports(Proxy[Tuple[Tail...]].Result) {public alias Result=Integer}
    module Outer[value N:Integer] {public alias Result=Text}
    specialize[value N:Integer] module Outer[N] requires supports(Inner[N,2,3].Missing) {public alias Result=Integer}
    module Test {public alias A=Outer[2].Result}";
    assert_eq!(twice(source, "A"), Err(FaultKind::Member));
    let observed = source.replace("Inner[N,2,3]", "Inner[2,N,3]");
    assert_eq!(twice(&observed, "A"), Ok("Text".into()));
}
