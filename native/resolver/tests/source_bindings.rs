//! The checked source binding and the independent resource link must agree.
use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;
use serde_json::Value;

const MODULE: &str = "module M {public record Link {id:Text} public resource Links of Link {identity(id) supplied}} create M as m";

fn graph(prefix: &str, members: &str, path: &str) -> Value {
    graph_using(MODULE, prefix, members, path)
}

fn graph_using(module: &str, prefix: &str, members: &str, path: &str) -> Value {
    let source = format!(
        "{module} {prefix} world Demo {{
        record Item {{id:Text}} resource Items of Item {{identity(id) supplied}}
        {members} query find(){{select {{Items as i where exists {path} e where true}}}}
        }} create Demo as demo build mainBuild {{world demo}}"
    );
    let files = [("main.garns".to_owned(), source)];
    let parser = Parser::embedded().unwrap();
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(false, 128).unwrap(),
        docs.analyze("main.garns", 128).unwrap(),
        docs.check(true, 128).unwrap(),
    ] {
        assert_eq!(report["passed"], true, "{path} {:?}", report["diagnostics"]);
    }
    let live = docs.checked_graph("main.garns", 128).unwrap();
    let raw = live.to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&raw).unwrap().to_json().unwrap(),
        raw
    );
    serde_json::from_str(&raw).unwrap()
}

fn declaration(nodes: &Value, path: &str) -> String {
    nodes
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, n)| n["path"] == serde_json::json!(path.split('.').collect::<Vec<_>>()))
        .unwrap()
        .0
        .clone()
}

fn parts(nodes: &Value, id: &str) -> Vec<String> {
    let children = nodes[id]["children"]["ref"].as_str().unwrap();
    nodes[children]["representation"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["ref"].as_str().unwrap().into())
        .collect()
}

fn source(nodes: &Value) -> String {
    let query = declaration(nodes, "demo.find");
    let mut todo = vec![
        nodes[&query]["details"]["body"]["ref"]
            .as_str()
            .unwrap()
            .to_owned(),
    ];
    while let Some(id) = todo.pop() {
        if nodes[&id]["syntax_kind"] == "exists_expr" {
            return parts(nodes, &id)[0].clone();
        }
        todo.extend(parts(nodes, &id));
    }
    panic!("missing existential source");
}

fn reject_redirect(g: &Value, site: &str, to: &str) {
    let mut altered = g.clone();
    let dest = declaration(&g["nodes"], to);
    let edge = &mut altered["nodes"][site]["name_details"]["referenced_declaration"]["ref"];
    assert!(edge.is_string());
    assert_ne!(*edge, dest);
    *edge = dest.into();
    assert!(
        ResolvedGraph::from_json(&altered.to_string()).is_err(),
        "{site} redirected to {to}"
    );
}

#[test]
fn file_aliases_and_detached_creations_retain_the_checked_target() {
    for (prefix, path, target) in [
        ("alias m as alt", "alt.Links", "m.Links"),
        ("alias m.Links as L", "L", "m.Links"),
        (
            "alias m as alt alias alt as chosen",
            "chosen.Links",
            "m.Links",
        ),
        (
            "module N {public create M as inner} create N as n",
            "n.inner.Links",
            "n.inner.Links",
        ),
        (
            "module N {public create M as inner public alias inner as via} create N as n",
            "n.via.Links",
            "n.inner.Links",
        ),
        (
            "module N {public create M as inner public alias inner.Links as T} create N as n",
            "n.T",
            "n.inner.Links",
        ),
        (
            "module N {public shared inherit m} create N as n",
            "n.Links",
            "m.Links",
        ),
    ] {
        let g = graph(prefix, "", path);
        let nodes = &g["nodes"];
        let site = source(nodes);
        assert_eq!(
            nodes[&site]["name_details"]["referenced_declaration"]["ref"],
            declaration(nodes, target)
        );
        reject_redirect(&g, &site, "demo.Items");
    }
}

#[test]
fn qualified_and_transitive_shared_members_keep_the_selected_provider() {
    for members in [
        "module A {public shared inherit m} create A as a",
        "module B {public shared inherit m} create B as b module A {public shared inherit b} create A as a",
    ] {
        let g = graph("", members, "a.Links");
        let site = source(&g["nodes"]);
        reject_redirect(&g, &site, "demo.Items");
        reject_redirect(&g, parts(&g["nodes"], &site).last().unwrap(), "demo.a.A");
    }
}

