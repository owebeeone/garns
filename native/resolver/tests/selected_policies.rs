//! Policy and host evidence must survive selecting and re-importing a world.
use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;

fn graph(source: &str) -> String {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(true, 128).unwrap(),
        docs.analyze("main.garns", 128).unwrap(),
    ] {
        assert_eq!(
            report["exit_code"], 0,
            "{} {}",
            report["diagnostics"], report["reference_groups"]
        );
    }
    let json = docs
        .checked_graph("main.garns", 128)
        .unwrap()
        .to_json()
        .unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&json).unwrap().to_json().unwrap(),
        json
    );
    json
}

const POLICY_VIEW: &str = r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public extern context Caller {allowed:Boolean} public policy Allowed:Caller.allowed public contextual view V of R {key(id) depends {S;Caller} authority {Allowed} select {from S as s show id=s.id,name=s.name}}} world W {public create M as app public query accessRows() {select {app.V}}} create W as w build mainBuild {world w}"#;
#[test]
fn policy_view() {
    graph(POLICY_VIEW);
}

const REQUIRED_VIEW: &str = r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public extern context Evidence {allowed:Boolean} requires context Caller:Evidence public contextual view V of R {key(id) depends {S;Caller} authority {Caller.allowed} select {from S as s show id=s.id,name=s.name}}} world W {public create M as app public query accessRows() {select {app.V}}} create W as w build mainBuild {world w}"#;
#[test]
fn required_view() {
    graph(REQUIRED_VIEW);
}

const OVERRIDE_POLICY: &str = r#"module Base {public replaceable policy Allow(x:Text):true} module Child inherits Base {public override policy Allow(x:Text):false} world W {public create Child as app} create W as w build mainBuild {world w}"#;
#[test]
fn override_policy() {
    graph(OVERRIDE_POLICY);
}

const MEMBER_PREDICATE: &str = r#"module A {public enum Action {go,stop} public signature Host {function permits(action:Action) : Boolean} public member host:Host public predicate P()=host.permits(go) protected contextual key(input:{name:Text})=input.name} world W {public create A as app} create W as w build mainBuild {world w}"#;
#[test]
fn member_predicate() {
    graph(MEMBER_PREDICATE);
}

const PROOF_PREDICATE: &str = r#"module A {public extern signature Evidence {function valid() : Boolean} public extern context Caller {proof:Evidence} requires context trusted:Caller public predicate P()=trusted.proof.valid() public operation run() {authority {P()}}} world W {public create A as app} create W as w build mainBuild {world w}"#;
#[test]
fn proof_predicate() {
    graph(PROOF_PREDICATE);
}

const CODEC_MEMBER: &str = r#"module A {public primitive Id {base Integer} public signature Codec {function encode(value:Text) : Bytes} public member codec:Codec public format Doc:Text {canonical codec}} world W {public create A as app} create W as w build mainBuild {world w}"#;
#[test]
fn codec_member() {
    graph(CODEC_MEMBER);
}

fn redirect(source: &str, from: &str, to: &str, edge: &str) {
    let mut doc: serde_json::Value = serde_json::from_str(&graph(source)).unwrap();
    let nodes = doc["nodes"].as_object_mut().unwrap();
    let lookup = |path: &str| {
        nodes
            .iter()
            .find(|(_, v)| v["path"] == serde_json::json!(path.split('.').collect::<Vec<_>>()))
            .unwrap()
            .0
            .clone()
    };
    let (old, new) = (lookup(from), lookup(to));
    let link = nodes
        .values_mut()
        .find_map(|v| v.pointer_mut(edge).filter(|s| **s == old))
        .unwrap();
    *link = new.into();
    assert!(
        ResolvedGraph::from_json(&doc.to_string()).is_err(),
        "{from} => {to}"
    );
}

