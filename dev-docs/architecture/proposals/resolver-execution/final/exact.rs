use garns_cases::Step;
use garns_conformance::growth;
use garns_decl::{cst::after_token, declarations::Core};
use garns_engine::db::Db;
use garns_syntax::Parser;
fn main() {
    garns_decl::stack::run(65536, || {
        let parser = Parser::embedded().unwrap();
        let (sources, _) = growth::parse_sources(include_str!(
            "native/conformance/cases/growth-generators.txt"
        ))
        .unwrap();
        let g = growth::generators()
            .into_iter()
            .find(|g| g.name == "probe_sources/shared_constructor")
            .unwrap();
        for big in [false, true] {
            let c = g.case(&sources[&g.name], big).unwrap();
            let docs = vec![(
                c.documents[0].0.clone(),
                parser
                    .parse(&c.documents[0].1)
                    .unwrap_or_else(|_| panic!("syntax"))
                    .0,
            )];
            let mut core = Core::new(&parser, &docs).unwrap();
            core.link_all();
            let db = Db::new(core, c.session.max_depth as usize).unwrap();
            for warm in [false, true] {
                for step in &c.script {
                    let Step::Query { query, .. } = step else {
                        panic!("query")
                    };
                    let name = query.alias.as_ref().unwrap();
                    let symbol = db.core.symbols().find(|(_, s)| &s.name == name).unwrap().1;
                    let at = db.site(
                        after_token(symbol.origin.node().unwrap(), "=").unwrap(),
                        symbol.members().unwrap(),
                    );
                    let value = db.resolve(at).unwrap();
                    let garns_kernel::Term::Nominal { symbol, .. } = db.node(db.unalias(value))
                    else {
                        panic!("nominal")
                    };
                    eprintln!("{big} {warm} {name} {}", db.symbol(symbol).name);
                    assert_eq!(db.symbol(symbol).name, "Integer");
                }
            }
        }
        println!("{{\"name\":\"probe_sources/shared_constructor\",\"correct\":[true,true]}}");
    })
    .unwrap()
}