#[test]
fn opposite_visibility_selects_opposite_providers_and_rejects_each_swap() {
    for (bases, selected, other) in [
        ("public shared inherit m shared inherit other", "m", "other"),
        ("shared inherit m public shared inherit other", "other", "m"),
    ] {
        let members = format!(
            "module A {{{bases}}} create A as a
          query left(){{select {{Items as i where exists m.Links e where true}}}}
          query right(){{select {{Items as i where exists other.Links e where true}}}}"
        );
        let g = graph("create M as other", &members, "a.Links");
        let nodes = &g["nodes"];
        let site = source(nodes);
        assert_eq!(
            nodes[&site]["name_details"]["referenced_declaration"]["ref"],
            declaration(nodes, &format!("{selected}.Links"))
        );
        reject_redirect(&g, &site, &format!("{other}.Links"));
        reject_redirect(
            &g,
            parts(nodes, &site).last().unwrap(),
            &format!("{other}.M"),
        );
    }
}

#[test]
fn a_module_definition_cannot_stand_in_for_the_owning_world() {
    let g = graph("", "module A {} create A as a", "Items");
    let site = source(&g["nodes"]);
    reject_redirect(&g, &parts(&g["nodes"], &site)[0], "demo.A");
}

#[test]
fn local_aliases_follow_detached_receivers_without_other_reads() {
    for (body, path) in [
        ("public shared inherit m", "Links"),
        ("public alias m.Links as L", "L"),
    ] {
        let prefix = format!("module N {{{body}}} create N as n");
        for alias in ["foo", "copy"] {
            for extra in [
                "".to_owned(),
                format!(
                    "query second(){{select {{Items as i where exists n.{path} e where true}}}}"
                ),
            ] {
                let g = graph(
                    &prefix,
                    &format!("alias n as {alias} {extra}"),
                    &format!("{alias}.{path}"),
                );
                reject_redirect(&g, &source(&g["nodes"]), "demo.Items");
            }
        }
    }
}

#[test]
fn detached_sharing_preserves_inherited_creation_and_alias_steps() {
    let prefix = "module N {public create M as inner public alias inner.Links as L public alias inner as w} create N as n module A {public shared inherit n} create A as a";
    for members in ["", "module D {public shared inherit a} create D as d"] {
        for path in ["a.inner.Links", "a.L", "a.w.Links"] {
            let g = graph(prefix, members, path);
            reject_redirect(&g, &source(&g["nodes"]), "demo.Items");
        }
    }
    for (body, path) in [
        ("public create M as inner", "n.inner.Links"),
        ("public alias m.Links as Alt", "n.Alt"),
    ] {
        let prefix = format!(
            "module B {{{body}}} create B as b module N {{public shared inherit b}} create N as n"
        );
        let g = graph(&prefix, "", path);
        reject_redirect(&g, &source(&g["nodes"]), "demo.Items");
    }
}

#[test]
fn visibility_selects_the_intermediate_instance_before_terminal_lookup() {
    let prefix = "module B {public create M as inner} create B as b create B as c";
    for (first, second) in [("b", "c"), ("c", "b")] {
        let bases = if first == "b" {
            "public shared inherit b shared inherit c"
        } else {
            "shared inherit b public shared inherit c"
        };
        let g = graph(
            prefix,
            &format!("module N {{{bases}}} create N as x"),
            "x.inner.Links",
        );
        let nodes = &g["nodes"];
        let site = source(nodes);
        assert_eq!(
            nodes[&site]["name_details"]["referenced_declaration"]["ref"],
            declaration(nodes, &format!("{first}.inner.Links"))
        );
        reject_redirect(&g, &site, &format!("{second}.inner.Links"));
        reject_redirect(&g, &parts(nodes, &site)[1], &format!("{second}.inner.M"));
    }
}

#[test]
fn shared_provider_labels_are_not_direct_declarations() {
    for (body, path, target) in [
        ("public alias other.Links as m", "n.m", "other.Links"),
        ("public create M as m", "n.m.Links", "n.m.Links"),
    ] {
        let prefix = format!(
            "create M as other alias m as base module N {{public shared inherit base {body}}} create N as n"
        );
        for (first, second, wrong) in [("n.Links", path, target), (path, "n.Links", "m.Links")] {
            let g = graph(
                &prefix,
                &format!(
                    "query second(){{select {{Items as i where exists {second} e where true}}}}"
                ),
                first,
            );
            reject_redirect(&g, &source(&g["nodes"]), wrong);
        }
    }
}

