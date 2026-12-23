use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn verify(source: &str, error: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for strict in [false, true] {
        let report = docs.check(strict, 128).unwrap();
        let ds = report["diagnostics"].as_array().unwrap();
        if let Some(code) = error {
            assert!(ds.iter().any(|d| d["code"] == code), "{source} {report}");
        } else {
            assert!(ds.is_empty(), "{source} {ds:?}");
            let pending = report["coverage"]["pending"].as_u64().unwrap();
            let expected = if strict && pending > 0 { 3 } else { 0 };
            assert_eq!(report["exit_code"], expected, "{source} {report}");
        }
    }
}

#[test]
fn wrapped_resource_key() {
    let source = "module Team {public intent Ref[target T:resource]:identity[T] public record Entity {id:Text} public resource Items of Entity {identity(id) supplied} public record R {id:Ref[Items]} public source S of R {key(id)} public record Other {id:identity[Items]} public source T of Other {key(id)} public view V of R {key(id) select {from S as s join T as t on s.id == t.id show id=s.id}}} create Team as a create Team as b";
    verify(source, None);
    verify(
        &format!(
            "{source} module Uses {{public view Bad of a.R {{key(id) select {{from a.S as s join b.T as t on s.id == t.id show id=s.id}}}}}}"
        ),
        Some("E_COLLECTION_JOIN"),
    );
}

#[test]
fn alias_query() {
    let source = "module Scalars {public intent UserId:Text public intent IssueId:Text}
module Rows[public component S:Scalars.Surface] {
 public record Issue {id:S.IssueId}
 public resource Issues of Issue {identity(id) supplied}
 public record Assignment {issue:identity[Issues] assignee:S.UserId}
 public resource Assignments of Assignment {identity(issue,assignee) natural}
}
module Bundle {
 public create Scalars as S
 public alias S as Same
 public create Rows[Same] as Work
}
module Actions[component D:Bundle.Surface] {
 requires context actor:D.S.UserId
 query Assigned() {from D.Work.Assignments as assignment
  join D.Work.Issues as issue on issue.id == assignment.issue.id
  where assignment.assignee == actor show selectedIssue=issue.id}
}
create Bundle as east create Bundle as west
create Actions[east] as eastActions create Actions[west] as westActions";
    verify(source, None);
    verify(
        &source.replace("assignment.issue.id", "assignment.assignee"),
        Some("E_COLLECTION_JOIN"),
    );
}

#[test]
fn inherited_host() {
    for base in ["conforms Hidden {}", "{conforms Hidden}"] {
        verify(
            &format!(
                "module M {{public extern signature Proof {{function valid():Boolean}} public trait Hidden {{proof:Proof}} public record Payload {base} public operation leak(payload:Payload) {{}}}}"
            ),
            Some("E_HOST_EVIDENCE_INPUT"),
        );
    }
}

#[test]
fn collection_limits() {
    for declaration in [
        "primitive Data {base Integer; minimum 0}",
        "enum Choices {a,b} public intent Data:Choices subset {a}",
        "format Data:Text {max_bytes 4}",
    ] {
        verify(
            &format!(
                "module M {{public {declaration} public record R {{id:Text; data:list[Data]}} public source S of R {{key(id)}}}}"
            ),
            Some("E_COLLECTION_CONTRACT"),
        );
    }
}

