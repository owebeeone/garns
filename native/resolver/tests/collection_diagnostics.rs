//! Reasons and locations for rejected collection expressions and writes.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn check(source: &str) -> Vec<Value> {
    let parser = Parser::embedded().unwrap();
    let files = [("main".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let report = docs.check(false, 128).unwrap();
    report["diagnostics"].as_array().unwrap().clone()
}

fn expect(source: &str, code: &str, message: &str) {
    let ds = check(source);
    assert!(
        ds.iter()
            .any(|d| d["code"] == code && d["message"].as_str().unwrap().contains(message)),
        "{source} {ds:?}"
    );
}

const DATA: &str = "public record R {id:Text; name:Text} public source S of R {key(id)}";
const VIEW: &str = "public view V of R {key(id) select {from S as s show id=s.id,name=s.name}}";

#[test]
fn read_only_targets() {
    let prefix = format!(
        "module M {{{DATA} {VIEW} alias V as First alias First as Chosen public resource Items of R {{identity(id) supplied}}"
    );
    for effect in [
        "set S {name=\"y\"}",
        "remove S",
        "upsert S by(id) {id=\"x\",name=\"y\"}",
        "patch S {name=\"y\"}",
        "remove Items,S",
        "remove S,Items",
    ] {
        for relation in ["S", "V", "Chosen"] {
            let source = format!(
                "{prefix} public operation write() {{effects {{{}}}}}}}",
                effect.replace("S", relation)
            );
            expect(&source, "E_COLLECTION_READ_ONLY", "read-only");
        }
    }
    let ds = check(&format!(
        "{prefix} public operation write() {{effects {{remove S,Chosen; remove missing}}}}}}"
    ));
    assert_eq!(
        ds.iter()
            .filter(|d| d["code"] == "E_COLLECTION_READ_ONLY")
            .count(),
        2,
        "{ds:?}"
    );
    assert!(ds.iter().any(|d| d["code"] == "E_TYPE"), "{ds:?}");
    let mixed = check(&format!(
        "{prefix} public operation write() {{effects {{remove missing,S}}}}}}"
    ));
    for code in ["E_COLLECTION_READ_ONLY", "E_NAME"] {
        assert!(mixed.iter().any(|d| d["code"] == code), "{mixed:?}");
    }
    let shadow =
        format!("{prefix} public operation write(S:identity[Items]) {{effects {{remove S}}}}}}");
    assert!(check(&shadow).is_empty());
}

#[test]
fn missing_members_are_distinct_from_type_errors() {
    expect(
        &format!("module M {{{}}}", DATA.replace("key(id)", "key(missing)")),
        "E_COLLECTION_KEY",
        "missing",
    );
    expect(
        "module M {public record S {id:Text} public resource R of S {identity(id) supplied unique(id) when row.typo}}",
        "E_MEMBER",
        "typo",
    );
    expect(
        "module M {public record S {x:Text rule {missing}}}",
        "E_NAME",
        "missing",
    );
    expect(
        "module M {public record S {x:Text rule {x}}}",
        "E_COLLECTION_TYPE",
        "Boolean",
    );
}

#[test]
fn join_reasons() {
    let prefix = format!(
        "module M {{{DATA} public record Other {{id:Integer}} public source T of Other {{key(id)}}"
    );
    for (clause, message) in [
        ("T as t on s.id == t.id", "nominal"),
        ("S as s on s.id == s.id", "alias"),
        ("S as t on s.id == t.name", "unconditional"),
    ] {
        let view = VIEW.replace("s show", &format!("s join {clause} show"));
        expect(&format!("{prefix} {view}}}"), "E_COLLECTION_JOIN", message);
    }
}

#[test]
fn view_call_contracts() {
    for (expr, reason) in [
        ("present()", "expects"),
        ("matches(true,\"x\")", "Text"),
        ("trim(true)", "Text"),
        ("transaction_time()", "pure view"),
        ("write()", "operation"),
        ("wrapped()", "operation"),
    ] {
        let view = VIEW.replace("s show", &format!("s where {expr} show"));
        expect(
            &format!(
                "module M {{{DATA} public operation write() {{returns {{true}}}} public contextual wrapped()=write() {view}}}"
            ),
            "E_COLLECTION_CALL",
            reason,
        );
    }
    let view = VIEW.replace("s show", "s where write() show");
    let ds = check(&format!(
        "module M {{{DATA} public operation write() {{returns {{true}}}} {view}}}"
    ));
    for code in ["E_NATIVE_REPORT_UNSUPPORTED", "E_COLLECTION_CALL"] {
        assert!(ds.iter().any(|d| d["code"] == code), "{ds:?}");
    }
    let view = VIEW.replace("name=s.name", "name=choose(b=\"B\",a=\"A\")");
    expect(
        &format!("module M {{{DATA} public contextual choose(a:Text,b:Text)=a {view}}}"),
        "E_COLLECTION_CALL",
        "positional",
    );
    for helper in [
        "public policy Allowed(value:Text):true",
        "requires pure function Allowed(value:Text):Boolean",
    ] {
        let view = VIEW.replace("select", "authority {Allowed} select");
        expect(
            &format!("module M {{{DATA} {helper} {view}}}"),
            "E_COLLECTION_CALL",
            "explicit arguments",
        );
    }
    let view = VIEW.replace("from S as s", "S");
    expect(
        &format!("module M {{{DATA} {view}}}"),
        "E_COLLECTION_QUERY",
        "from query",
    );
}

#[test]
fn query_comparison_reason() {
    expect(
        "module M {public intent A:Text public intent B:Text public record R {id:A} public source S of R {key(id)} public query q(actor:B) {from S as s where s.id == actor show id=s.id}}",
        "E_TYPE",
        "nominal",
    );
}

#[test]
fn read_only_recovery_preserves_parameter_errors() {
    let run = |effect: &str| {
        check(&format!(
            "module M {{{DATA} resource Items of R {{identity(id) supplied}} operation w(p:Text,q:identity[Items]) {{effects {{{effect}}}}}}}"
        ))
    };
    for (verb, suffix, code, message) in [
        (
            "remove",
            " where true",
            "E_TYPE",
            "filtered mutation of an operation parameter",
        ),
        (
            "set",
            " where true {name=\"x\"}",
            "E_NATIVE_REPORT_UNSUPPORTED",
            "filtered mutation of an operation parameter",
        ),
        (
            "remove",
            "",
            "E_TYPE",
            "remove requires an identity parameter",
        ),
        (
            "set",
            " {name=\"x\"}",
            "E_TYPE",
            "expected a required identity parameter",
        ),
    ] {
        for targets in ["p", "S", "S,p", "p,S", "missing,p,S"] {
            let effect = format!("{verb} {targets}{suffix}");
            let ds = run(&effect);
            let count = |c: &str| ds.iter().filter(|d| d["code"] == c).count();
            assert_eq!(
                count("E_COLLECTION_READ_ONLY"),
                usize::from(targets.contains('S')),
                "{effect} {ds:?}"
            );
            assert_eq!(
                count("E_NAME"),
                usize::from(targets.contains("missing")),
                "{effect} {ds:?}"
            );
            assert_eq!(
                ds.iter()
                    .filter(|d| d["code"] == code && d["message"] == message)
                    .count(),
                usize::from(targets.contains('p')),
                "{effect} {ds:?}"
            );
        }
    }
    assert!(run("remove q").is_empty());
    for effect in ["remove S,q", "set q,S {name=\"x\"}"] {
        let ds = run(effect);
        assert_eq!(ds.len(), 1, "{effect} {ds:?}");
        assert_eq!(ds[0]["code"], "E_COLLECTION_READ_ONLY");
    }
}
