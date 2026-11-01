//! Declaration-scope name lookup (continuation Stage 4, convergence review F2). The
//! indexed formal prefix chains must answer exactly as the parent walk they replaced,
//! and first lookups of distinct earlier formals must stay linear (plan R2: a fourfold
//! increase grows the lookup counter at most 4.5 times).
use std::collections::BTreeSet;

use garns_resolver::declarations::Core;
use garns_resolver::declarations::model::{Entity, ScopeId, SymbolId};
use garns_syntax::{Parser, Value};

/// The lookup before the index: the nearest scope on the parent chain binding `name`.
/// It cached these answers and cleared its cache on every binding, so its answers are
/// always this uncached walk's.
fn walk(core: &Core, name: &str, scope: ScopeId) -> Option<SymbolId> {
    let mut current = Some(scope);
    while let Some(id) = current {
        if let Some(symbol) = core.names(id).get(name) {
            return Some(symbol);
        }
        current = core.scope(id).parent;
    }
    None
}

/// Runs `work` with one parser on a thread sized for collection's recursion.
fn parsing<T: Send>(work: impl FnOnce(&Parser) -> T + Send) -> T {
    garns_resolver::stack::run(4096, || work(&Parser::embedded().unwrap())).unwrap()
}

/// Collects and links `files`, then runs `check` on the core.
fn linked<T>(parser: &Parser, files: &[(String, String)], check: impl FnOnce(&Core) -> T) -> T {
    let documents: Vec<(String, Value)> = files
        .iter()
        .map(|(path, source)| {
            let (root, _) = parser
                .parse(source)
                .unwrap_or_else(|_| panic!("invalid test program {path}: {source}"));
            (path.clone(), root)
        })
        .collect();
    let mut core = Core::new(parser, &documents).unwrap();
    core.link_all();
    check(&core)
}

/// Every scope a symbol records (declaration, members, formal constraint scopes), each
/// file scope, and all their ancestors.
fn scopes(core: &Core) -> BTreeSet<ScopeId> {
    let mut scopes: BTreeSet<ScopeId> = core.file_scopes().map(|(_, scope)| scope).collect();
    for (_, symbol) in core.symbols() {
        scopes.insert(symbol.scope);
        if let Some(members) = symbol.members() {
            scopes.insert(members);
        }
        if let Entity::Formal(formal) = &symbol.entity {
            scopes.insert(formal.constraint_scope);
        }
    }
    let mut pending: Vec<ScopeId> = scopes.iter().copied().collect();
    while let Some(scope) = pending.pop() {
        if let Some(parent) = core.scope(scope).parent
            && scopes.insert(parent)
        {
            pending.push(parent);
        }
    }
    scopes
}

/// Compares every lookup of every bound name, and of absent names, from every scope,
/// twice in opposite orders so cached answers are compared too. Returns the count.
fn compare(parser: &Parser, files: &[(String, String)]) -> usize {
    linked(parser, files, |core| {
        let scopes = scopes(core);
        let mut names: BTreeSet<String> = ["Absent", "Missing"].map(String::from).into();
        for &scope in &scopes {
            names.extend(core.names(scope).iter().map(|(name, _)| name.to_owned()));
        }
        let mut compared = 0;
        let forward: Vec<ScopeId> = scopes.iter().copied().collect();
        for order in [forward.clone(), forward.into_iter().rev().collect()] {
            for &scope in &order {
                for name in &names {
                    assert_eq!(
                        core.lookup(name, scope),
                        walk(core, name, scope),
                        "{name} from {scope:?}"
                    );
                    compared += 1;
                }
            }
        }
        compared
    })
}

fn files(sources: &[(&str, &str)]) -> Vec<(String, String)> {
    sources
        .iter()
        .map(|&(path, source)| (path.to_owned(), source.to_owned()))
        .collect()
}

