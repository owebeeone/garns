//! Standalone, synthetic timing probe for the November native resolver.
use garns_resolver::cst::after_token;
use garns_resolver::declarations::Core;
use garns_resolver::templates::{Session, Term};
use garns_syntax::Parser;
use garns_values::Constant;
use std::time::Instant;

const DEPTH: usize = 65_536;

fn example(case: &str, n: usize) -> String {
    let types = vec!["Text"; n].join(",");
    match case {
        "peel" => format!(
            "module Drop[...Xs];
             specialize module Drop[] {{public alias R = Integer}}
             specialize[type H, ...Tail] module Drop[H,Tail...] {{
                 public alias R = Drop[Tail...].R
             }}
             module Test {{public alias A = Drop[{types}].R}}"
        ),
        "length" => {
            let values = (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
            format!(
                "module Tuple[...Items] {{}}
                 module Len[module X];
                 specialize module Len[Tuple[]] {{public alias R = 0}}
                 specialize[value H:Integer,...Tail] module Len[Tuple[H,Tail...]] {{
                     public alias R = Len[Tuple[Tail...]].R + 1
                 }}
                 module Test {{public alias A = Len[Tuple[{values}]].R}}"
            )
        }
        "zip" => {
            let keys = (0..n).map(|i| format!("K{i}")).collect::<Vec<_>>();
            let declarations = keys
                .iter()
                .map(|k| format!("module {k} {{}}"))
                .collect::<Vec<_>>()
                .join("\n");
            let names = keys.join(",");
            format!(
                "{declarations}
                 module Tuple[...Items] {{}}
                 module Pair[module Key,type V] {{}}
                 module Outer[...Ks] {{ public module Inner[...Vs] {{
                     public alias R = Tuple[Pair[Ks,Vs]...]
                 }} }}
                 module Test {{public alias A = Outer[{names}].Inner[{types}].R}}"
            )
        }
        _ => panic!("unknown workload"),
    }
}

fn sample(parser: &Parser, case: &str, n: usize) -> (u128, u128) {
    let (root, _) = parser
        .parse(&example(case, n))
        .unwrap_or_else(|_| panic!("invalid {case} input"));
    let docs = vec![("/synthetic/test.garns".to_owned(), root)];
    let mut core = Core::new(parser, &docs).unwrap();
    core.link_all();
    assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
    let file = core.file_scopes().next().unwrap().1;
    let scope = core
        .symbol(core.lookup("Test", file).unwrap())
        .members()
        .unwrap();
    let view = core.symbol(core.names(scope).get("A").unwrap());
    let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
    let members = view.members().unwrap();
    let mut s = Session::new(core, DEPTH).unwrap();
    let env = s.store.empty_environment();
    let mut times = [0; 2];
    for t in &mut times {
        let start = Instant::now();
        let answer = s.resolve_scheduled(rhs, members, env);
        *t = start.elapsed().as_nanos();
        let term = s.store.unalias(answer.unwrap());
        match case {
            "peel" => assert!(matches!(s.store.term(term), Term::Nominal {symbol,..}
                if s.core.symbol(*symbol).name == "Integer")),
            "length" => assert_eq!(s.constant_value(term), Some(&Constant::integer(n))),
            "zip" => {
                let Term::Application { arguments, .. } = s.store.term(term) else {
                    panic!("expected tuple")
                };
                assert_eq!(s.store.len(*arguments), 1);
                let pack = s.store.elements(*arguments).next().unwrap();
                let Term::Pack(arguments) = s.store.term(pack) else {
                    panic!("expected captured pack")
                };
                assert_eq!(s.store.len(*arguments), n);
                for (i, pair) in s.store.elements(*arguments).enumerate() {
                    let Term::Application { arguments, .. } = s.store.term(s.store.unalias(pair))
                    else {
                        panic!("expected pair")
                    };
                    let names = s
                        .store
                        .elements(*arguments)
                        .map(|v| {
                            let Term::Nominal { symbol, .. } = s.store.term(s.store.unalias(v))
                            else {
                                panic!("expected nominal")
                            };
                            s.core.symbol(*symbol).name.to_string()
                        })
                        .collect::<Vec<_>>();
                    assert_eq!(names, [format!("K{i}"), "Text".to_owned()]);
                }
            }
            _ => panic!("unknown workload"),
        }
    }
    (times[0], times[1])
}

fn main() {
    let runs = std::env::args()
        .nth(1)
        .unwrap_or("7".into())
        .parse::<usize>()
        .unwrap();
    garns_resolver::stack::run(DEPTH, || {
        let parser = Parser::embedded().unwrap();
        let mut cases = [
            ("peel", 256),
            ("zip", 400),
            ("length", 256),
            ("peel", 1024),
            ("zip", 100),
            ("length", 1024),
        ];
        println!("case,n,run,cold_ns,warm_ns");
        for run in 0..=runs {
            for (case, n) in cases {
                let (cold, warm) = sample(&parser, case, n);
                println!("{case},{n},{run},{cold},{warm}");
            }
            cases.rotate_left(1);
        }
    })
    .unwrap();
}