#[test]
fn selected_provider_edges_are_not_interchangeable() {
    let source = MEMBER_PREDICATE.replace("as app}", "as app public create A as other}");
    let name = "/name_details/referenced_declaration/ref";
    redirect(&source, "w.app.host", "w.other.host", name);
    redirect(&source, "w.app.Action.go", "w.app.Action.stop", name);
    redirect(
        &source,
        "w.app.Host.permits",
        "w.other.Host.permits",
        "/call/callee/ref",
    );
    let source = PROOF_PREDICATE.replace("as app}", "as app public create A as other}");
    redirect(&source, "w.app.trusted", "w.other.trusted", name);
    redirect(&source, "w.app.Caller.proof", "w.other.Caller.proof", name);
    redirect(&source, "w.app.P", "w.other.P", "/call/callee/ref");
    let source = CODEC_MEMBER.replace("as app}", "as app public create A as other}");
    redirect(&source, "w.app.codec", "w.other.codec", name);
}

#[test]
fn contextual_view_reads_its_own_policy_and_field() {
    let source = POLICY_VIEW.replace(
        "as app public query",
        "as app public create M as other public query readOther() {select {other.V}} public query",
    );
    let name = "/name_details/referenced_declaration/ref";
    redirect(&source, "w.app.Allowed", "w.other.Allowed", name);
    redirect(
        &source,
        "w.app.Caller.allowed",
        "w.other.Caller.allowed",
        name,
    );
}

#[test]
fn view_alias_and_dependency_only_syntax() {
    graph(&POLICY_VIEW.replace(
        "as s show id=s.id,name=s.name",
        "as Allowed show id=Allowed.id,name=Allowed.name",
    ));
    let json = graph(&POLICY_VIEW.replace("authority {Allowed}", ""));
    assert!(json.contains("KW_DEPENDS"));
    let doc: serde_json::Value = serde_json::from_str(&json).unwrap();
    let nodes = doc["nodes"].as_object().unwrap();
    for (name, count) in [("S", 2), ("Caller", 2)] {
        let key = nodes
            .iter()
            .find(|(_, v)| v["path"] == serde_json::json!(["w", "app", name]))
            .unwrap()
            .0;
        assert_eq!(
            nodes
                .values()
                .filter(|v| v["name_details"]["referenced_declaration"]["ref"] == *key)
                .count(),
            count,
            "{name}"
        );
    }
}

#[test]
fn sibling_instances_cannot_replace_local_types_or_sources() {
    for (source, links) in [
        (
            PROOF_PREDICATE,
            vec![
                ("Evidence", "/details/declared_type/ref"),
                ("Evidence.valid", "/call/callee/ref"),
            ],
        ),
        (
            MEMBER_PREDICATE,
            vec![
                ("Action", "/details/base_type/ref"),
                ("Action", "/result_type/ref"),
                ("Action.go", "/name_details/referenced_declaration/ref"),
            ],
        ),
        (
            POLICY_VIEW,
            vec![("S", "/name_details/referenced_declaration/ref")],
        ),
    ] {
        let source=source.replace("as app}", "as app public create A as other}").replace("as app public query","as app public create M as other public query readOther() {select {other.V}} public query");
        let original: serde_json::Value = serde_json::from_str(&graph(&source)).unwrap();
        let lookup = |owner: &str, tail: &str| {
            original["nodes"]
                .as_object()
                .unwrap()
                .iter()
                .find(|(_, v)| {
                    v["path"]
                        == serde_json::json!(
                            format!("w.{owner}.{tail}").split('.').collect::<Vec<_>>()
                        )
                })
                .unwrap()
                .0
                .clone()
        };
        for occurrence in 0..if links.len() == 1 { 2 } else { 1 } {
            let mut doc = original.clone();
            for &(name, path) in &links {
                let key = lookup("app", name);
                let edge = doc["nodes"]
                    .as_object_mut()
                    .unwrap()
                    .values_mut()
                    .filter_map(|v| v.pointer_mut(path))
                    .filter(|v| **v == key)
                    .nth(occurrence)
                    .unwrap();
                *edge = lookup("other", name).into();
            }
            assert!(
                ResolvedGraph::from_json(&doc.to_string()).is_err(),
                "{links:?} {occurrence}"
            );
        }
    }
}
