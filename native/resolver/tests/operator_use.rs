use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;
use serde_json::Value;

const APP: &str = r#"
module M {
 public intent Instant: Integer requires $ >= 0
 public intent Span: Integer requires $ >= 0
 public intent Scaled: Integer requires $ >= 0
 public operator +(Instant, Span): Instant
 public operator -(Span, Span): Span
 public operator *(Instant, Span): Scaled
 public record R { id: Text start: Instant used: Span n: Integer }
 public resource Rows of R {identity(id) supplied}
 public operation append(r: identity[Rows], delay: Span, now: Instant, n: Integer) {
    require { now >= r.start + delay }
    effects { set r { start = r.start + delay, used = r.used - delay, n = r.n + n } }
 }
 public query headroom(limit: Span) {
    from Rows as q where q.used - limit < limit show id = q.id
 }
}
world W { public create M as data }
create W as w build mainBuild {world w}
"#;
fn check(src: &str, pass: bool) -> Value {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".into(), src.into())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(false, 128).unwrap(),
        docs.check(true, 128).unwrap(),
        docs.analyze("main.garns", 128).unwrap(),
    ] {
        assert_eq!(report["passed"], pass, "{}", report["diagnostics"]);
    }
    if !pass {
        return Value::Null;
    }
    let graph = docs.checked_graph("main.garns", 128).unwrap();
    let text = graph.to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
        text
    );
    serde_json::from_str(&text).unwrap()
}

#[test]
fn roundtrip() {
    let v = check(APP, true);
    assert_eq!(v["version"], 2);
    let steps: Vec<_> = v["nodes"]
        .as_object()
        .unwrap()
        .values()
        .filter(|n| n.get("arithmetic").is_some())
        .collect();
    assert_eq!(steps.len(), 4);
}

#[test]
fn wrong_operands() {
    for bad in [
        "delay + r.start",
        "r.start + 1",
        "r.start + now",
        "r.start * delay",
        "r.start + missing",
    ] {
        check(
            &APP.replace("start = r.start + delay", &format!("start = {bad}")),
            false,
        );
    }
}

#[test]
fn source_order_and_required_checks() {
    for condition in [
        "now >= r.start + (delay + delay)",
        "now * delay >= r.start * delay",
        "now >= r.start + delay + delay",
    ] {
        let v = check(&APP.replace("now >= r.start + delay", condition), true);
        for change in [
            "token",
            "operand",
            "check",
            "missing",
            "result",
            "downgrade",
        ] {
            let mut graph = v.clone();
            let expr = graph["nodes"]
                .as_object_mut()
                .unwrap()
                .values_mut()
                .find(|n| n.get("arithmetic").is_some())
                .unwrap();
            let step = &mut expr["arithmetic"][0];
            match change {
                "token" => step["token"] = "/".into(),
                "operand" => step["right"] = Value::Null,
                "check" => step["check_result"] = false.into(),
                "missing" => {
                    expr.as_object_mut().unwrap().remove("arithmetic");
                }
                "result" => expr["result_type"] = Value::Null,
                _ => graph["version"] = 1.into(),
            }
            assert!(
                ResolvedGraph::from_json(&graph.to_string()).is_err(),
                "{change}"
            );
        }
    }
}

#[test]
fn instances_keep_their_own_signatures() {
    let src=APP.replace("public create M as data", "public create M as data public create M as second public operation test(a:data.Instant,b:data.Span,r:identity[data.Rows]) { require {a + b >= a} effects { set r {start = a + b} } }");
    check(&src, true);
    check(&src.replace("b:data.Span", "b:second.Span"), false);
}

#[test]
fn aliases_and_guarded_optionals() {
    for keyword in ["type", "value"] {
        check(
            &APP.replace(
                "public record",
                &format!("public {keyword} Time = Instant public record"),
            )
            .replace("now: Instant", "now: Time")
            .replace("start = r.start + delay", "start = now"),
            true,
        );
    }
    let src = APP
        .replace("now: Instant", "now: optional[Instant]")
        .replace("now >= r.start + delay", "now >= now + delay");
    check(&src, false);
    for guard in ["now != null and", "now == null or"] {
        check(
            &src.replace("now >= now", &format!("{guard} now >= now")),
            true,
        );
    }
}

#[test]
fn unrelated_signatures_preserve_legacy_guard_sums() {
    for sum in ["r.start + now", "now + r.start"] {
        let guard = APP
            .replace("public operator +(Instant, Span): Instant", "")
            .replace("public operator *(Instant, Span): Scaled", "")
            .replace("r.start + delay", sum)
            .replace(&format!("start = {sum}"), "start = now");
        assert_eq!(check(&guard, true)["version"], 2);
        let unselected = guard
            .replace("public operator -(Span, Span): Span", "")
            .replace("used = r.used - delay", "used = delay")
            .replace("q.used - limit", "q.used")
            + " module Extra { public intent U: Integer requires $ >= 0 public operator -(U,U): U }";
        assert_eq!(check(&unselected, true)["version"], 1);
    }
}
