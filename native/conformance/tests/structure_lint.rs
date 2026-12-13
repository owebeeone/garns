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

/// The macros whose arguments are compared.
const COMPARING_MACROS: [&str; 5] = ["assert_eq!", "assert_ne!", "debug_assert_eq!", "debug_assert_ne!", "matches!"];
/// Calls skipped between an operand and its comparison.
const CONVERSIONS: [&str; 6] = [".as_str()", ".as_ref()", ".as_deref()", ".to_string()", ".to_owned()", ".clone()"];

/// The opening delimiter after optional whitespace at `from`, and its matching close.
fn delimited(code: &str, from: usize) -> Option<(usize, usize)> {
    let b = code.as_bytes();
    let open = from + code[from..].len() - code[from..].trim_start().len();
    let close = match b.get(open)? {
        b'(' => b')',
        b'[' => b']',
        b'{' => b'}',
        _ => return None,
    };
    let mut depth = 0;
    for (j, &c) in b.iter().enumerate().skip(open) {
        if c == b[open] {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return Some((open, j));
            }
        }
    }
    None
}

/// Offset of the argument list after a method or path separator in blanked code.
fn comparison_call(tail: &str) -> Option<usize> {
    for method in ["eq", "ne", "contains"] {
        if let Some(args) = tail.trim_start().strip_prefix(method) {
            let args = args.trim_start();
            if args.starts_with('(') {
                return Some(tail.len() - args.len());
            }
        }
    }
    None
}

/// Stop before the arms. A closure or block inside the scrutinee can have its own braces.
fn match_body(code: &str, from: usize) -> Option<usize> {
    let mut pos = from;
    while let Some(offset) = code[pos..].find(['(', '[', '{']) {
        let open = pos + offset;
        if code.as_bytes()[open] == b'{' && !code[from..open].trim().is_empty() {
            return Some(open);
        }
        pos = delimited(code, open)?.1 + 1;
    }
    None
}

/// Arguments of comparing macros and calls, and scrutinees of match expressions.
fn comparison_spans(code: &str) -> Vec<(usize, usize)> {
    let b = code.as_bytes();
    let mut spans = Vec::new();
    for name in COMPARING_MACROS {
        for at in occurrences(code, name).filter(|&at| at == 0 || !is_ident(b[at - 1])) {
            spans.extend(delimited(code, at + name.len()));
        }
    }
    for separator in [".", "::"] {
        for at in occurrences(code, separator) {
            let start = at + separator.len();
            if let Some(offset) = comparison_call(&code[start..]) {
                spans.extend(delimited(code, start + offset));
            }
        }
    }
    for at in occurrences(code, "match").filter(|&at| is_word_at(code, at, 5) && !code[..at].ends_with("r#")) {
        if let Some(body) = match_body(code, at + 5) {
            spans.push((at, body));
        }
    }
    spans
}

/// The start of the expression that ends at `at` (identifiers, paths, fields, calls).
fn expression_start(code: &str, at: usize) -> usize {
    let b = code.as_bytes();
    let mut j = at;
    while j > 0 && (is_ident(b[j - 1]) || b" .&*()[]:".contains(&b[j - 1])) {
        j -= 1;
    }
    j
}

/// True when the operand at `at..end` of blanked `code` is compared: beside `==` or
/// `!=` (after conversions such as `.as_str()`), an equality receiver or inside a span.
/// Membership checks inspect the argument. A message can be searched for rendering tests.
fn compared(code: &str, at: usize, end: usize, spans: &[(usize, usize)]) -> bool {
    let mut after = code[end..].trim_start();
    while let Some(conversion) = CONVERSIONS.iter().find(|c| after.starts_with(*c)) {
        after = after[conversion.len()..].trim_start();
    }
    let before = code[..expression_start(code, at)].trim_end();
    ["==", "!=", ".eq(", ".ne("].iter().any(|op| after.starts_with(op))
        || before.ends_with("==")
        || before.ends_with("!=")
        || spans.iter().any(|&(open, close)| open < at && end <= close)
}

/// The name a literal at `at` is bound to by `const`, `static` or `let`, if any.
fn bound_name(code: &str, at: usize) -> Option<&str> {
    let before = code[..at].trim_end().strip_suffix('=')?;
    if before.ends_with(['=', '!', '<', '>']) {
        return None;
    }
    let statement = &before[before.rfind([';', '{', '}']).map_or(0, |p| p + 1)..];
    let mut words = statement.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty());
    words.find(|w| ["const", "static", "let"].contains(w))?;
    words.find(|w| *w != "mut")
}

