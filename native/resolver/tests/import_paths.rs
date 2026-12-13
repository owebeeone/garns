//! Import literals are portable filenames; supplied document paths remain native.
use garns_resolver::declarations::link_program;
use garns_syntax::Parser;

#[test]
fn backslashes_in_import_filenames_are_diagnostics_before_lookup() {
    let parser = Parser::embedded().unwrap();
    for literal in [r#""lib\\types.garns""#, r#""lib\u005ctypes.garns""#] {
        for source in [
            format!("import {literal} as Types"),
            format!("deployment D {{import {literal} as Types}}"),
        ] {
            let linked = link_program(&parser, &[("main.garns".to_owned(), source)]).unwrap();
            assert_eq!(linked.diagnostics.len(), 1, "{:?}", linked.diagnostics);
            let diagnostic = &linked.diagnostics[0];
            assert_eq!(diagnostic.code, "E_IMPORT_PATH");
            assert!(diagnostic.message.contains("forward slashes"));
            assert_eq!(diagnostic.file, "main.garns");
            assert_eq!(diagnostic.line, 1);
            assert!(diagnostic.column >= 1);
        }
    }
}

#[test]
fn forward_slash_imports_still_accept_native_document_paths() {
    let parser = Parser::embedded().unwrap();
    let linked = link_program(
        &parser,
        &[
            (
                r"D:\project\app\main.garns".to_owned(),
                "import \"../lib/types.garns\" as Types select {Item}".to_owned(),
            ),
            (
                r"D:\project\lib\types.garns".to_owned(),
                "export module Item {}".to_owned(),
            ),
        ],
    )
    .unwrap();
    assert!(linked.diagnostics.is_empty(), "{:?}", linked.diagnostics);
}