#[test]
fn checked_intermediate_share_constrains_an_inventoried_creation() {
    let members = "module D {public shared inherit x} create D as d";
    for (bases, other) in [
        ("public shared inherit b shared inherit c", "c"),
        ("shared inherit b public shared inherit c", "b"),
    ] {
        let prefix = format!(
            "module B {{public create M as inner}} create B as b create B as c module N {{{bases}}} create N as x"
        );
        let g = graph(&prefix, members, "x.inner.Links");
        reject_redirect(&g, &source(&g["nodes"]), &format!("{other}.inner.Links"));
    }
    let g = graph(
        "module B {public create M as inner} create B as b module C {public create M as second} create C as c module N {public shared inherit b public shared inherit c} create N as x",
        members,
        "x.inner.Links",
    );
    let nodes = &g["nodes"];
    reject_redirect(&g, &parts(nodes, &source(nodes))[1], "x.c");
}

#[test]
fn inherited_aliases_agree_by_effective_target() {
    for bases in [
        "public shared inherit b shared inherit c",
        "shared inherit b public shared inherit c",
    ] {
        let members = format!(
            "module N {{{bases}}} create N as x query second(){{select {{Items as i where exists other.Links e where true}}}}"
        );
        for (alias, path) in [
            ("m.Links as Ref", "x.Ref"),
            ("m.Links as L", "x.L"),
            ("m as via", "x.via.Links"),
            ("m as w", "x.w.Links"),
        ] {
            let prefix = format!(
                "create M as other module B {{public alias {alias}}} create B as b create B as c"
            );
            let g = graph(&prefix, &members, path);
            reject_redirect(&g, &source(&g["nodes"]), "other.Links");
        }
    }
}

#[test]
fn a_detached_share_can_reach_an_inventoried_resource() {
    for prefix in [
        "module N {public shared inherit m} create N as x",
        "module B {public shared inherit m} create B as b module N {public shared inherit b} create N as x",
    ] {
        for members in [
            "shared inherit m",
            "module D {public shared inherit m} create D as d",
        ] {
            let g = graph(prefix, members, "x.Links");
            reject_redirect(&g, &source(&g["nodes"]), "demo.Items");
            let g = graph(
                &format!("create M as other {prefix}"),
                &format!(
                    "{members} query second(){{select {{Items as i where exists other.Links e where true}}}}"
                ),
                "x.Links",
            );
            reject_redirect(&g, &source(&g["nodes"]), "other.Links");
        }
    }
}

#[test]
fn terminal_alias_selects_between_resources_on_one_component() {
    let module = MODULE.replace(
        "}} create M",
        "} public resource Others of Link {identity(id) supplied}} create M",
    );
    let prefix = "module B {public alias m.Links as L} create B as b module C {public alias m.Others as L} create C as c";
    for (bases, correct, wrong) in [
        (
            "public shared inherit b shared inherit c",
            "m.Links",
            "m.Others",
        ),
        (
            "shared inherit b public shared inherit c",
            "m.Others",
            "m.Links",
        ),
    ] {
        let local = format!("module N {{{bases}}} create N as x");
        let inherited = format!(
            "{prefix} module N {{{bases}}} module A {{public create N as x}} create A as a"
        );
        for (library, members, path) in [
            (prefix, local.as_str(), "x.L"),
            (inherited.as_str(), "shared inherit a", "x.L"),
            (inherited.as_str(), "shared inherit a", "a.x.L"),
        ] {
            let g = graph_using(&module, library, members, path);
            let nodes = &g["nodes"];
            let site = source(nodes);
            assert_eq!(
                nodes[&site]["name_details"]["referenced_declaration"]["ref"],
                declaration(nodes, correct)
            );
            reject_redirect(&g, &site, wrong);
            reject_redirect(
                &g,
                parts(nodes, &site).last().unwrap(),
                if wrong == "m.Others" { "c.L" } else { "b.L" },
            );
        }
    }
}

