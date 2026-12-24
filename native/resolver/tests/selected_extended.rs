use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;
const CASES: &[(&str, &str)] = &[
    (
        "50.1",
        r#"module A {public intent B:Integer requires every x in [1] {$ > x}}"#,
    ),
    (
        "68.1",
        r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied catalogue by_id {domain(id); value row; membership all; cardinality partial_function}} public predicate P()=R.by_id["x"].id == "x"}"#,
    ),
    (
        "74.1",
        r#"module A {public extern resource Object {identity Text} public record S {id:Text identity original:identity[Object] {} identity rendered:identity[Object] {optional}} public resource R of S {identity(id) supplied} public operation clear(row:identity[R]) {effects {release_objects {row=input.row,roles={original,rendered}}}}}"#,
    ),
    (
        "75.1",
        r#"module A {public record S {id:Text name:Text} public resource User of S {identity(id) supplied} public extern context Caller {identity user:identity[User] {optional}} public query me() {select {Caller.user with name}}}"#,
    ),
    (
        "79.1",
        r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public query q() {select {union {R show row,kind="one"; R show row,kind="two"} order kind,identity}}}"#,
    ),
    (
        "80.1",
        r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public query q() {final filter {row.id == "x"} select {R as row show row}}}"#,
    ),
    (
        "81.1",
        r#"module A {public enum States {queued,running,failed} public record S {id:Text status:States error:Text ended_at:Integer} public resource R of S {identity(id) supplied} public coordination Q for R {request_identity(id) active_unique(id) when present(id) reclaim {if attempts_remaining {set queued} else {set failed,error=attempts_exhausted,ended_at=transaction_time()}}}}"#,
    ),
    (
        "83.1",
        r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public operation replace_all(values:set[Text]) {effects {replace R where row.id == "x" with input.values mapped {id=item}}}}"#,
    ),
    (
        "83.2",
        r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public operation remove_all() {effects {let saved=R where row.id == "x"; for each item in saved {remove item}}}}"#,
    ),
    (
        "85.2",
        r#"module A {requires task Work(value:Text) unique_active(value) public operation run(value:Text) {effects {let receipt=enqueue Work {value=input.value}} returns {receipt}}}"#,
    ),
    (
        "87.1",
        r#"module A {requires pure function make(value:Text) : Text public record S {id:Text} public resource R of S {identity(id) supplied} public workflow W(value:Text) {unique_active(value) request_digest exact(value) step work:Text=make(input.value) complete {let row=new R {id=work.result}; publish row and workflow_receipt atomically; release active key}} public operation run(value:Text) {effects {let pending=enqueue W {value=input.value}} returns {pending}}}"#,
    ),
];

fn application(source: &str, extra: &str) -> [(String, String); 1] {
    [(
        "a".into(),
        format!(
            "{source} world HostWorld {{public create A as app {extra}}} create HostWorld as hostWorld build mainBuild {{world hostWorld}}"
        ),
    )]
}

#[test]
fn selected_bodies() {
    let parser = Parser::embedded().unwrap();
    for &(k, s) in CASES {
        let files = application(s, "");
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        assert_eq!(docs.check(true, 128).unwrap()["exit_code"], 0, "{k}");
        let report = docs.analyze("a", 128).unwrap();
        assert_eq!(report["diagnostics"], serde_json::json!([]), "{k}");
        let resource = match k {
            "68.1" | "81.1" => "R",
            "74.1" => "Object",
            _ => "",
        };
        assert_eq!(report["exit_code"], i32::from(!resource.is_empty()), "{k}");
        if !resource.is_empty() {
            let exercised = application(
                s,
                &format!("public query read() {{select {{app.{resource}}}}}"),
            );
            let report = ApplicationDocuments::parse(&parser, &exercised)
                .unwrap()
                .analyze("a", 128)
                .unwrap();
            assert_eq!(report["exit_code"], 0, "{k} {}", report["reference_groups"]);
        }
        let j = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
        assert_eq!(ResolvedGraph::from_json(&j).unwrap().to_json().unwrap(), j);
    }
}

