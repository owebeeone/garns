//! The resolver core (collection and linking): file identity, import ancestry,
//! recursion bounds and complexity (plan R2, R4).

use std::time::Instant;

use garns_resolver::declarations::model::Counters;
use garns_resolver::declarations::{link_documents, link_program, Linked};
use garns_resolver::stack::STACK_BYTES_PER_LEVEL;
use garns_syntax::{Node, Parser, Value};

fn parser() -> Parser {
    Parser::embedded().expect("embedded parser table")
}

fn link(parser: &Parser, files: &[(&str, &str)]) -> Linked {
    let files: Vec<(String, String)> = files.iter().map(|(p, s)| (p.to_string(), s.to_string())).collect();
    link_program(parser, &files).expect("links")
}

fn codes(linked: &Linked) -> Vec<&'static str> {
    linked.diagnostics.iter().map(|d| d.code).collect()
}

/// `n` files, each importing the next and exporting one module.
fn import_chain(n: usize) -> Vec<(String, String)> {
    (0..n)
        .map(|i| {
            let import = if i + 1 < n { format!("import \"f{}.garns\" as next select {{M{}}}\n", i + 1, i + 1) } else { String::new() };
            (format!("/chain/f{i}.garns"), format!("{import}export module M{i} {{}}"))
        })
        .collect()
}

/// `n` files, each declaring one module twice (a duplicate diagnostic per file).
fn duplicates(n: usize) -> Vec<(String, String)> {
    (0..n).map(|i| (format!("/dup/f{i}.garns"), format!("module M{i} {{}}\nmodule M{i} {{}}"))).collect()
}

/// One file declaring `n` modules, each with a member and a formal.
fn declarations(n: usize) -> Vec<(String, String)> {
    let source: String = (0..n).map(|i| format!("module M{i}[type T] {{public type A = T}}\n")).collect();
    vec![("/many/a.garns".to_owned(), source)]
}

fn counts(counters: &Counters) -> [(&'static str, u64); 5] {
    [
        ("lookups", counters.lookups.get()),
        ("provenance", counters.provenance.get()),
        ("files_linked", counters.files_linked.get()),
        ("ancestry", counters.ancestry.get()),
        ("bindings", counters.bindings.get()),
    ]
}

/// Grow a dimension 4x: every work counter may grow at most 4.5x, the best wall-clock
/// time of three runs at most 6x (with a 2 ms floor against timer noise).
fn assert_linear(dimension: &str, program: impl Fn(usize) -> Vec<(String, String)>, small: usize) {
    let parser = parser();
    let run = |n: usize| {
        let files = program(n);
        let mut best = f64::MAX;
        let mut linked = None;
        for _ in 0..3 {
            let start = Instant::now();
            let result = link_program(&parser, &files).expect("links");
            best = best.min(start.elapsed().as_secs_f64());
            linked = Some(result);
        }
        (linked.unwrap(), best)
    };
    let (a, time_a) = run(small);
    let (b, time_b) = run(4 * small);
    for ((name, x), (_, y)) in counts(&a.counters).into_iter().zip(counts(&b.counters)) {
        assert!(y as f64 <= 4.5 * (x.max(1) as f64), "{dimension}: {name} grew from {x} to {y}");
    }
    assert!(time_b <= 6.0 * time_a.max(0.002), "{dimension}: time grew from {time_a:.4}s to {time_b:.4}s");
}

#[test]
fn files_in_an_import_chain_cost_linear_work() {
    assert_linear("import chain", import_chain, 64);
}

#[test]
fn diagnostic_provenance_is_linear_in_files() {
    let parser = parser();
    let linked = link_program(&parser, &duplicates(4)).unwrap();
    assert_eq!(codes(&linked), vec!["E_DUPLICATE"; 4]);
    assert_linear("files with diagnostics", duplicates, 64);
}

#[test]
fn declarations_in_a_program_cost_linear_work() {
    assert_linear("declarations", declarations, 1024);
}

#[test]
fn a_deep_import_chain_links_within_its_stack_budget() {
    let parser = parser();
    let linked = link_program(&parser, &import_chain(2_000)).unwrap();
    assert!(linked.diagnostics.is_empty(), "{:?}", linked.diagnostics);
    assert_eq!(linked.deepest_link, 2_000);
    let per_level = linked.link_stack_bytes / linked.deepest_link;
    assert!(per_level * 4 < STACK_BYTES_PER_LEVEL, "linking uses {per_level} bytes of stack per import level");
    assert_eq!(linked.dump["exports"]["/chain/f0.garns"][0][0], "M0");
}

#[test]
fn absolute_imports_keep_their_root() {
    let parser = parser();
    let posix = link(&parser, &[
        ("/lib/b.garns", "export module B {}"),
        ("/app/a.garns", "import \"/lib/b.garns\" as b select {B}"),
    ]);
    assert!(posix.diagnostics.is_empty(), "{:?}", posix.diagnostics);
    let windows = link(&parser, &[
        (r"D:\lib\b.garns", "export module B {}"),
        (r"D:\app\a.garns", "import \"/lib/b.garns\" as b select {B}\nimport \"../Lib/B.garns\" as again"),
    ]);
    assert!(windows.diagnostics.is_empty(), "{:?}", windows.diagnostics);
    let missing = link(&parser, &[("/app/a.garns", "import \"/lib/b.garns\" as b")]);
    assert_eq!(codes(&missing), vec!["E_IMPORT_MISSING"]);
}

#[test]
fn an_import_cycle_names_its_chain() {
    let parser = parser();
    let linked = link(&parser, &[
        ("/c/a.garns", "import \"b.garns\" as b"),
        ("/c/b.garns", "import \"c.garns\" as c"),
        ("/c/c.garns", "import \"a.garns\" as a"),
    ]);
    assert_eq!(codes(&linked), vec!["E_IMPORT_CYCLE"]);
    assert_eq!(linked.diagnostics[0].message, "import cycle: a.garns -> b.garns -> c.garns -> a.garns");
}

#[test]
fn documents_naming_one_file_are_rejected() {
    let parser = parser();
    let files = vec![(r"D:\x\a.garns".to_owned(), String::new()), (r"d:/X/A.garns".to_owned(), String::new())];
    let failure = link_program(&parser, &files).err().expect("rejected");
    assert!(failure.contains("same file"), "{failure}");
}

#[test]
fn a_malformed_declaration_is_an_internal_error_not_a_default() {
    let parser = parser();
    let rule = |name: &str| parser.table.symbols.iter().position(|s| s == name).expect("grammar rule");
    let tree = |kind: usize, children: Vec<Value>| Value::Tree(Node { depth: 1, kind, children, span: None, container: None });
    // A module declaration with no name: the grammar never produces it.
    let root = tree(rule("start"), vec![tree(rule("module_decl"), Vec::new())]);
    let failure = link_documents(&parser, &[("/bad.garns".to_owned(), root)]).err().expect("rejected");
    assert!(failure.starts_with("E_INTERNAL: malformed syntax tree at /bad.garns"), "{failure}");
    assert!(failure.contains("module_decl without a name"), "{failure}");
}
