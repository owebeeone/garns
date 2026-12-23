//! An existential predicate must retain its selected source and scoped reads.
use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;
use serde_json::Value;

fn graph(body: &str) -> Value {
    let source = format!("module M {{public record R {{id:Text}} public resource Rows of R {{identity(id) supplied}}}}
        world Demo {{
            create M as a create M as b
            record Item {{id:Integer}}
            resource Items of Item {{identity(id) supplied}}
            record Link {{id:Integer identity owner:optional identity[Items]}}
            resource Links of Link {{identity(id) supplied}}
            keyless resource Pairs of Link {{}}
            predicate Has(item:identity[Items])={body}
        }} create Demo as demo build mainBuild {{world demo}}");
    let files = [("main.garns".to_owned(), source)];
    let parser = Parser::embedded().unwrap();
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(false, 128).unwrap(),
        docs.analyze("main.garns", 128).unwrap(),
    ] {
        assert_eq!(report["passed"], true, "{body}: {}", report["diagnostics"]);
    }
    let live = docs.checked_graph("main.garns", 128).unwrap();
    let raw = live.to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&raw).unwrap().to_json().unwrap(),
        raw
    );
    serde_json::from_str(&raw).unwrap()
}

#[test]
fn correlated_rows_round_trip() {
    for body in [
        "exists Links r where r.owner==item",
        "not exists Pairs r where r.owner==item",
        "exists Items i where i==item",
        "exists a.Rows x where exists b.Rows y where x.id==y.id",
        "exists Items i where exists Links l where l.owner==i",
        "exists a.Rows x where true",
        "exists Items value where value==item",
        "exists Links r where r.owner==item and exists Items i where i==item",
    ] {
        graph(body);
    }
}

fn reject(graph: &Value, change: impl FnOnce(&mut Value)) {
    let mut copy = graph.clone();
    change(&mut copy["nodes"]);
    assert_ne!(*graph, copy);
    assert!(ResolvedGraph::from_json(&copy.to_string()).is_err());
}

fn token(nodes: &Value, text: &str, last: bool) -> String {
    let mut tokens = nodes
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, n)| n["text"] == text)
        .map(|(id, n)| (n["origin"]["start"].as_u64().unwrap(), id))
        .collect::<Vec<_>>();
    tokens.sort();
    if last {
        tokens.last().unwrap().1.clone()
    } else {
        tokens.first().unwrap().1.clone()
    }
}

#[test]
fn alias_scope_cannot_be_redirected_or_shadowed() {
    let g = graph("exists a.Rows x where exists b.Rows y where x.id==y.id");
    for (from, to, last) in [
        ("x", "item", false),
        ("x", "row", false),
        ("x", "b", false),
        ("y", "x", false),
        ("x", "y", true),
        ("y", "z", true),
        (".", "!", true),
    ] {
        reject(&g, |nodes| {
            let site = token(nodes, from, last);
            nodes[&site]["text"] = to.into();
        });
    }
    let g = graph("exists Items i where exists Links l where l.owner==i");
    reject(&g, |nodes| {
        let site = token(nodes, "i", true);
        nodes[&site]["text"] = "l".into();
    });
}

fn declaration(nodes: &Value, path: &str) -> String {
    let target = serde_json::json!(path.split('.').collect::<Vec<_>>());
    nodes
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, n)| n["path"] == target)
        .unwrap()
        .0
        .clone()
}

fn redirect(graph: &Value, from: &str, to: &str) {
    reject(graph, |nodes| {
        let source = declaration(nodes, from);
        let other = declaration(nodes, to);
        let edge = nodes
            .as_object_mut()
            .unwrap()
            .values_mut()
            .find(|n| n["name_details"]["referenced_declaration"]["ref"] == source)
            .unwrap();
        edge["name_details"]["referenced_declaration"]["ref"] = other.into();
    });
}

#[test]
fn unused_sources_and_field_owners_keep_their_selected_instances() {
    let g = graph("exists a.Rows x where true");
    redirect(&g, "demo.a.Rows", "demo.b.Rows");
    redirect(&g, "demo.a.M", "demo.b.M");
    let g = graph("exists a.Rows x where exists b.Rows y where x.id==y.id");
    redirect(&g, "demo.a.R.id", "demo.b.R.id");
    redirect(&g, "demo.b.R.id", "demo.a.R.id");
}

#[test]
fn every_use_must_be_in_scope() {
    let parser = Parser::embedded().unwrap();
    let source = "world W {predicate P(xs:list[Text])=every x in xs {x==\"ok\"}} create W as w build mainBuild {world w}";
    let files = [("a".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let text = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
        text
    );
    let doc: Value = serde_json::from_str(&text).unwrap();
    let mut tested = 0;
    for (id, node) in doc["nodes"].as_object().unwrap() {
        if node["text"] == "x" {
            let mut changed = doc.clone();
            changed["nodes"][id]["text"] = "gone".into();
            assert!(ResolvedGraph::from_json(&changed.to_string()).is_err());
            tested += 1;
        }
    }
    assert_eq!(tested, 2);
}

#[test]
fn existential_bindings_respect_enclosing_every_locals() {
    let parser = Parser::embedded().unwrap();
    let source = "world W {
        record R {id:Text} resource Rows of R {identity(id) supplied}
        predicate P(xs:list[Text])=every x in xs {exists Rows y where true}
    } create W as w build mainBuild {world w}";
    let files = [("a".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let text = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
        text
    );
    let graph: Value = serde_json::from_str(&text).unwrap();
    for (from, to, diagnostic) in [("y", "x", "E_DUPLICATE"), ("x", "Rows", "E_MEMBER")] {
        reject(&graph, |nodes| {
            let site = token(nodes, from, false);
            nodes[&site]["text"] = to.into();
        });
        let changed = if from == "y" {
            source.replace("Rows y", "Rows x")
        } else {
            source.replace("every x", "every Rows")
        };
        let files = [("a".to_owned(), changed)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for report in [
            docs.check(false, 128).unwrap(),
            docs.analyze("a", 128).unwrap(),
        ] {
            assert!(
                report["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == diagnostic),
                "{}",
                report["diagnostics"]
            );
        }
    }
}