/// The symbol a formal's constraint scope (`formal` of `header`) sees for `name`.
fn seen(core: &Core, header: &str, formal: usize, name: &str) -> Option<String> {
    let file = core.file_scopes().next().unwrap().1;
    let header = core.symbol(core.lookup(header, file).unwrap());
    let Entity::Formal(formal) = &core.symbol(header.formals[formal]).entity else {
        unreachable!("a header's formals are formals")
    };
    core.lookup(name, formal.constraint_scope).map(|symbol| {
        let symbol = core.symbol(symbol);
        let kind = if matches!(symbol.entity, Entity::Formal(_)) {
            "formal"
        } else {
            "declaration"
        };
        format!("{kind} {}", symbol.name)
    })
}

/// Named cases: a formal shadows an outer name only after it, and an outer name stays
/// visible before it; a formal never sees a later formal; nested headers and family
/// signatures continue at the enclosing prefix; duplicates, packs and specializations.
#[test]
fn named_cases_match_the_parent_walk() {
    let main = "module X {}\nmodule B {}\n\
        module M[type A = X, type X = Integer, type C = X, type D = B, type B = Integer, \
        module F[type V = X, type X = Text, type W = X], ...Rest] {\n\
            public alias Y = X\n\
            module Inner[type U = X, type T = Integer, type Z = T] {}\n\
        }\n\
        module Dup[type A, type A = A, type E = A] {}\n\
        module Nest[type A, module F[type V = A, module G[type W = V, type A = W]]] {}\n\
        module P[type T] {}\n\
        specialize[type S, type R = S] module P[S] {}\n";
    let library = "export module X {}\nexport module Y {}\nmodule Hidden {}\n";
    let importer = "import \"lib.garns\" as lib select {X, Y as Why}\n\
        module X2[type A = X, type X = Integer, type B = Why, type L = Hidden] {}\n\
        deployment D { import \"lib.garns\" as inner select {X as Z}\n\
            module N[type Q = Z, type Z = Integer, type P = Z] {} }\n";
    parsing(|parser| {
        assert!(compare(parser, &files(&[("/p/main.garns", main)])) > 0);
        linked(parser, &files(&[("/p/main.garns", main)]), |core| {
            // Before formal X, X is the outer module; after it, the formal.
            assert_eq!(seen(core, "M", 0, "X").as_deref(), Some("declaration X"));
            assert_eq!(seen(core, "M", 2, "X").as_deref(), Some("formal X"));
            // A formal never sees a later formal: D's B is the outer module B.
            assert_eq!(seen(core, "M", 3, "B").as_deref(), Some("declaration B"));
            assert_eq!(seen(core, "M", 5, "B").as_deref(), Some("formal B"));
            // Builtins and absent names through the whole chain.
            assert_eq!(
                seen(core, "M", 5, "Integer").as_deref(),
                Some("declaration Integer")
            );
            assert_eq!(seen(core, "M", 5, "Absent"), None);
        });
        let imports = files(&[("/p/lib.garns", library), ("/p/main.garns", importer)]);
        assert!(compare(parser, &imports) > 0);
    });
}

/// A deterministic generator for systematic declaration shapes.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % bound as u64) as usize
    }

    fn pick<'n>(&mut self, names: &[&'n str]) -> &'n str {
        names[self.below(names.len())]
    }
}

/// Few names, so formals shadow outer names, outer names shadow nothing yet, formals
/// name later formals and duplicates occur.
const NAMES: [&str; 6] = ["A", "B", "C", "X", "Y", "Integer"];

fn formals(random: &mut Lcg, depth: usize) -> String {
    let mut formals = Vec::new();
    for _ in 0..random.below(6) {
        let name = random.pick(&NAMES[..5]);
        formals.push(match random.below(5) {
            0 => format!("type {name}"),
            1 if depth < 2 => format!("module {name}[{}]", formals_or_one(random, depth + 1)),
            _ => format!("type {name} = {}", random.pick(&NAMES)),
        });
    }
    if random.below(4) == 0 {
        formals.push("...Rest".to_owned());
    }
    formals.join(", ")
}

fn formals_or_one(random: &mut Lcg, depth: usize) -> String {
    let formals = formals(random, depth);
    if formals.is_empty() || formals == "...Rest" {
        format!(
            "type {} = {}",
            random.pick(&NAMES[..5]),
            random.pick(&NAMES)
        )
    } else {
        formals
    }
}