#[test]
fn collection_override() {
    let source = "module Base {public record R {id:Text;tag:Text} public replaceable source S of R {key(id)}} module Child inherits Base {public override source S of R {key(id)}}";
    let changed = source.replace(
        "public override source S of R",
        "public record X {id:Integer} public override source S of X",
    );
    verify(&changed, Some("E_OVERRIDE_CONTRACT"));
    verify(
        &format!("{changed} create Child as c"),
        Some("E_OVERRIDE_CONTRACT"),
    );
    verify(&changed.replace("id:Integer", "id:Text"), None);
    verify(&format!("{source} create Child as c"), None);
    verify(
        "module Base[type T] {public record R {id:Text;tag:T} public replaceable source S of R {key(id)}} module Child[type U] inherits Base[U] {public override source S of R {key(id)}} create Child[Text] as c",
        None,
    );
    verify(source, None);
    verify(
        &source.replace(
            "override source S of R {key(id)",
            "override source S of R {key(tag)",
        ),
        Some("E_OVERRIDE_CONTRACT"),
    );
    verify(
        "module Base {public record R {id:Text} public source S of R {key(id)} public replaceable view V of R {key(id) select {from S as s show id=s.id}}} module Child inherits Base {public override contextual view V of R {key(id) select {from S as s show id=s.id}}}",
        Some("E_OVERRIDE_CONTRACT"),
    );
}

#[test]
fn bound_collection_keys() {
    let source = "module Base[type T] {public record Key {code:T} public record R {id:Key} public replaceable source S of R {key(id.code)}} module Child[type U] inherits Base[U] {public record OtherKey {code:Text} public record X {id:OtherKey} public override source S of X {key(id.code)}}";
    verify(source, None);
    verify(&format!("{source} create Child[Text] as c"), None);
    verify(
        &format!("{source} create Child[Integer] as c"),
        Some("E_OVERRIDE_CONTRACT"),
    );
}

#[test]
fn list_projection() {
    let source = r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public record Output {id:Text; values:list[Text]} public view V of Output {key(id) select {from S as s show id=s.id,values=["a","b"]}}}"#;
    verify(source, None);
    verify(
        &source.replace("\"b\"", "true"),
        Some("E_COLLECTION_PROJECTION_TYPE"),
    );
}

#[test]
fn identity_projection() {
    let source = "module M {public record R {id:Text; name:Text} public source S of R {key(id)} public resource Config of R {identity(id) supplied} public record Output {id:identity[Config]; descriptor:R} public view V of Output {key(id) select {from S as s join Config as c on s.id == c.id show id=c,descriptor=s}}}";
    verify(source, None);
    verify(
        &source.replace("s.id ==", "s.name =="),
        Some("E_COLLECTION_KEY_PRESERVATION"),
    );
    verify(
        &source.replace("descriptor=s", "descriptor=c"),
        Some("E_COLLECTION_PROJECTION_TYPE"),
    );
}