#[test]
fn inherited_head_retains_the_selected_creation() {
    let module = MODULE.replace(
        "}} create M",
        "} public resource Others of Link {identity(id) supplied}} create M",
    );
    let prefix = "module B {public alias m.Links as L} create B as b module C {public alias m.Others as L} create C as c module A {public create B as x} create A as a module D {public create C as x} create D as d";
    for (bases, selected, wrong, other, alias) in [
        (
            "public shared inherit a shared inherit d",
            "m.Links",
            "m.Others",
            "d.x.C",
            "d.x.L",
        ),
        (
            "shared inherit a public shared inherit d",
            "m.Others",
            "m.Links",
            "a.x.B",
            "a.x.L",
        ),
    ] {
        let library = format!("{prefix} module E {{{bases}}} create E as t");
        for path in ["x.L", "t.x.L"] {
            let g = graph_using(&module, &library, "shared inherit t", path);
            let nodes = &g["nodes"];
            let site = source(nodes);
            assert_eq!(
                nodes[&site]["name_details"]["referenced_declaration"]["ref"],
                declaration(nodes, selected)
            );
            let links = parts(nodes, &site);
            reject_redirect(&g, &site, wrong);
            reject_redirect(&g, &links[links.len() - 2], other);
            reject_redirect(&g, links.last().unwrap(), alias);
        }
    }
}

#[test]
fn file_alias_precedes_inherited_heads_but_not_a_direct_declaration() {
    let module = MODULE.replace(
        "}} create M",
        "} public resource Others of Link {identity(id) supplied}} create M",
    );
    let prefix = "module B {public alias m.Links as L} create B as b module C {public alias m.Others as L} create C as c";
    for bases in [
        "public shared inherit b shared inherit c",
        "shared inherit b public shared inherit c",
        "public shared inherit c shared inherit b",
    ] {
        let library = format!(
            "{prefix} module N {{{bases}}} module A {{public create N as x}} create A as a"
        );
        for (alias, path) in [("b", "x.L"), ("m.Links", "x")] {
            let g = graph_using(
                &module,
                &format!("{library} alias {alias} as x"),
                "shared inherit a",
                path,
            );
            let nodes = &g["nodes"];
            let site = source(nodes);
            let links = parts(nodes, &site);
            assert_eq!(
                nodes[&links[0]]["name_details"]["referenced_declaration"]["ref"],
                declaration(nodes, "x")
            );
            assert_eq!(
                nodes[&site]["name_details"]["referenced_declaration"]["ref"],
                declaration(nodes, "m.Links")
            );
            reject_redirect(&g, &site, "m.Others");
            reject_redirect(&g, &links[0], "a.x.N");
            if path == "x.L" {
                reject_redirect(&g, &links[1], "c.L");
            }
        }
        let g = graph_using(
            &module,
            &format!("{library} alias b as x"),
            "create C as x shared inherit a",
            "x.L",
        );
        let nodes = &g["nodes"];
        let site = source(nodes);
        assert_eq!(
            nodes[&site]["name_details"]["referenced_declaration"]["ref"],
            declaration(nodes, "m.Others")
        );
        reject_redirect(&g, &site, "m.Links");
    }
}

#[test]
fn local_creation_and_share_have_distinct_markers_for_one_component() {
    for members in [
        "create A as a shared inherit a",
        "shared inherit a create A as a",
        "create A as a alias a as b shared inherit b",
        "create A as a shared inherit a shared inherit a",
        "create A as a alias a as b shared inherit a shared inherit b",
    ] {
        let files = [(
            "main.garns".to_owned(),
            format!(
                "module A {{}} world Demo {{{members}}} create Demo as demo build mainBuild {{world demo}}"
            ),
        )];
        let parser = Parser::embedded().unwrap();
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for report in [
            docs.check(false, 128).unwrap(),
            docs.analyze("main.garns", 128).unwrap(),
            docs.check(true, 128).unwrap(),
        ] {
            assert_eq!(report["exit_code"], 0, "{members}: {report}");
        }
        let raw = docs
            .checked_graph("main.garns", 128)
            .unwrap()
            .to_json()
            .unwrap();
        assert_eq!(
            ResolvedGraph::from_json(&raw).unwrap().to_json().unwrap(),
            raw
        );
        let g: Value = serde_json::from_str(&raw).unwrap();
        let nodes = &g["nodes"];
        let world = declaration(nodes, "demo.Demo");
        let inventory = nodes[&world]["details"]["declarations"]["ref"]
            .as_str()
            .unwrap();
        let entries = nodes[inventory]["representation"]["items"]
            .as_array()
            .unwrap();
        let marker = |kind: &str| {
            let mut ids = entries
                .iter()
                .map(|r| r["ref"].as_str().unwrap())
                .filter(|&id| nodes[id]["kind"] == kind);
            let id = ids.next().unwrap();
            assert!(ids.next().is_none());
            assert_eq!(nodes[id]["path"], serde_json::json!(["demo", "a"]));
            assert_eq!(
                nodes[id]["alias_target"]["ref"],
                declaration(nodes, "demo.a.A")
            );
            id
        };
        let share = marker("shared");
        let instance = marker("instance");
        for (id, other) in [(share, instance), (instance, share)] {
            let mut bad = g.clone();
            bad["nodes"][id]["kind"] = nodes[other]["kind"].clone();
            assert!(ResolvedGraph::from_json(&bad.to_string()).is_err());
            let mut bad = g.clone();
            let items = bad["nodes"][inventory]["representation"]["items"]
                .as_array_mut()
                .unwrap();
            items.iter_mut().find(|item| item["ref"] == id).unwrap()["ref"] = other.into();
            assert!(ResolvedGraph::from_json(&bad.to_string()).is_err());
        }
    }
    for path in ["a.Links", "Links"] {
        let g = graph(
            "module B {public create M as a}",
            "create M as a shared inherit a create B as b",
            path,
        );
        let nodes = &g["nodes"];
        reject_redirect(&g, &source(nodes), "demo.b.a.Links");
        let mut altered = g.clone();
        let share = nodes
            .as_object()
            .unwrap()
            .iter()
            .find(|(_, n)| n["kind"] == "shared")
            .unwrap()
            .0;
        altered["nodes"][share]["alias_target"]["ref"] = declaration(nodes, "demo.b.a.M").into();
        assert!(ResolvedGraph::from_json(&altered.to_string()).is_err());
    }
}

