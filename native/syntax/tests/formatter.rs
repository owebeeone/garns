use garns_syntax::{Failure, Parser};
use std::sync::OnceLock;

fn parser() -> &'static Parser {
    static PARSER: OnceLock<Parser> = OnceLock::new();
    PARSER.get_or_init(|| Parser::embedded().unwrap())
}

fn fmt(s: &str) -> String {
    let result = parser().format_source(s).ok().expect("format failed");
    let second = parser().format_source(&result.text).ok().unwrap();
    assert_eq!(second.text, result.text);
    assert_eq!(second.replacements, 0);
    result.text
}

#[test]
fn layout() {
    assert_eq!(
        fmt("module M{record R{id:Integer x:Text}public alias X=f(1,2)}"),
        "module M {\n    record R {\n        id: Integer\n        x: Text\n    }\n    public alias X = f(1, 2)\n}\n"
    );
    assert_eq!(fmt("module M{}"), "module M {}\n");
    assert_eq!(fmt(""), "");
    assert_eq!(fmt("  \t "), "");
    assert!(parser().format_source("module M {").is_err());
}

#[test]
fn nested_module_signatures_stabilize() {
    let mut signature = "value N: Integer".to_owned();
    for order in 1..=61 {
        if matches!(order, 56 | 57 | 61) {
            let source = format!("module F{order}[{signature}] {{}}\n");
            let output = fmt(&source);
            assert_eq!(
                output.split_whitespace().collect::<String>(),
                source.split_whitespace().collect::<String>()
            );
        }
        signature = format!("module P{order}[{signature}]");
    }
}

#[test]
fn migration() {
    for (expr, expected) in [
        ("1++2", "1 + 2"),
        ("a++b+c", "a + (b + c)"),
        ("a++b-c++d", "a + (b - c) + d"),
        ("a++(b++c)", "a + (b + c)"),
        ("\"++\"++true", "\"++\" + true"),
        ("unknown++f(1)", "unknown + f(1)"),
    ] {
        assert_eq!(
            fmt(&format!("module M{{alias A={expr}}} // ++")),
            format!("module M {{\n    alias A = {expected}\n}} // ++\n")
        );
    }
}

#[test]
fn comments() {
    assert_eq!(fmt("// Hi 👩🏽‍💻\r\n// eof"), "// Hi 👩🏽‍💻\r\n// eof\r\n");
    assert_eq!(
        fmt("module M {\n/// note\r\nmodule N;\n}\n"),
        "module M {\n    /// note\n    module N;\n}\n"
    );
    let uniform = "module M {\r\n    /// note\r\n    module N;\r\n}\r\n";
    assert_eq!(fmt(uniform), uniform);
    assert!(matches!(
        parser().format_source("// a\n// b\r"),
        Err(Failure::Syntax { .. })
    ));
    let s = fmt("module M {keyless // keep\nresource Links of R {} }");
    assert!(s.contains("keyless // keep\n"));
    for n in [99, 100, 101] {
        let result = parser()
            .format_source(&format!("//{}", "x".repeat(n - 2)))
            .ok()
            .unwrap();
        assert_eq!(result.overflow.len(), usize::from(n > 100));
    }
}

fn default(raw: &str) -> String {
    fmt(&format!(
        "module M {{record R{{x:Text default \"{raw}\"}}}}"
    ))
}
#[test]
fn feasible_suffixes() {
    let s = [59, 19, 44, 60].map(|n| "a".repeat(n)).join(" ");
    let out = default(&s);
    let parts: Vec<_> = out.split('"').skip(1).step_by(2).collect();
    assert_eq!(
        parts.iter().map(|s| s.len()).collect::<Vec<_>>(),
        [60, 65, 60]
    );
    assert_eq!(parts.concat(), s);
    assert!(out.lines().all(|l| l.chars().count() <= 100));
    for (left, right, split) in [
        (59, 61, false),
        (60, 60, true),
        (61, 59, false),
        (61, 61, true),
    ] {
        let raw = format!("{}  {}", "x".repeat(left - 2), "y".repeat(right));
        assert_eq!(default(&raw).contains(" +\n"), split);
    }
}

#[test]
fn word_boundaries() {
    for suffix in ["\u{301}", r"\u0301", "🇦🇺", "👍🏾", "👩‍👩‍👦"] {
        let raw = format!("{} {suffix}{}", "x".repeat(61), "y".repeat(61));
        assert!(default(&raw).contains(&raw));
    }
    let raw = format!("{} {}", "z".repeat(65), "w".repeat(65));
    assert!(fmt(&format!("import \"{raw}\" as x")).contains(&raw));
    let raw = format!(
        "  👩‍👩‍👦 e\u{301} 🇦🇺 \\\"{}  xyz{}  ",
        "x".repeat(51),
        "z".repeat(65)
    );
    let out = default(&raw);
    assert!(out.contains(" +\n"));
    let restored = out
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with('"'))
        .map(|l| {
            l.trim_end_matches(" +")
                .strip_prefix('"')
                .unwrap()
                .strip_suffix('"')
                .unwrap()
        })
        .collect::<String>();
    assert_eq!(restored, raw);
}

#[test]
fn modifiers_and_leading_spaces() {
    let words = format!("{} {}", "a".repeat(59), "b".repeat(60));
    for field in [
        format!("x:Text immutable default \"{words}\""),
        format!("x:Text default \"{words}\" immutable"),
    ] {
        let output = fmt(&format!("module M{{record R{{{field}}}}}"));
        assert!(output.contains(" +\n"));
        assert!(output.lines().all(|s| s.len() <= 100));
    }
    let padded = format!("{}{}", " ".repeat(60), "a".repeat(60));
    assert!(default(&padded).contains(&padded));
}