#[test]
fn field_rules_survive_collection_graph_transport() {
    use garns_resolver::resolved_graph::ResolvedGraph;
    let mut encoded = vec![];
    for condition in ["true", "false"] {
        let source = format!(
            "module M {{public record R {{id:Text; name:Text rule {{{condition}}}}} public source S of R {{key(id)}}}} world W {{create M as m query read() {{from m.S as s show id=s.id}}}} create W as app build mainBuild {{world app}}"
        );
        verify(&source, None);
        let parser = Parser::embedded().unwrap();
        let files = [("main.garns".to_owned(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let graph = docs
            .checked_graph("main.garns", 128)
            .unwrap()
            .to_json()
            .unwrap();
        let restored = ResolvedGraph::from_json(&graph).unwrap().to_json().unwrap();
        assert_eq!(restored, graph);
        let document: serde_json::Value = serde_json::from_str(&restored).unwrap();
        let nodes = &document["nodes"];
        let source = nodes
            .as_object()
            .unwrap()
            .values()
            .find(|n| n["path"] == serde_json::json!(["app", "m", "S"]))
            .unwrap();
        let row = &nodes[source["details"]["row_type"]["ref"].as_str().unwrap()];
        assert_eq!(row["path"], serde_json::json!(["app", "m", "R"]));
        let rules = &nodes[row["details"]["rules"]["ref"].as_str().unwrap()];
        let items = rules["representation"]["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        let rule = &nodes[items[0]["ref"].as_str().unwrap()];
        assert_eq!(rule["syntax_kind"], "rule_decl");
        let mut pending = vec![&rule["syntax"]];
        let mut booleans = Vec::new();
        while let Some(site) = pending.pop() {
            let syntax = &nodes[site["ref"].as_str().unwrap()];
            if let Some(text @ ("true" | "false")) = syntax["text"].as_str() {
                booleans.push(text);
            }
            if let Some(id) = syntax["children"]["ref"].as_str() {
                pending.extend(nodes[id]["representation"]["items"].as_array().unwrap());
            }
        }
        assert_eq!(booleans, [condition]);
        encoded.push(graph);
    }
    assert_ne!(encoded[0], encoded[1]);
}

#[test]
fn plain_resource_identity_wrapper_checks_its_target() {
    let parser = Parser::embedded().unwrap();
    let src = "module D {public intent Ref[target T:resource]:identity[T]
               public record Row {id:Text} public resource Rows of Row {identity(id) supplied}
               public record Key {id:Ref[Rows]} public source S of Key {key(id)}}";
    for (target, valid) in [("Rows", true), ("Row", false)] {
        let source = src.replace("Ref[Rows]", &format!("Ref[{target}]"));
        let docs = ApplicationDocuments::parse(&parser, &[("main.garns".into(), source)]).unwrap();
        let report = docs.check(true, 128).unwrap();
        assert_eq!(report["exit_code"] == 0, valid, "{report}");
    }
}

fn check_override(module: &str, expected: Option<&str>) {
    let source = format!(
        "{module} world W {{public create Child as c public query read() {{from c.S as s show id=s.id}}}} create W as app build mainBuild {{world app}}"
    );
    verify(&source, expected);
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".into(), source.clone())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let report = docs.analyze("main.garns", 128).unwrap();
    let diagnostics = report["diagnostics"].as_array().unwrap();
    if let Some(code) = expected {
        assert!(
            diagnostics.iter().any(|d| d["code"] == code),
            "{source} {diagnostics:?}"
        );
    } else {
        assert!(diagnostics.is_empty(), "{source} {diagnostics:?}");
    }
}

#[test]
fn selected_collection_overrides() {
    let base = "module Base {public record R {id:Text} public replaceable source S of R {key(id)}}";
    let child = "{public record X {id:Integer} public override source S of X {key(id)}}";
    for clause in ["Base as bb", "Base"] {
        let module = format!("{base} module Child inherits {clause} {child}");
        check_override(&module, Some("E_OVERRIDE_CONTRACT"));
        check_override(&module.replace("id:Integer", "id:Text"), None);
    }
    let second =
        "module B {public record RR {id:Integer} public replaceable source S of RR {key(id)}}";
    for bases in ["Base as x, B as y", "B as y, Base as x"] {
        let source = format!("{base} {second} module Child inherits {bases} {child}");
        check_override(&source, Some("E_AMBIGUOUS"));
        verify(
            &format!("{source} create Child as app"),
            Some("E_AMBIGUOUS"),
        );
    }
}

#[test]
fn override_diamonds() {
    for bases in ["L as left, R as right", "R as right, L as left"] {
        let source = format!(
            "module Base[type T] {{public record Data {{id:Text}} public replaceable source S of Data {{key(id)}}}} module L inherits Base[Text] as base {{}} module R inherits Base[Text] as base {{}} module Child inherits {bases} {{public record X {{id:Text}} public override source S of X {{key(id)}}}}"
        );
        check_override(&source, None);
        check_override(
            &source.replace(
                "module R inherits Base[Text]",
                "module R inherits Base[Integer]",
            ),
            Some("E_AMBIGUOUS"),
        );
    }
}

fn round_trip(source: &str) {
    use garns_resolver::resolved_graph::ResolvedGraph;
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".into(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let report = docs.analyze("main.garns", 128).unwrap();
    assert!(
        report["diagnostics"].as_array().unwrap().is_empty(),
        "{source} {}",
        report["diagnostics"]
    );
    let graph = docs
        .checked_graph("main.garns", 128)
        .unwrap()
        .to_json()
        .unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&graph).unwrap().to_json().unwrap(),
        graph
    );
}

#[test]
fn unused_overrides_do_not_enter_selected_checks() {
    for row in ["R", "X"] {
        let source = format!(
            "module Base {{public record R {{id:Text}} public replaceable source S of R {{key(id)}}}} module Child inherits Base as bb {{public record X {{id:Text}} public override source S of {row} {{key(id)}}}} world W {{}} create W as app build mainBuild {{world app}}"
        );
        verify(&source, None);
        round_trip(&source);
        let invalid = source.replace("id:Text} public override", "id:Integer} public override");
        if row == "X" {
            verify(&invalid, Some("E_OVERRIDE_CONTRACT"));
            round_trip(&invalid);
        }
    }
}

#[test]
fn named_provider_identity_keys() {
    let base = "module Base {public record R {id:Text} public resource Rows of R {identity(id) supplied} public record K {id:identity[Rows]} public replaceable source S of K {key(id)}}";
    let app = "world W {public create Child as c public query read() {from c.S as s show id=s.id}} create W as app build mainBuild {world app}";
    for route in [
        "module Child inherits Base as bb",
        "module Mid inherits Base as bb {} module Child inherits Mid as mid",
    ] {
        let module = format!("{base} {route} {{public override source S of K {{key(id)}}}}");
        check_override(&module, None);
        round_trip(&format!("{module} {app}"));
        let alias = if route.contains("Mid") {
            "mid.bb"
        } else {
            "bb"
        };
        let qualified = module.replace(
            "override source S of K",
            &format!("override source S of {alias}.K"),
        );
        check_override(&qualified, None);
        round_trip(&format!("{qualified} {app}"));
        let other = module.replace(
            "public override source S of K",
            "public create Base as fresh public override source S of fresh.K",
        );
        check_override(&other, Some("E_OVERRIDE_CONTRACT"));
        let own = module
            .replace("module Child", "create Base as second module Child")
            .replace(
                "public override source S of K",
                "public record Own {id:identity[Rows]} public override source S of Own",
            );
        let qualified = own.replace(
            "record Own {id:identity[Rows]",
            &format!("record Own {{id:identity[{alias}.Rows]"),
        );
        check_override(&qualified, None);
        round_trip(&format!("{qualified} {app}"));
        check_override(&own, None);
        round_trip(&format!("{own} {app}"));
        check_override(
            &own.replace(
                "record Own {id:identity[Rows]",
                "record Own {id:identity[second.Rows]",
            ),
            Some("E_OVERRIDE_CONTRACT"),
        );
    }
}

#[test]
fn partially_qualified_identity_keys() {
    let declarations = "module Base {public record R {id:Text} public resource Rows of R {identity(id) supplied} public record K {id:identity[Rows]} public replaceable source S of K {key(id)}}
        module Mid inherits Base as bb {}
        module Higher inherits Mid as mid {}
        module Top inherits Higher as higher {}
        create Base as second ";
    let app = "world W {public create Child as c public query read() {from c.S as s show id=s.id} public query rd() {select {c.Rows}}} create W as app build mainBuild {world app}";
    for (base, alias) in [
        ("Mid as mid", "bb"),
        ("Top as top", "higher.bb"),
        ("Top as top", "mid"),
        ("Top as top", "top.mid.bb"),
        ("Top as top", "second"),
    ] {
        for row in [format!("{alias}.K"), "Own".to_string()] {
            let module = format!(
                "{declarations} module Child inherits {base} {{public record Own {{id:identity[{alias}.Rows]}} public override source S of {row} {{key(id)}}}}"
            );
            if alias == "second" {
                check_override(&module, Some("E_OVERRIDE_CONTRACT"));
            } else {
                verify(&module, None);
                check_override(&module, None);
                round_trip(&format!("{module} {app}"));
            }
        }
    }
}