#[test]
fn same_named_providers_keep_distinct_share_edges_in_either_order() {
    let parser = Parser::embedded().unwrap();
    let mut previous = None;
    for clauses in [
        "shared inherit a shared inherit b.a",
        "shared inherit b.a shared inherit a",
        "shared inherit a shared inherit b.a shared inherit b.a shared inherit a",
        "shared inherit b.a",
    ] {
        let files = [(
            "main.garns".to_owned(),
            format!(
                "module A {{}} module B {{public create A as a}} world Demo {{
                create A as a create B as b {clauses}
            }} create Demo as demo build mainBuild {{world demo}}"
            ),
        )];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for report in [
            docs.check(false, 128).unwrap(),
            docs.analyze("main.garns", 128).unwrap(),
            docs.check(true, 128).unwrap(),
        ] {
            assert_eq!(report["exit_code"], 0, "{clauses}: {report}");
        }
        let live = docs.checked_graph("main.garns", 128).unwrap();
        let raw = live.to_json().unwrap();
        let imported = ResolvedGraph::from_json(&raw).unwrap();
        assert_eq!(imported.to_json().unwrap(), raw);
        for graph in [&live, &imported] {
            let world = graph.worlds().next().unwrap();
            assert_eq!(
                world.find(&["a".into()]).unwrap().path(),
                ["demo", "a", "A"]
            );
            assert_eq!(
                world.find(&["b".into(), "a".into()]).unwrap().path(),
                ["demo", "b", "a", "A"]
            );
        }
        let g: Value = serde_json::from_str(&raw).unwrap();
        let nodes = &g["nodes"];
        let world = declaration(nodes, "demo.Demo");
        let inventory = nodes[&world]["details"]["declarations"]["ref"]
            .as_str()
            .unwrap();
        let entries = nodes[inventory]["representation"]["items"]
            .as_array()
            .unwrap();
        let local = declaration(nodes, "demo.a.A");
        let nested = declaration(nodes, "demo.b.a.A");
        let mut shares = std::collections::BTreeMap::new();
        for entry in entries {
            let id = entry["ref"].as_str().unwrap();
            if nodes[id]["kind"] != "shared" {
                continue;
            }
            let target = nodes[id]["alias_target"]["ref"].as_str().unwrap();
            assert!(shares.insert(target.to_owned(), id.to_owned()).is_none());
            let mut altered = g.clone();
            let other = if target == local { &nested } else { &local };
            altered["nodes"][id]["alias_target"]["ref"] = other.clone().into();
            assert!(ResolvedGraph::from_json(&altered.to_string()).is_err());
        }
        assert!(shares.contains_key(&nested));
        if clauses == "shared inherit b.a" {
            assert_eq!(shares.len(), 1);
        } else {
            assert_eq!(shares.len(), 2);
            assert_ne!(shares[&local], shares[&nested]);
            assert_eq!(previous.get_or_insert_with(|| shares.clone()), &shares);
        }
    }
}