fn declaration(random: &mut Lcg, depth: usize) -> String {
    let name = random.pick(&NAMES[..5]);
    let header = formals(random, 0);
    let header = if header.is_empty() {
        String::new()
    } else {
        format!("[{header}]")
    };
    let mut members = Vec::new();
    for _ in 0..random.below(3) {
        if depth < 2 && random.below(2) == 0 {
            members.push(declaration(random, depth + 1));
        } else {
            members.push(format!(
                "public alias Q{} = {}",
                random.below(9),
                random.pick(&NAMES)
            ));
        }
    }
    format!("module {name}{header} {{\n{}\n}}", members.join("\n"))
}

fn program(seed: u64) -> Vec<(String, String)> {
    let mut random = Lcg(seed);
    let library: String = (0..3)
        .map(|_| format!("export {}\n", declaration(&mut random, 1)))
        .collect();
    let mut main = format!(
        "import \"lib.garns\" as lib select {{{} as {}}}\n",
        random.pick(&NAMES[..5]),
        random.pick(&NAMES[..5])
    );
    for _ in 0..4 {
        main.push_str(&declaration(&mut random, 0));
        main.push('\n');
    }
    let formal = random.pick(&NAMES[..5]);
    main.push_str(&format!(
        "module P[type T] {{}}\nspecialize[type {formal}, type S = {}] module P[{formal}] {{}}\n",
        random.pick(&NAMES)
    ));
    files(&[("/p/lib.garns", &library), ("/p/main.garns", &main)])
}

#[test]
fn systematic_declarations_match_the_parent_walk() {
    let compared: usize =
        parsing(|parser| (0..200).map(|seed| compare(parser, &program(seed))).sum());
    assert!(compared > 100_000, "{compared} lookups compared");
}

/// First lookups of distinct earlier formals, absent names, outer names and builtins
/// from each formal's prefix, in a header and in nested family signatures.
#[test]
fn distinct_earlier_formal_lookups_stay_linear() {
    fn work(n: usize, nested: bool) -> u64 {
        let first = (0..n).map(|i| format!("type A{i} = Integer"));
        let second = (0..n).map(|i| {
            if nested {
                format!("module F{i}[type V = A{i}]")
            } else {
                format!("type B{i} = A{i}")
            }
        });
        let source = format!(
            "module Outer {{}}\nmodule Target[{}] {{}}\n",
            first.chain(second).collect::<Vec<_>>().join(", ")
        );
        parsing(|parser| {
            linked(parser, &files(&[("/p/main.garns", &source)]), |core| {
                let file = core.file_scopes().next().unwrap().1;
                let target = core.symbol(core.lookup("Target", file).unwrap());
                let before = core.counters().lookups.get();
                for (index, &formal) in target.formals.iter().enumerate().skip(n) {
                    let Entity::Formal(formal) = &core.symbol(formal).entity else {
                        unreachable!("a header's formals are formals")
                    };
                    let mut scope = formal.constraint_scope;
                    if nested {
                        // The nested signature's own prefix, after V.
                        let Entity::Formal(family) = &core.symbol(target.formals[index]).entity
                        else {
                            unreachable!()
                        };
                        scope = family.constraint_scope;
                    }
                    let earlier = format!("A{}", index - n);
                    assert!(core.lookup(&earlier, scope).is_some());
                    assert!(core.lookup(&format!("Absent{index}"), scope).is_none());
                    assert!(core.lookup("Outer", scope).is_some());
                    assert!(core.lookup("Integer", scope).is_some());
                }
                core.counters().lookups.get() - before
            })
        })
    }
    for nested in [false, true] {
        let (small, large) = (work(256, nested), work(1_024, nested));
        assert!(
            large as f64 <= 4.5 * small as f64,
            "nested {nested}: lookups grew {large} / {small} = {:.2}x for 4x the formals",
            large as f64 / small as f64
        );
    }
}
