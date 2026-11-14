//! The structure lint (plan §3.10), standard library only. Raw-text rules run first,
//! then comments and strings are blanked and the remaining rules run. Scope: the Rust
//! sources of `garns_kernel`, `garns_engine`, `garns_cases` and `garns_conformance`,
//! tests included. The rule vocabulary below is assembled from parts so that this file
//! passes its own rules.

use garns_conformance::size::{rust_files, size_report};
use std::path::Path;

const CRATES: [&str; 4] = ["kernel", "engine", "cases", "conformance"];

#[derive(Debug)]
struct Violation {
    rule: &'static str,
    line: usize,
}

fn banned_words() -> Vec<String> {
    vec![["ret", "ained"].concat(), ["leg", "acy"].concat(), ["par", "ity"].concat(), ["v", "2"].concat()]
}

fn is_ident(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

fn line_of(text: &str, at: usize) -> usize {
    text[..at].bytes().filter(|&b| b == b'\n').count() + 1
}

/// Replaces comments, string literals and character literals with spaces, keeping
/// newlines and byte offsets.
fn blank(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = b.to_vec();
    let (mut i, n) = (0, b.len());
    let wipe = |out: &mut Vec<u8>, from: usize, to: usize| {
        for byte in &mut out[from..to] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
    };
    while i < n {
        let end = if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            b[i..].iter().position(|&c| c == b'\n').map_or(n, |p| i + p)
        } else if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
            let (mut depth, mut j) = (0, i);
            loop {
                if b[j..].starts_with(b"/*") {
                    depth += 1;
                    j += 2;
                } else if b[j..].starts_with(b"*/") {
                    depth -= 1;
                    j += 2;
                } else {
                    j += 1;
                }
                if depth == 0 || j >= n {
                    break j.min(n);
                }
            }
        } else if b[i] == b'r' && (i == 0 || !is_ident(b[i - 1])) && raw_string_hashes(b, i + 1).is_some() {
            let hashes = raw_string_hashes(b, i + 1).unwrap_or(0);
            let close = [b"\"".to_vec(), vec![b'#'; hashes]].concat();
            let from = i + 2 + hashes;
            b[from..].windows(close.len()).position(|w| w == close).map_or(n, |p| from + p + close.len())
        } else if b[i] == b'"' {
            let mut j = i + 1;
            while j < n && b[j] != b'"' {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            (j + 1).min(n)
        } else if b[i] == b'\'' {
            char_literal_end(b, i).unwrap_or(i)
        } else {
            i
        };
        if end > i {
            wipe(&mut out, i, end);
            i = end;
        } else {
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The `#` count when a raw string's hashes and opening quote start at `at`.
fn raw_string_hashes(b: &[u8], at: usize) -> Option<usize> {
    let hashes = b[at..].iter().take_while(|&&c| c == b'#').count();
    (b.get(at + hashes) == Some(&b'"')).then_some(hashes)
}

/// The end of a character literal at `i`, or `None` for a lifetime.
fn char_literal_end(b: &[u8], i: usize) -> Option<usize> {
    if b.get(i + 1) == Some(&b'\\') {
        return b[i + 3..].iter().position(|&c| c == b'\'').map(|p| i + 3 + p + 1);
    }
    let width = match *b.get(i + 1)? {
        c if c < 0x80 => 1,
        c if c >= 0xF0 => 4,
        c if c >= 0xE0 => 3,
        _ => 2,
    };
    (b.get(i + 1 + width) == Some(&b'\'')).then_some(i + width + 2)
}

fn occurrences<'a>(text: &'a str, needle: &'a str) -> impl Iterator<Item = usize> + 'a {
    text.match_indices(needle).map(|(at, _)| at)
}

fn is_word_at(text: &str, at: usize, len: usize) -> bool {
    let b = text.as_bytes();
    (at == 0 || !is_ident(b[at - 1])) && b.get(at + len).is_none_or(|&c| !is_ident(c))
}

/// Raw-text rules: banned words and code or message comparison by string literal.
fn raw_rules(rel: &str, text: &str, exempt_compare: bool, out: &mut Vec<Violation>) {
    let lower = format!("{rel}\n{text}").to_lowercase();
    let skipped = rel.matches('\n').count() + 1;
    for word in banned_words() {
        for at in occurrences(&lower, &word) {
            let b = lower.as_bytes();
            let short = word.len() < 3;
            let whole = !short
                || ((at == 0 || !b[at - 1].is_ascii_alphanumeric()) && b.get(at + word.len()).is_none_or(|c| !c.is_ascii_alphanumeric()));
            if whole {
                out.push(Violation { rule: "banned word", line: line_of(&lower, at).saturating_sub(skipped) });
            }
        }
    }
    if exempt_compare {
        return;
    }
    let prefix = ["\"", "E", "_"].concat();
    for at in occurrences(text, &prefix) {
        let literal_end = text[at + 1..].find('"').map_or(text.len(), |p| at + 2 + p);
        let before = text[..at].trim_end();
        let after = text[literal_end..].trim_start();
        let line_start = text[..at].rfind('\n').map_or(0, |p| p + 1);
        let in_matches = text[line_start..at].contains("matches!");
        let compared = ["==", "!="].iter().any(|op| before.ends_with(op) || after.starts_with(op));
        if compared || in_matches {
            out.push(Violation { rule: "code literal comparison", line: line_of(text, at) });
        }
    }
    let unsupported = [".contains(\"", "UNSUP", "PORTED\")"].concat();
    for at in occurrences(text, &unsupported) {
        out.push(Violation { rule: "message search", line: line_of(text, at) });
    }
}

/// True when the operand ending at `end` (or starting at `start`) is compared.
fn compared_field(code: &str, at: usize, len: usize) -> bool {
    let after = code[at + len..].trim_start();
    if after.starts_with("==") || after.starts_with("!=") {
        return true;
    }
    let b = code.as_bytes();
    let mut j = at;
    while j > 0 && (is_ident(b[j - 1]) || b" .&*()[]".contains(&b[j - 1])) {
        j -= 1;
    }
    let before = code[..j].trim_end();
    before.ends_with("==") || before.ends_with("!=")
}

/// Rules that run on text with comments and strings blanked.
fn code_rules(krate: &str, rel: &str, text: &str, exempt_compare: bool, out: &mut Vec<Violation>) {
    let code = blank(text);
    let mut push = |rule: &'static str, at: usize| out.push(Violation { rule, line: line_of(&code, at) });
    for field in [".code", ".message"] {
        for at in occurrences(&code, field).filter(|&at| code.as_bytes().get(at + field.len()).is_none_or(|&c| !is_ident(c))) {
            if !exempt_compare && compared_field(&code, at, field.len()) {
                push("code comparison", at);
            }
        }
    }
    let allowed = match (krate, rel) {
        ("kernel", "src/packs.rs") => 6,
        ("kernel", "src/recipe_sets.rs") => 1,
        _ => 0,
    };
    let unreachable: Vec<usize> = occurrences(&code, "unreachable!(").collect();
    if (krate == "engine" || krate == "kernel") && unreachable.len() > allowed {
        push("unreachable", unreachable[allowed]);
    }
    for at in occurrences(&code, "as *const") {
        let statement = code[at..].split(';').next().unwrap_or("");
        if statement.contains("as usize") {
            push("pointer key", at);
        }
    }
    if krate == "engine" {
        for word in ["RefCell", "Cell", "Mutex", "static mut", "thread_local!"] {
            for at in occurrences(&code, word).filter(|&at| is_word_at(&code, at, word.len())) {
                if rel != "src/db.rs" {
                    push("shared mutable state", at);
                }
            }
        }
        for at in occurrences(&code, "use super::*") {
            push("glob import", at);
        }
    }
    function_rules(rel, &code, out);
}

fn function_rules(rel: &str, code: &str, out: &mut Vec<Violation>) {
    let b = code.as_bytes();
    for at in occurrences(code, "fn ").filter(|&at| is_word_at(code, at, 2)) {
        let name: String = code[at + 3..].chars().take_while(|&c| c.is_alphanumeric() || c == '_').collect();
        if name.is_empty() {
            continue;
        }
        let mut depth = 0;
        let open = (at..b.len()).find(|&j| {
            match b[j] {
                b'(' | b'[' => depth += 1,
                b')' | b']' => depth -= 1,
                _ => {}
            }
            depth == 0 && (b[j] == b'{' || b[j] == b';')
        });
        let Some(open) = open.filter(|&j| b[j] == b'{') else {
            continue;
        };
        let mut braces = 0;
        let close = (open..b.len()).find(|&j| {
            braces += i32::from(b[j] == b'{') - i32::from(b[j] == b'}');
            braces == 0
        });
        let length = close.map_or(0, |c| line_of(code, c) - line_of(code, at) + 1);
        let limit = if rel == "src/execution/tests.rs" && name == "fixture" { 126 } else { 120 };
        if length > limit {
            out.push(Violation { rule: "function size", line: line_of(code, at) });
        }
    }
}

/// Lints one file. `rel` is the path inside the crate, with `/` separators.
fn lint_file(krate: &str, rel: &str, text: &str) -> Vec<Violation> {
    let mut out = Vec::new();
    let exempt_compare = krate == "cases" && rel == "src/compare.rs";
    raw_rules(rel, text, exempt_compare, &mut out);
    code_rules(krate, rel, text, exempt_compare, &mut out);
    let limit = match (krate, rel) {
        ("kernel", "src/packs.rs") => 1030,
        ("engine", "src/execution/tests.rs") => 740,
        _ => 800,
    };
    if text.lines().count() > limit {
        out.push(Violation { rule: "file size", line: limit + 1 });
    }
    out
}

fn native() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("native directory")
}

#[test]
fn the_tree_passes_the_structure_lint() {
    let mut failures = Vec::new();
    let mut files = 0;
    for krate in CRATES {
        let dir = native().join(krate);
        for path in rust_files(&dir) {
            let rel = path.strip_prefix(&dir).expect("under crate").to_string_lossy().replace('\\', "/");
            let text = std::fs::read_to_string(&path).expect("readable source");
            files += 1;
            for v in lint_file(krate, &rel, &text) {
                failures.push(format!("{krate}/{rel}:{}: {}", v.line, v.rule));
            }
        }
    }
    println!("structure lint: {files} files");
    assert!(failures.is_empty(), "structure lint failures:\n{}", failures.join("\n"));
}

#[test]
fn the_size_report_prints() {
    let report = size_report(native());
    println!("{report}");
    assert!(report.contains("cases") && report.contains("conformance"));
}

fn rules(krate: &str, rel: &str, text: &str) -> Vec<&'static str> {
    lint_file(krate, rel, text).into_iter().map(|v| v.rule).collect()
}

fn e_code(suffix: &str) -> String {
    ["E", "_", suffix].concat()
}

#[test]
fn banned_words_fire_in_comments_names_and_paths() {
    for word in banned_words() {
        assert!(rules("cases", "src/a.rs", &format!("// about the {word} way\n")).contains(&"banned word"));
        assert!(rules("cases", "src/a.rs", &format!("fn {word}_x() {{}}\n")).contains(&"banned word"));
        assert!(rules("cases", &format!("src/{word}.rs"), "fn a() {}\n").contains(&"banned word"));
    }
    let version = banned_words().pop().expect("last word");
    assert!(rules("cases", "src/a.rs", &format!("let x = a{version}b;\nlet y = 1;\n")).is_empty());
}

#[test]
fn code_and_message_comparisons_fire_unless_exempt() {
    let literal = format!("if d.text == \"{}\" {{}}\n", e_code("A"));
    assert!(rules("engine", "src/a.rs", &literal).contains(&"code literal comparison"));
    let matched = format!("assert!(matches!(d.text, \"{}\"));\n", e_code("A"));
    assert!(rules("engine", "src/a.rs", &matched).contains(&"code literal comparison"));
    let arm = format!("match t {{ \"{}\" => 1, _ => 2 }}\n", e_code("A"));
    assert!(rules("engine", "src/a.rs", &arm).is_empty());
    let message = format!("let f = m.contains(\"{}\");\n", ["UNSUP", "PORTED"].concat());
    assert!(rules("engine", "src/a.rs", &message).contains(&"message search"));
    for field in ["code", "message"] {
        assert!(rules("engine", "src/a.rs", &format!("let f = a.{field} == b;\n")).contains(&"code comparison"));
        assert!(rules("engine", "src/a.rs", &format!("let f = a != b.{field};\n")).contains(&"code comparison"));
        assert!(rules("engine", "src/a.rs", &format!("let f = a.{field}.clone();\n")).is_empty());
        assert!(rules("engine", "src/a.rs", &format!("// a.{field} == b\nlet s = \"a.{field} == b\";\n")).is_empty());
    }
    assert!(rules("cases", "src/compare.rs", &literal).is_empty());
    assert!(rules("cases", "src/compare.rs", "let f = a.code == b.code;\n").is_empty());
    assert!(rules("cases", "src/other.rs", "let f = a.code == b.code;\n").contains(&"code comparison"));
}

#[test]
fn unreachable_is_limited_to_the_kernel_allow_list() {
    let site = "fn a() { unreachable!(\"x\") }\n";
    assert!(rules("engine", "src/a.rs", site).contains(&"unreachable"));
    assert!(rules("kernel", "src/a.rs", site).contains(&"unreachable"));
    assert!(rules("kernel", "src/recipe_sets.rs", site).is_empty());
    assert!(rules("kernel", "src/recipe_sets.rs", &site.repeat(2)).contains(&"unreachable"));
    assert!(rules("kernel", "src/packs.rs", &site.repeat(6)).is_empty());
    assert!(rules("kernel", "src/packs.rs", &site.repeat(7)).contains(&"unreachable"));
    assert!(rules("engine", "src/a.rs", "// unreachable!(\"x\")\nlet s = \"unreachable!(\";\n").is_empty());
}

#[test]
fn pointer_keys_shared_state_and_glob_imports_fire() {
    assert!(rules("cases", "src/a.rs", "let k = p as *const T as usize;\n").contains(&"pointer key"));
    assert!(rules("cases", "src/a.rs", "let k = p as *const T; let n = 1 as usize;\n").is_empty());
    for word in ["RefCell<u8>", "Cell<u8>", "Mutex<u8>", "static mut X: u8"] {
        assert!(rules("engine", "src/a.rs", &format!("struct S {{ f: {word} }}\n")).contains(&"shared mutable state"));
        assert!(rules("engine", "src/db.rs", &format!("struct S {{ f: {word} }}\n")).is_empty());
        assert!(rules("cases", "src/a.rs", &format!("struct S {{ f: {word} }}\n")).is_empty());
    }
    assert!(rules("engine", "src/a.rs", "thread_local! { static X: u8 = 0; }\n").contains(&"shared mutable state"));
    assert!(rules("engine", "src/a.rs", "struct S { f: OnceCell<u8> }\n").is_empty());
    assert!(rules("engine", "src/a.rs", "use super::*;\n").contains(&"glob import"));
    assert!(rules("kernel", "src/a.rs", "use super::*;\n").is_empty());
}

#[test]
fn file_and_function_sizes_fire_with_their_exemptions() {
    let lines = |n: usize| "let x = 1;\n".repeat(n);
    assert!(rules("cases", "src/a.rs", &lines(800)).is_empty());
    assert!(rules("cases", "src/a.rs", &lines(801)).contains(&"file size"));
    assert!(rules("kernel", "src/packs.rs", &lines(1030)).is_empty());
    assert!(rules("kernel", "src/packs.rs", &lines(1031)).contains(&"file size"));
    assert!(rules("engine", "src/execution/tests.rs", &lines(740)).is_empty());
    assert!(rules("engine", "src/execution/tests.rs", &lines(741)).contains(&"file size"));
    let function = |n: usize, name: &str| format!("fn {name}() {{\n{}}}\n", lines(n - 2));
    assert!(rules("cases", "src/a.rs", &function(120, "f")).is_empty());
    assert!(rules("cases", "src/a.rs", &function(121, "f")).contains(&"function size"));
    assert!(rules("engine", "src/execution/tests.rs", &function(126, "fixture")).is_empty());
    assert!(rules("engine", "src/execution/tests.rs", &function(127, "fixture")).contains(&"function size"));
    assert!(rules("engine", "src/execution/tests.rs", &function(126, "other")).contains(&"function size"));
    let braces = "fn f() {\n let c = '{'; let s = \"}\";\n}\n";
    assert!(rules("cases", "src/a.rs", braces).is_empty());
}

#[test]
fn blanking_handles_raw_strings_lifetimes_and_nesting() {
    let text = "let a = r#\"x \" == y\"#; fn f<'a>(x: &'a u8) {} /* a /* b */ c */ let b = '\\'';\n";
    let blanked = blank(text);
    assert_eq!(blanked.len(), text.len());
    assert!(blanked.contains("fn f<'a>(x: &'a u8) {}"));
    assert!(!blanked.contains('=') || !blanked.contains("== y"));
    assert!(!blanked.contains("/*") && !blanked.contains("b */"));
}