/// Code literals compared directly, or through a name they are bound to.
fn literal_rule(text: &str, out: &mut Vec<Violation>) {
    let code = blank(text);
    let spans = comparison_spans(&code);
    let prefix = ["\"", "E", "_"].concat();
    for at in occurrences(text, &prefix) {
        let end = text[at + 1..].find('"').map_or(text.len(), |p| at + 2 + p);
        if compared(&code, at, end, &spans) {
            out.push(Violation { rule: "code literal comparison", line: line_of(text, at) });
        }
        let Some(name) = bound_name(&code, at) else {
            continue;
        };
        let uses = occurrences(&code, name).filter(|&u| is_word_at(&code, u, name.len()) && u + name.len() < at);
        let after = occurrences(&code, name).filter(|&u| is_word_at(&code, u, name.len()) && u > end);
        for u in uses.chain(after).filter(|&u| compared(&code, u, u + name.len(), &spans)) {
            out.push(Violation { rule: "code literal comparison", line: line_of(text, u) });
        }
    }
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
    literal_rule(text, out);
    let unsupported = [".contains(\"", "UNSUP", "PORTED\")"].concat();
    for at in occurrences(text, &unsupported) {
        out.push(Violation { rule: "message search", line: line_of(text, at) });
    }
}

/// Rules that run on text with comments and strings blanked.
fn code_rules(krate: &str, rel: &str, text: &str, exempt_compare: bool, out: &mut Vec<Violation>) {
    let code = blank(text);
    let spans = comparison_spans(&code);
    let mut push = |rule: &'static str, at: usize| out.push(Violation { rule, line: line_of(&code, at) });
    for field in ["code", "message"] {
        for at in occurrences(&code, field).filter(|&at| is_word_at(&code, at, field.len()) && code[..at].trim_end().ends_with('.')) {
            if !exempt_compare && compared(&code, at, at + field.len(), &spans) {
                push("code comparison", at);
            }
        }
    }
    let allowed = match (krate, rel) {
        ("kernel", "src/packs.rs") => 6,
        ("kernel", "src/recipe_sets.rs") => 1,
        _ => 0,
    };
    let unreachable: Vec<usize> = occurrences(&code, "unreachable!")
        .filter(|&at| (at == 0 || !is_ident(code.as_bytes()[at - 1])) && delimited(&code, at + "unreachable!".len()).is_some())
        .collect();
    if (krate == "engine" || krate == "kernel") && unreachable.len() > allowed {
        push("unreachable", unreachable[allowed]);
    }
    for at in occurrences(&code, "as *const").chain(occurrences(&code, "as *mut")) {
        let statement = code[at..].split(';').next().unwrap_or("");
        if statement.contains("as usize") {
            push("pointer key", at);
        }
    }
    for at in occurrences(&code, ".addr()").chain(occurrences(&code, ".expose_provenance()")) {
        push("pointer key", at);
    }
    if krate == "engine" {
        let c = code.as_str();
        let atomics = occurrences(c, "Atomic")
            .filter(|&at| (at == 0 || !is_ident(c.as_bytes()[at - 1])) && c.as_bytes().get(at + 6).is_some_and(u8::is_ascii_uppercase));
        let words = ["RefCell", "Cell", "Mutex", "static mut", "thread_local!"].into_iter();
        let words = words.flat_map(|word| occurrences(c, word).filter(move |&at| is_word_at(c, at, word.len())));
        for at in words.chain(atomics) {
            if rel != "src/db.rs" {
                push("shared mutable state", at);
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

/// The evading forms of the Phase 0 exit review (Code P3-1), each of which now fires.
#[test]
fn comparisons_through_macros_methods_names_and_spans_fire() {
    let code = e_code("X");
    let literal = [
        format!("assert_eq!(d.text, \"{code}\");\n"),
        format!("assert_ne!(\"{code}\", d.text);\n"),
        format!("debug_assert_eq!(d.text, \"{code}\");\n"),
        format!("debug_assert_ne! (d.text, \"{code}\");\n"),
        format!("let f = d.text.eq(\"{code}\");\n"),
        format!("let f = \"{code}\".ne(&d.text);\n"),
        format!("let f = \"{code}\".to_owned() == t;\n"),
        format!("let f = matches!(\n    d.text.as_str(),\n    \"{code}\"\n);\n"),
        format!("const C: &str = \"{code}\";\nfn f(t: &str) -> bool {{ t == C }}\n"),
        format!("fn f(t: &str) -> bool {{ C.eq(t) }}\npub const C: &str = \"{code}\";\n"),
        format!("let c = \"{code}\";\nassert_eq!(t, c);\n"),
    ];
    for text in &literal {
        assert!(rules("engine", "src/a.rs", text).contains(&"code literal comparison"), "{text}");
        assert!(rules("cases", "src/compare.rs", text).is_empty(), "{text}");
    }
    let named = format!("const C: &str = \"{code}\";\nlet d = Diagnostic::new(C);\n");
    assert!(rules("engine", "src/a.rs", &named).is_empty(), "a named code that is only emitted");
    for field in ["code", "message"] {
        let fields = [
            format!("assert_eq!(d.{field}, x);\n"),
            format!("assert_ne!(x, d.{field});\n"),
            format!("debug_assert_eq!(d.{field}.as_str(), x);\n"),
            format!("debug_assert_ne!(x, d.{field});\n"),
            format!("let f = d.{field}.eq(x);\n"),
            format!("let f = d.{field}.as_str().ne(x);\n"),
            format!("let f = x.eq(&d.{field});\n"),
            format!("let f = d.{field}.as_str() == x;\n"),
            format!("let f = matches!(\n    d.{field}.as_str(),\n    x\n);\n"),
        ];
        for text in &fields {
            assert!(rules("engine", "src/a.rs", text).contains(&"code comparison"), "{text}");
            assert!(rules("cases", "src/compare.rs", text).is_empty(), "{text}");
        }
        assert!(rules("engine", "src/a.rs", &format!("let n = d.{field}.len();\nlet s = d.{field}.clone();\n")).is_empty());
    }
}

#[test]
fn diagnostic_patterns_membership_and_qualified_equality_fire() {
    let code = e_code("X");
    for field in ["code", "message"] {
        for text in [
            format!("match d.{field}.as_str() {{ \"{code}\" => true, _ => false }}"),
            format!("match (read(|| {{ d.\n{field} }})) {{ x => x }}"),
            format!("[\"{code}\"].contains(&d.{field}.as_str())"),
            format!("set. /* membership */ contains (\n &d.{field}\n)"),
            format!("std::cmp::PartialEq::eq(&d.{field}, \"{code}\")"),
            format!("<String as PartialEq>::ne (other, &d.{field})"),
        ] {
            assert!(rules("engine", "src/a.rs", &text).contains(&"code comparison"), "{text}");
            assert!(rules("cases", "src/compare.rs", &text).is_empty(), "{text}");
        }
    }
    for text in [format!("set.contains(&\"{code}\")"), format!("PartialEq::eq(x, &\"{code}\")")] {
        assert!(rules("engine", "src/a.rs", &text).contains(&"code literal comparison"), "{text}");
    }
    for text in [
        "match kind { X => emit(d.code), _ => emit(d.message) }",
        "assert!(failure.message.contains(\"F[]\"));",
        "let rematch = f(d.code); let x = contains_extra(&d.message);",
        "// match d.code {\nlet x = \"set.contains(&d.message)\";",
    ] {
        assert!(rules("engine", "src/a.rs", text).is_empty(), "{text}");
    }
}

#[test]
fn unreachable_spacing_pointer_addresses_and_atomics_fire() {
    for site in ["fn a() { unreachable! (\"x\") }\n", "fn a() { unreachable!{} }\n", "fn a() { unreachable![] }\n"] {
        assert!(rules("engine", "src/a.rs", site).contains(&"unreachable"), "{site}");
        assert!(rules("kernel", "src/recipe_sets.rs", site).is_empty(), "{site}");
    }
    for key in ["let k = std::ptr::from_ref(p).addr();\n", "let k = p.expose_provenance();\n", "let k = p as *mut T as usize;\n"] {
        assert!(rules("cases", "src/a.rs", key).contains(&"pointer key"), "{key}");
    }
    assert!(rules("engine", "src/a.rs", "static N: AtomicUsize = AtomicUsize::new(0);\n").contains(&"shared mutable state"));
    assert!(rules("engine", "src/db.rs", "static N: AtomicUsize = AtomicUsize::new(0);\n").is_empty());
    assert!(rules("engine", "src/a.rs", "let atomic = Atomicity::new();\nlet a = NonAtomicX;\n").is_empty());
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
