use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;
fn graph(source: &str) -> String {
    let parser = Parser::embedded().unwrap();
    let files = [("a".into(), source.into())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    assert_eq!(docs.check(true, 128).unwrap()["exit_code"], 0);
    let r = docs.analyze("a", 128).unwrap();
    assert_eq!(r["exit_code"], 0, "{}", r["reference_groups"]);
    let j = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
    assert_eq!(ResolvedGraph::from_json(&j).unwrap().to_json().unwrap(), j);
    j
}
#[test]
fn selected_intent() {
    let source = "module Team {public intent Ref[target T:resource]:identity[T] public record Entity {id:Text} public resource Items of Entity {identity(id) supplied} public record R {id:Ref[Items]} public source S of R {key(id)} public record Other {id:identity[Items]} public source T of Other {key(id)} public view V of R {key(id) select {from S as s join T as t on s.id == t.id show id=s.id}}} create Team as a create Team as b";

    let j = graph(&format!(
        "{source} world W {{public create Team as m public query items() {{select {{m.Items}}}} public query read() {{select {{m.V}}}}}} create W as w build mainBuild {{world w}}"
    ));
    let doc: serde_json::Value = serde_json::from_str(&j).unwrap();
    let nodes = doc["nodes"].as_object().unwrap();
    let wrapper = &nodes[nodes[&lookup(nodes, "w.m.R.id")]["details"]["declared_type"]["ref"]
        .as_str()
        .unwrap()];
    assert_eq!(wrapper["kind"], "intent");
    let identity = lookup(nodes, "w.m.Other.id");
    assert_eq!(
        wrapper["details"]["base_type"],
        nodes[&identity]["details"]["declared_type"]
    );
    let args = &nodes[wrapper["arguments"]["ref"].as_str().unwrap()];
    assert_eq!(
        args["representation"]["items"][0]["ref"],
        lookup(nodes, "w.m.Items")
    );
}

fn lookup(nodes: &serde_json::Map<String, serde_json::Value>, path: &str) -> String {
    nodes
        .iter()
        .find(|(_, x)| x["path"] == serde_json::json!(path.split('.').collect::<Vec<_>>()))
        .unwrap()
        .0
        .clone()
}
#[test]
fn retained_view_and_qualified_query_use_the_selected_instance() {
    let source = "module M {public record R {id:Text} public source S of R {key(id)} public extern context Caller {allowed:Boolean} public contextual view V of R {key(id) depends {S;Caller} authority {Caller.allowed} select {from S as s show id=s.id}}} world W {public create M as app public create M as other public query first() {select {app.V}} public query second() {select {other.V}}} create W as w build mainBuild {world w}";
    let j = graph(source);
    for tail in ["V", "R"] {
        let mut doc: serde_json::Value = serde_json::from_str(&j).unwrap();
        let nodes = doc["nodes"].as_object_mut().unwrap();
        let a = lookup(nodes, &format!("w.app.{tail}"));
        let b = lookup(nodes, &format!("w.other.{tail}"));
        let edge = nodes
            .values_mut()
            .find_map(|n| {
                n.pointer_mut("/name_details/referenced_declaration/ref")
                    .filter(|v| **v == a)
            })
            .unwrap();
        *edge = b.into();
        assert!(
            ResolvedGraph::from_json(&doc.to_string()).is_err(),
            "{tail}"
        );
    }
}

#[test]
fn concrete_wrapper_uses_the_selected_resource() {
    let source = "module D {public intent Ref[target T:resource]:identity[T] public record Row {id:Text} public resource Items of Row {identity(id) supplied} public record R {id:Ref[Items]} public source S of R {key(id)}} world W {public create D as a public create D as b public query l() {select {a.Items}} public query r() {select {b.Items}} public query x() {select {a.S}} public query y() {select {b.S}}} create W as w build mainBuild {world w}";
    let j = graph(source);
    let mut d: serde_json::Value = serde_json::from_str(&j).unwrap();
    let nodes = d["nodes"].as_object_mut().unwrap();
    let applied = |path: &str| {
        nodes[&lookup(nodes, path)]["details"]["declared_type"]["ref"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let (a, b) = (applied("w.a.R.id"), applied("w.b.R.id"));
    assert_ne!(a, b);
    let mut fixed = source
        .replace("identity[T]", "identity[Items]")
        .replace(
            "public record R {",
            "public resource Other of Row {identity(id) supplied} public record R {",
        )
        .replace("Ref[Items]", "Ref[Other]");
    fixed = fixed.replace("public query l()", "public query oa() {select {a.Other}} public query ob() {select {b.Other}} public query l()");
    graph(&fixed);
    let mut erased = serde_json::from_str::<serde_json::Value>(&j).unwrap();
    erased["nodes"][&a]["arguments"] = nodes[&lookup(nodes, "w.a.Items")]["arguments"].clone();
    assert!(ResolvedGraph::from_json(&erased.to_string()).is_err());
    let text = nodes[&lookup(nodes, "w.a.Row.id")]["details"]["declared_type"].clone();
    for bad in [serde_json::Value::Null, text] {
        let mut altered: serde_json::Value = serde_json::from_str(&j).unwrap();
        altered["nodes"][&a]["details"]["base_type"] = bad;
        assert!(ResolvedGraph::from_json(&altered.to_string()).is_err());
    }
    nodes[&a]["details"]["base_type"] = nodes[&b]["details"]["base_type"].clone();
    assert!(ResolvedGraph::from_json(&d.to_string()).is_err());
}

#[test]
fn inverse_projections_and_external_views_retain_scope() {
    let parser = Parser::embedded().unwrap();
    for source in [
        "world W {public record R {id:Text} public resource Rows of R {identity(id) supplied} public record C {id:Text parent:identity[Rows] inverse kids} public resource Children of C {identity(id) supplied} query q(){select {Rows.kids}}} create W as w build mainBuild {world w}",
        "module A {public record R {id:Text} public resource Rows of R {identity(id) supplied} public view V of R {key(id) select {from Rows show id=row.id}}} create A as ext world W {query q() {select {ext.V}} query rows() {select {ext.Rows}}} create W as w build mainBuild {world w}",
    ] {
        let files = [("a".into(), source.into())];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let j = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
        assert_eq!(ResolvedGraph::from_json(&j).unwrap().to_json().unwrap(), j);
    }
}

#[test]
fn qualified_reads_preserve_imports_and_shared_providers() {
    let parser = Parser::embedded().unwrap();
    for files in [
 vec![("a".to_string(), "import \"f.garns\" as F world W {query q(){select {F.d.S}} query r(){select {F.e.S}}} create W as w build mainBuild {world w}".into()), ("f.garns".into(),"module M {public record R {id:Text} public source S of R {key(id)}} export create M as d export create M as e".into())],
 vec![("a".into(),"module M {public record Link {id:Text} public resource Links of Link {identity(id) supplied}} create M as m create M as other world W {module A {public shared inherit m shared inherit other} create A as a query q() {select {a.Links}} query l() {select {m.Links}} query r() {select {other.Links}}} create W as w build mainBuild {world w}".into())]
 ] {
 let docs=ApplicationDocuments::parse(&parser,&files).unwrap();
 let j=docs.checked_graph("a",128).unwrap().to_json().unwrap();
 assert_eq!(ResolvedGraph::from_json(&j).unwrap().to_json().unwrap(),j);
 if files.len()==2 {
 let mut d:serde_json::Value=serde_json::from_str(&j).unwrap();
 let n=d["nodes"].as_object_mut().unwrap();
 let (a,b)=(lookup(n,"d.S"),lookup(n,"e.S"));
 let edge=n.values_mut().find_map(|n|n.pointer_mut("/name_details/referenced_declaration/ref").filter(|v|**v==a)).unwrap();
 *edge=b.into();
 assert!(ResolvedGraph::from_json(&d.to_string()).is_err());
 }
 }
}

#[test]
fn captured_base_does_not_add_an_extra_query_target() {
    let s = "module Data[type T] {public record Row {id:T} public resource Rows of Row {identity(id) supplied}} module Sub inherits Data[Text] as stored {} world App {create Sub as one create Sub as two query q() {select {one.Rows}}} create App as app build mainBuild {world app}";
    let parser = Parser::embedded().unwrap();
    let docs = ApplicationDocuments::parse(&parser, &[("a".into(), s.into())]).unwrap();
    let j = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
    assert_eq!(ResolvedGraph::from_json(&j).unwrap().to_json().unwrap(), j);
    let d: serde_json::Value = serde_json::from_str(&j).unwrap();
    assert_eq!(
        d["nodes"]
            .as_object()
            .unwrap()
            .values()
            .filter(|n| n["view"] == "name")
            .count(),
        1
    );
}
