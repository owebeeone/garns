use garns_resolver::resolved_graph::{ResolvedGraph, resolve_application_program};
use garns_syntax::Parser;

#[test]
fn rule_fields_are_local_and_ordered() {
    let parser = Parser::embedded().unwrap();
    let source =
        "world W {record R {x:Integer label:Text rule:x>=0 rule {length(label)<=20; x<=30}}}
        create W as w build mainBuild {world w}";
    let graph =
        resolve_application_program(&parser, &[("a".into(), source.into())], "a", 128).unwrap();
    let text = graph.to_json().unwrap();
    for g in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let record = g.worlds().next().unwrap().find(&["R".into()]).unwrap();
        assert_eq!(record.rules().len(), 2);
        assert!(record.requires().is_empty());
        assert_eq!(g.to_json().unwrap(), text);
    }
}

#[test]
fn scopes_and_field_edges_survive_reimport() {
    let parser = Parser::embedded().unwrap();
    let source = "world W {record R {n:Integer m:Integer xs:list[Integer] rule:n>=0 rule {every count in xs {count>=0;count<=9}}}}
        create W as w build mainBuild {world w}";
    let graph =
        resolve_application_program(&parser, &[("a".into(), source.into())], "a", 128).unwrap();
    let text = graph.to_json().unwrap();
    let _: ResolvedGraph = ResolvedGraph::from_json(&text).unwrap();
    let doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    let nodes = doc["nodes"].as_object().unwrap();
    let id = |name| nodes.iter().find(|(_, n)| n["name"] == name).unwrap().0;
    let mut mutations = 0;
    for (key, n) in nodes {
        let mut altered = doc.clone();
        if n["text"] == "count" {
            altered["nodes"][key]["text"] = "missing".into();
        } else if n["name_details"]["referenced_declaration"]["ref"] == *id("n") {
            altered["nodes"][key]["name_details"]["referenced_declaration"]["ref"] =
                id("m").clone().into();
        } else {
            continue;
        }
        assert!(ResolvedGraph::from_json(&altered.to_string()).is_err());
        mutations += 1;
    }
    assert_eq!(mutations, 4);
}
