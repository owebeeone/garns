use garns_cases::{Case, Step};
use garns_conformance::growth;
use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
use garns_syntax::Parser;
use std::time::Instant;
fn run(parser: &Parser, case: &Case, old: bool) -> u128 {
    let docs: Vec<_> = case
        .documents
        .iter()
        .map(|(path, t)| (path.clone(), parser.parse(t).ok().unwrap().0))
        .collect();
    let mut c = Core::new(parser, &docs).unwrap();
    c.link_all();
    let sites: Vec<_> = case
        .script
        .iter()
        .map(|item| {
            let Step::Query { query, .. } = item else {
                panic!("query")
            };
            c.symbols()
                .find_map(|(_, s)| {
                    if Some(&s.name) != query.alias.as_ref() {
                        return None;
                    }
                    let at = after_token(s.origin.node()?, "=")?;
                    if position(at) != (query.line as usize, query.column as usize) {
                        return None;
                    }
                    Some((at, s.members()?))
                })
                .unwrap()
        })
        .collect();
    let d = case.session.max_depth as usize;
    if old {
        let mut s = garns_resolver::templates::Session::new(c, d).unwrap();
        let env = s.store.empty_environment();
        let start = Instant::now();
        let values: Vec<_> = sites
            .iter()
            .map(|&(a, b)| s.resolve_scheduled(a, b, env).unwrap())
            .collect();
        let t = start.elapsed();
        for x in values {
            assert!(
                matches!(s.store.term(s.store.unalias(x)),garns_resolver::templates::Term::Nominal{symbol,..} if s.core.symbol(*symbol).name=="Integer")
            );
        }
        t.as_micros()
    } else {
        let db = garns_engine::db::Db::new(c, d).unwrap();
        let sites: Vec<_> = sites.iter().map(|&(a, b)| db.site(a, b)).collect();
        let start = Instant::now();
        let values: Vec<_> = sites.iter().map(|&id| db.resolve(id).unwrap()).collect();
        let t = start.elapsed();
        for x in values {
            assert!(
                matches!(db.node(db.unalias(x)),garns_kernel::Term::Nominal{symbol,..} if db.symbol(symbol).name=="Integer")
            );
        }
        t.as_micros()
    }
}
fn main() {
    garns_decl::stack::run(65536, || {
        let p = Parser::embedded().unwrap();
        let (src, _) = growth::parse_sources(
            &std::fs::read_to_string(
                std::env::var("N").unwrap() + "/conformance/cases/growth-generators.txt",
            )
            .unwrap(),
        )
        .unwrap();
        let mut jobs = Vec::new();
        for g in growth::generators() {
            if matches!(
                g.name.as_str(),
                "scheduler/work:peel" | "scheduler/causal_work:x14_projected"
            ) {
                for big in [false, true] {
                    for old in [true, false] {
                        jobs.push((
                            g.name.clone(),
                            if big { 4 * g.n } else { g.n },
                            old,
                            g.case(&src[&g.name], big).unwrap(),
                        ));
                    }
                }
            }
        }
        for round in 0..4 {
            for (name, n, old, c) in &jobs {
                println!("{round} {name} {n} {old} {}", run(&p, c, *old));
            }
            jobs.rotate_left(3);
        }
    })
    .unwrap()
}
