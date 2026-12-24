use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;

#[test]
fn qualified_selection_checks_both_ends_of_the_receiver_edge() {
    let parser = Parser::embedded().unwrap();
    let body = "{public record R {id:Text} public source S of R {key(id)}}";
    let m = format!("module M {body} export create M as d");
    let import = r#"import "base.garns" as B export create B.M as d"#;
    for (base, f, g) in [
        (None, m.clone(), m.replace(" M", " N")),
        (None, m.clone(), m.clone()),
        (
            Some(format!("export module M {body} export module N {body}")),
            import.into(),
            import.replace("B.M", "B.N"),
        ),
        (
            Some(format!("export module M {body}")),
            import.into(),
            import.into(),
        ),
        (
            Some(format!(
                "export module M[type U] {}",
                body.replace("id:Text", "id:Text value:U")
            )),
            import.replace("B.M", "B.M[Text]"),
            import.replace("B.M", "B.M[Integer]"),
        ),
        (
            None,
            format!("module Base {body} module M inherits Base as b {{}} export create M as d"),
            m.clone(),
        ),
    ] {
        let mut files=vec![("a".into(),r#"import "f.garns" as F import "g.garns" as G world W {query q(){select {F.d.S}} query r(){select {G.d.S}}} create W as w build mainBuild {world w}"#.into()),("f.garns".into(),f),("g.garns".into(),g)];
        if let Some(source) = base {
            files.push(("base.garns".into(), source));
        }
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let report = docs.check(true, 128).unwrap();
        assert_eq!(report["exit_code"], 0, "{files:?} {report}");
        let report = docs.analyze("a", 128).unwrap();
        assert_eq!(report["exit_code"], 0, "{files:?} {report}");
        let j = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
        assert_eq!(ResolvedGraph::from_json(&j).unwrap().to_json().unwrap(), j);
        let doc: serde_json::Value = serde_json::from_str(&j).unwrap();
        let nodes = doc["nodes"].as_object().unwrap();
        let child = |p: &str, i: usize| {
            nodes[nodes[p]["children"]["ref"].as_str().unwrap()]["representation"]["items"][i]["ref"].as_str().unwrap().to_owned()
        };
        let paths: Vec<_> = nodes
            .iter()
            .filter(|(_, v)| v["view"] == "name" && v["syntax_kind"] == "path")
            .map(|(id, _)| {
                let end = child(id, 2);
                [child(id, 0), child(&end, 0), end, id.clone()]
            })
            .collect();
        assert_eq!(paths.len(), 2);
        let reference =
            |id: &str| nodes[id]["name_details"]["referenced_declaration"]["ref"].clone();
        for i in 0..2 {
            let path = &paths[i];
            assert_eq!(reference(&path[0]), reference(&path[1]));
            assert_eq!(reference(&path[2]), reference(&path[3]));
            // Even matching receiver references cannot authorize a different
            // declaration span or a different generic environment.
            let owner = |index: usize| &nodes[reference(&paths[index][0]).as_str().unwrap()];
            if owner(i)["origin"] != owner(1 - i)["origin"]
                || owner(i)["bindings"] != owner(1 - i)["bindings"]
            {
                let mut changed = doc.clone();
                for edge in 0..2 {
                    changed["nodes"][&path[edge]]["name_details"]["referenced_declaration"]["ref"] =
                        reference(&paths[1 - i][edge]);
                }
                assert!(
                    ResolvedGraph::from_json(&changed.to_string()).is_err(),
                    "{files:?}"
                );
            }
            for edge in 0..4 {
                let replacement = reference(&paths[1 - i][edge]);
                assert_ne!(replacement, reference(&path[edge]));
                let mut changed = doc.clone();
                changed["nodes"][&path[edge]]["name_details"]["referenced_declaration"]["ref"] =
                    replacement;
                assert!(
                    ResolvedGraph::from_json(&changed.to_string()).is_err(),
                    "{files:?} {i} {edge}"
                );
            }
        }
    }
}