#[test]
fn invalid_selected_bodies() {
    let parser = Parser::embedded().unwrap();
    let mut failed = vec![];
    for (&(k, s), (from, to)) in CASES.iter().zip([
        ("$ > x", "$ > missing"),
        ("by_id[\"x\"]", "by_id[1]"),
        ("original,rendered", "original,id"),
        ("with name", "with missing"),
        ("order kind", "order unknown"),
        ("row.id", "row.missing"),
        ("request_identity(id)", "request_identity(missing)"),
        ("id=item", "id=bad"),
        ("remove item", "remove bad"),
        ("returns {receipt}", "returns {bad}"),
        ("id=work.result", "id=unknown.result"),
    ]) {
        assert!(s.contains(from));
        let files = application(&s.replace(from, to), "");
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let report = docs.analyze("a", 128).unwrap();
        if docs.check(true, 128).unwrap()["exit_code"] == 0
            || report["diagnostics"] == serde_json::json!([])
            || docs.checked_graph("a", 128).is_ok()
        {
            failed.push(k);
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn selected_edges_cannot_cross_instances() {
    let parser = Parser::embedded().unwrap();
    let mut failed = vec![];
    for &(k, s) in CASES {
        let files = application(s, "public create A as other");
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let j = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
        assert_eq!(ResolvedGraph::from_json(&j).unwrap().to_json().unwrap(), j);
        let doc: serde_json::Value = serde_json::from_str(&j).unwrap();
        let nodes = doc["nodes"].as_object().unwrap();
        let mut checked = 0;
        for (edge, n) in nodes {
            if n["view"] != "name" {
                continue;
            }
            let Some(t) = n["name_details"]["referenced_declaration"]["ref"].as_str() else {
                continue;
            };
            let path = &nodes[t]["path"];
            if path[1] != "app" {
                continue;
            }
            let mut opposite = path.clone();
            opposite[1] = "other".into();
            let Some((replacement, _)) = nodes
                .iter()
                .find(|(_, v)| v["path"] == opposite && v["kind"] == nodes[t]["kind"])
            else {
                continue;
            };
            checked += 1;
            let mut changed = doc.clone();
            changed["nodes"][edge]["name_details"]["referenced_declaration"]["ref"] =
                replacement.clone().into();
            if ResolvedGraph::from_json(&changed.to_string()).is_ok() {
                failed.push((k, path.clone()));
            }
        }
        if k != "50.1" {
            assert!(checked > 0, "{k}");
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn local_names_shadow_outer_declarations() {
    let parser = Parser::embedded().unwrap();
    for &(k, s) in CASES {
        let names = match k {
            "50.1" => &["x"][..],
            "74.1" => &["original", "rendered", "roles"],
            "75.1" => &["name", "user"],
            "79.1" => &["kind"],
            "81.1" => &["id", "attempts_remaining", "attempts_exhausted"],
            "83.1" | "83.2" => &["item", "saved"],
            "85.2" => &["receipt"],
            "87.1" => &["pending", "work", "workflow_receipt"],
            _ => continue,
        };
        let added = names
            .iter()
            .map(|name| format!("public record {name} {{n:Text}} "))
            .collect::<String>();
        let files = application(
            &s.replacen("module A {", &format!("module A {{{added}"), 1),
            "",
        );
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        assert_eq!(docs.check(true, 128).unwrap()["exit_code"], 0, "{k}");
        let j = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
        assert_eq!(ResolvedGraph::from_json(&j).unwrap().to_json().unwrap(), j);
    }
}

#[test]
fn lexical_paths_cannot_acquire_declaration_edges() {
    let parser = Parser::embedded().unwrap();
    for &(k, s) in CASES {
        let files = application(s, "public create A as other");
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let j = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
        let doc: serde_json::Value = serde_json::from_str(&j).unwrap();
        let nodes = doc["nodes"].as_object().unwrap();
        let mut checked = 0;
        for (id, v) in nodes {
            if v["view"] != "structural"
                || !matches!(v["syntax_kind"].as_str(), Some("path" | "callable_path"))
            {
                continue;
            }
            let kind = match k {
                "81.1" => "Q",
                "85.2" => "Work",
                "50.1" => "B",
                "74.1" => "R",
                _ => "R",
            };
            let (target, _) = nodes
                .iter()
                .find(|(_, v)| v["path"] == serde_json::json!(["hostWorld", "other", kind]))
                .unwrap();
            let mut forged = doc.clone();
            let node = &mut forged["nodes"][id];
            node["view"] = "name".into();
            node["name_details"] = serde_json::json!({"referenced_declaration":{"ref":target}});
            assert!(
                ResolvedGraph::from_json(&forged.to_string()).is_err(),
                "{k} {id}"
            );
            checked += 1;
        }
        if matches!(k, "50.1" | "81.1" | "83.1" | "85.2" | "87.1") {
            assert!(checked > 0, "{k}");
        }
    }
}

#[test]
fn selected_paths_cannot_claim_a_foreign_result_type() {
    let parser = Parser::embedded().unwrap();
    for &(k, s) in CASES {
        if !matches!(
            k,
            "68.1" | "74.1" | "75.1" | "79.1" | "81.1" | "83.1" | "83.2" | "87.1"
        ) {
            continue;
        }
        let files = application(s, "public create A as other");
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let j = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
        assert_eq!(ResolvedGraph::from_json(&j).unwrap().to_json().unwrap(), j);
        let doc: serde_json::Value = serde_json::from_str(&j).unwrap();
        let nodes = doc["nodes"].as_object().unwrap();
        let (foreign, _) = nodes
            .iter()
            .find(|(_, n)| n["path"] == serde_json::json!(["hostWorld", "other", "S"]))
            .unwrap();
        let mut checked = 0;
        for (edge, n) in nodes {
            if !matches!(n["syntax_kind"].as_str(), Some("path" | "callable_path")) {
                continue;
            }
            assert!(n["result_type"].is_null());
            let mut changed = doc.clone();
            changed["nodes"][edge]["result_type"] = serde_json::json!({"ref":foreign});
            assert!(
                ResolvedGraph::from_json(&changed.to_string()).is_err(),
                "{k} {edge}"
            );
            checked += 1;
        }
        assert!(checked > 0);
    }
}

#[test]
fn final_filter_type_belongs_to_the_projection() {
    let parser = Parser::embedded().unwrap();
    let source = CASES.iter().find(|(k, _)| *k == "80.1").unwrap().1;
    let files = application(source, "public create A as other");
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let j = docs.checked_graph("a", 128).unwrap().to_json().unwrap();
    assert_eq!(ResolvedGraph::from_json(&j).unwrap().to_json().unwrap(), j);
    let doc: serde_json::Value = serde_json::from_str(&j).unwrap();
    let nodes = doc["nodes"].as_object().unwrap();
    let mut count = 0;
    for projection in nodes.values().filter(|e| e["view"] == "projection") {
        let declared = projection["result_type"]["ref"].as_str().unwrap();
        assert_eq!(nodes[declared]["name"], "Text");
        let items =
            nodes[projection["children"]["ref"].as_str().unwrap()]["representation"]["items"]
                .as_array()
                .unwrap();
        let suffix = items.last().unwrap()["ref"].as_str().unwrap();
        let field = nodes[suffix]["name_details"]["referenced_declaration"]["ref"]
            .as_str()
            .unwrap();
        let opposite = if nodes[field]["path"][1] == "app" {
            "other"
        } else {
            "app"
        };
        let (foreign, _) = nodes
            .iter()
            .find(|(_, v)| v["path"] == serde_json::json!(["hostWorld", opposite, "S"]))
            .unwrap();
        for part in items {
            let id = part["ref"].as_str().unwrap();
            let mut changed = doc.clone();
            changed["nodes"][id]["result_type"] = serde_json::json!({"ref":foreign});
            assert!(ResolvedGraph::from_json(&changed.to_string()).is_err());
        }
        count += 1;
    }
    assert_eq!(count, 2);
}
