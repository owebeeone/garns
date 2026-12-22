//! Runtime declarations share one checker between library and selected visits.
use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;

fn verify(body: &str, error: Option<&str>, graph: bool) {
    let parser = Parser::embedded().unwrap();
    let source =
        format!("world Demo {{ {body} }} create Demo as demo build mainBuild {{ world demo }}");
    let files = [("main.garns".to_owned(), source)];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(false, 128).unwrap(),
        docs.analyze("main.garns", 128).unwrap(),
    ] {
        let diagnostics = &report["diagnostics"];
        assert_eq!(report["passed"], error.is_none(), "{body}: {diagnostics}");
        if let Some(code) = error {
            assert!(
                diagnostics
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == code),
                "{body}: {diagnostics}"
            );
        }
    }
    if graph {
        let live = docs.checked_graph("main.garns", 128).unwrap();
        let json = live.to_json().unwrap();
        assert_eq!(
            ResolvedGraph::from_json(&json).unwrap().to_json().unwrap(),
            json
        );
    }
}

#[test]
fn transaction_clock_resolves_the_builtin_and_checks_its_destination() {
    let default = "record Log {created:optional[Time] default transaction_time()}";
    verify(
        &format!("intent Moment:Text requires true type Time=Moment {default}"),
        None,
        false,
    );
    verify(&default.replace("optional[Time]", "Integer"), None, false);
    for ty in ["Boolean", "list[Text]", "optional[Boolean]"] {
        verify(
            &default.replace("optional[Time]", ty),
            Some("E_TYPE"),
            false,
        );
    }
    let plain = default.replace("optional[Time]", "Text");
    verify(
        &plain.replace("time()", "time(1)"),
        Some("E_ARGUMENT_KIND"),
        false,
    );
    verify(
        &format!("requires pure function transaction_time(x:Text):Text {plain}"),
        Some("E_ARGUMENT_KIND"),
        false,
    );
    verify(
        &format!("requires pure function transaction_time():Boolean {plain}"),
        Some("E_TYPE"),
        false,
    );
}

#[test]
fn clock_update_checks_the_event_resource_key_and_field() {
    let program = "record Log {id:Integer stamp:Text on Written(id){set Logs for id {stamp=transaction_time()}}} resource Logs of Log {identity(id) supplied}";
    verify(program, None, false);
    verify(
        &program.replace("stamp:Text", "stamp:Boolean"),
        Some("E_TYPE"),
        false,
    );
    for change in [
        "for unknown",
        "for stamp",
        "for id and missing",
        "for id or missing",
    ] {
        verify(
            &program.replace("for id", change),
            Some("E_NATIVE_REPORT_UNSUPPORTED"),
            false,
        );
    }
    verify(
        &program.replace("stamp=", "other="),
        Some("E_NATIVE_REPORT_UNSUPPORTED"),
        false,
    );
    verify(
        &program.replace("time()", "time(1)"),
        Some("E_NATIVE_REPORT_UNSUPPORTED"),
        false,
    );
}

#[test]
fn derived_literals_and_applied_field_aliases_round_trip() {
    let body = r#"derived Caption="Header" derived Labels:set[Text]={"","b"} record Item { names:optional[Text] derived copy:optional[Text]=names }"#;
    verify(body, None, true);
    verify(
        &body.replace("copy:optional[Text]", "copy:optional[Integer]"),
        Some("E_TYPE"),
        false,
    );
    verify(&body.replace("\"b\"", "true"), Some("E_TYPE"), false);
    verify(&body.replace("=names", "=missing"), Some("E_MEMBER"), false);
}

#[test]
fn runtime_operations_check_carriers_and_binder_scope() {
    let body = r#"intent Token:Text requires matches($,"a")
    intent Packet:Bytes requires length($)==3
    predicate limited(n:ExactNumber)=n>=-90 and n*2%1==0
    predicate small(items:list[optional[Text]])=length(items)<=3 and every elem in items {elem!=null and (length(elem)<=8 and elem!="")}
    predicate allowed(x:optional Text)=x=="" or x==null or x in {"a","b"}"#;
    verify(body, None, true);
    verify(
        &body.replace("Token:Text", "Token:Integer"),
        Some("E_ARGUMENT_KIND"),
        false,
    );
    verify(
        &body.replace("elem!=null and ", ""),
        Some("E_ARGUMENT_KIND"),
        false,
    );
    verify(
        &body.replace("length(elem)", "length(missing)"),
        Some("E_NAME"),
        false,
    );
    verify(
        "predicate bad(x:Integer)=length(x)==1",
        Some("E_ARGUMENT_KIND"),
        false,
    );
    verify("predicate bad(x:Text)=x==1", Some("E_TYPE"), false);
}

const ROWS: &str = "record Item {id:Text} resource Items of Item {identity(id) supplied}
    record Link {id:Text item:identity[Items]} resource Links of Link {identity(id) supplied}";

#[test]
fn read_aliases_are_lexical_and_checked_in_each_selection() {
    let body=format!("{ROWS} query find(k:Text) {{select {{ Items as r where r.id==k }} }}
        query related(k:Text) {{select {{ Items as r where exists Links e where e.id==k and e.item==r }} }}
        query fallback(k:Text) {{select {{first_of {{Items as r where r.id==k; Links as e where e.id==k}}}}}}");
    verify(&body, None, true);
    verify(
        &body.replace("e.item==r", "e.other==r"),
        Some("E_MEMBER"),
        false,
    );
    verify(
        &body.replace("e.item==r", "e.item==e"),
        Some("E_TYPE"),
        false,
    );
    verify(
        &body.replace("r.id==k", "r.id==true"),
        Some("E_TYPE"),
        false,
    );
    verify(
        &body.replace("Links e where", "Links r where"),
        Some("E_DUPLICATE"),
        false,
    );
}

#[test]
fn direct_host_calls_use_typed_field_and_query_arguments() {
    let body = "requires pure function convert(raw:Text):Integer
        record Item {label:Text derived size:Integer=convert(label)}
        query measure(x:Text){show convert(x)}";
    verify(body, None, true);
    verify(
        &body.replace("size:Integer", "size:Boolean"),
        Some("E_TYPE"),
        false,
    );
    verify(
        &body.replace("label:Text", "label:Boolean"),
        Some("E_ARGUMENT_KIND"),
        false,
    );
    verify(
        &body.replace("convert(x)", "convert()"),
        Some("E_ARGUMENT_KIND"),
        false,
    );
    let method = "signature Reader {function measure(x:Text):Integer} requires context reader:Reader query size(x:Text){show reader.measure(x)}";
    verify(method, None, false);
    verify(
        &method.replace("size(x:Text)", "size(x:Boolean)"),
        Some("E_ARGUMENT_KIND"),
        false,
    );
}

#[test]
fn derived_literals_and_parameter_reads_retain_result_types() {
    let body = format!(
        r#"{ROWS}
        requires pure function echo(s:Text):Text
        derived code:Text=echo("abc")
        derived changed="a"!="b"
        query lookup(owner:identity[Items]){{from Links as link where link.id==owner.id}}"#
    );
    verify(&body, None, true);
    verify(
        &body.replace("owner.id", "owner.unknown"),
        Some("E_MEMBER"),
        false,
    );
    verify(
        r#"requires value input:Text derived changed=input=="a""#,
        None,
        false,
    );
    verify(
        r#"requires value input:Integer derived changed=input=="a""#,
        Some("E_TYPE"),
        false,
    );
}

#[test]
fn malformed_set_shapes_and_unattached_named_derived_are_rejected() {
    let parser = Parser::embedded().unwrap();
    let files=[("main.garns".to_owned(), r#"world Demo {derived Words:set[Text]={"a","b"}} create Demo as demo build mainBuild {world demo}"#.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let raw = docs
        .checked_graph("main.garns", 128)
        .unwrap()
        .to_json()
        .unwrap();
    for mutation in ["type", "separator", "parent", "element"] {
        let mut graph: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let nodes = graph["nodes"].as_object_mut().unwrap();
        match mutation {
            "type" => {
                nodes
                    .values_mut()
                    .find(|n| n["syntax_kind"] == "set_literal")
                    .unwrap()["result_type"] = serde_json::Value::Null
            }
            "separator" => {
                nodes.values_mut().find(|n| n["kind"] == "COMMA").unwrap()["kind"] = "PLUS".into()
            }
            "parent" => {
                nodes.values_mut().find(|n| n["kind"] == "derived").unwrap()["path"] =
                    serde_json::json!(["demo", "orphan", "Words"])
            }
            _ => {
                nodes
                    .values_mut()
                    .find(|n| n["syntax_kind"] == "string")
                    .unwrap()["result_type"] = serde_json::Value::Null
            }
        }
        assert!(
            ResolvedGraph::from_json(&graph.to_string()).is_err(),
            "{mutation}"
        );
    }
}

#[test]
fn an_open_timestamp_obligation_does_not_mask_a_fixed_collection() {
    let parser = Parser::embedded().unwrap();
    let check = |ty: &str, suffix: &str| {
        let source = format!(
            "module M[type T] {{record Entry {{stamp:{ty} default transaction_time()}}}} {suffix}"
        );
        let docs =
            ApplicationDocuments::parse(&parser, &[("main.garns".to_string(), source)]).unwrap();
        docs.check(true, 128).unwrap()
    };
    assert_eq!(check("T", "")["exit_code"], 3);
    assert_eq!(check("list[T]", "")["exit_code"], 1);
    assert_eq!(
        check("T", "export create M[Boolean] as bad")["exit_code"],
        1
    );
}

#[test]
fn nested_sources_and_host_heads_cannot_bypass_query_bindings() {
    let body = format!(
        "{ROWS} query related(k:Text) {{select {{ Items as i where exists Links e where e.id==k and e.item==i }} }}"
    );
    verify(&body, None, true);
    for shadowed in [
        body.replace("k:Text", "Links:Text")
            .replace("==k", "==Links"),
        body.replace("as i", "as Links").replace("==i", "==Links"),
        body.replace("e.id==k", "exists Items x where x.id==k")
            .replace("Links e", "Links Items"),
    ] {
        verify(&shadowed, Some("E_MEMBER"), false);
    }
    for argument in ["k", r#""a""#] {
        let source = format!(
            "requires pure function convert(raw:Text):Integer query measure(k:Text){{show convert({argument})}}"
        );
        verify(&source, None, true);
        verify(
            &source
                .replace("k:Text", "convert:Text")
                .replace("convert(k)", "convert(convert)"),
            Some("E_NATIVE_REPORT_UNSUPPORTED"),
            false,
        );
    }
}

#[test]
fn derived_headers_are_checked_before_body_dispatch() {
    for body in [r#"echo("hello")"#, r#""hello""#] {
        let source = format!("requires pure function echo(raw:Text):Text derived z={body}");
        verify(&source, None, true);
        for header in ["Missing as z", "z.foo"] {
            verify(
                &source.replace("derived z", &format!("derived {header}")),
                Some("E_NATIVE_REPORT_UNSUPPORTED"),
                false,
            );
        }
    }
}

#[test]
fn row_identity_comparisons_are_symmetric() {
    for op in ["==", "!=", "<", ">", ">=", "<="] {
        let equality = matches!(op, "==" | "!=");
        for condition in [format!("k{op}r"), format!("r{op}k")] {
            let body = format!(
                "{ROWS} query find(k:identity[Items]){{select {{Items as r where {condition}}}}}"
            );
            verify(&body, (!equality).then_some("E_TYPE"), equality);
        }
    }
}

fn checked_json(body: &str) -> serde_json::Value {
    let parser = Parser::embedded().unwrap();
    let files = [(
        "main.garns".to_owned(),
        format!("world Demo {{ {body} }} create Demo as demo build mainBuild {{world demo}}"),
    )];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let raw = docs
        .checked_graph("main.garns", 128)
        .unwrap()
        .to_json()
        .unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&raw).unwrap().to_json().unwrap(),
        raw
    );
    serde_json::from_str(&raw).unwrap()
}

#[test]
fn derived_comparisons_use_only_transparent_carriers() {
    for (a, b) in [
        ("T", "Integer"),
        ("optional[T]", "optional[Integer]"),
        ("list[optional[T]]", "list[optional[Integer]]"),
    ] {
        let body = format!("type T=Integer record Pair {{a:{a} b:{b} derived same=a==b}}");
        verify(&body, None, true);
        verify(&body.replace("T=Integer", "T=Text"), Some("E_TYPE"), false);
    }
    verify(
        "type T=Integer record Pair {a:T b:Integer derived total=a+b}",
        None,
        true,
    );
    verify(
        "type T=Integer requires $>1 type U=Integer requires $>2 record Pair {a:T b:U derived same=a==b}",
        Some("E_TYPE"),
        false,
    );
    verify(
        &format!("{ROWS} record Pair {{a:identity[Items] b:identity[Links] derived same=a==b}}"),
        Some("E_TYPE"),
        false,
    );
    let source = "type T=Integer record Pair {a:T b:Integer derived same=a==b}";
    for carrier in ["Boolean", "T"] {
        let mut graph = checked_json(source);
        let nodes = graph["nodes"].as_object_mut().unwrap();
        let target = nodes
            .iter()
            .find(|(_, n)| n["name"] == carrier)
            .unwrap()
            .0
            .clone();
        nodes.values_mut().find(|n| n["name"] == "T").unwrap()["details"]["base_type"]["ref"] =
            target.into();
        assert!(ResolvedGraph::from_json(&graph.to_string()).is_err());
    }
}

#[test]
fn unused_existential_sources_still_require_their_own_resource() {
    let body = format!(
        "{ROWS} query find(k:Text){{select {{Items as i where exists Links e where true}}}}"
    );
    verify(&body, None, true);
    verify(
        &body.replace("where true", "where e.item==i and e.id==k"),
        None,
        true,
    );
    let mut graph = checked_json(&body);
    let nodes = graph["nodes"].as_object_mut().unwrap();
    let key = |name: &str| {
        nodes
            .iter()
            .find(|(_, n)| n["kind"] == "target" && n["name"] == name)
            .unwrap()
            .0
            .clone()
    };
    let (items, links) = (key("Items"), key("Links"));
    let path = nodes
        .values_mut()
        .find(|n| {
            n["syntax_kind"] == "path"
                && n["name_details"]["referenced_declaration"]["ref"] == links
        })
        .unwrap();
    path["name_details"]["referenced_declaration"]["ref"] = items.into();
    assert!(ResolvedGraph::from_json(&graph.to_string()).is_err());
}

#[test]
fn reordered_host_arguments_bind_each_parameter_once_on_import() {
    for body in [
        r#"derived a=f(y="hi",x=1)"#,
        "query q(k:Text){show f(y=k,x=1)}",
    ] {
        let source = format!("requires pure function f(x:Integer,y:Text):Text {body}");
        verify(&source, None, true);
        for label in ["x", "z"] {
            let mut graph = checked_json(&source);
            let nodes = graph["nodes"].as_object_mut().unwrap();
            nodes
                .values_mut()
                .find(|n| n["tag"] == "call_argument" && n["label"] == "y")
                .unwrap()["label"] = label.into();
            nodes
                .values_mut()
                .find(|n| n["kind"] == "NAME" && n["text"] == "y")
                .unwrap()["text"] = label.into();
            assert!(ResolvedGraph::from_json(&graph.to_string()).is_err());
        }
    }
}

#[test]
fn object_keys_and_payloads_compare_independent_alias_chains() {
    let declarations = "type T=Text type U=Integer type K=T type V=U";
    for (a, b) in [
        ("object[T,Integer]", "object[Text,Integer]"),
        ("object[T,Integer]", "object[T,U]"),
        (
            "list[object[K,optional[V]]]",
            "list[object[Text,optional[Integer]]]",
        ),
        ("object[K,object[T,V]]", "object[T,object[Text,U]]"),
    ] {
        let body = format!("{declarations} record Pair {{a:{a} b:{b} derived same=a==b}}");
        verify(&body, None, true);
    }
    let body = format!(
        "{declarations} record Pair {{a:object[K,V] b:object[Text,Integer] derived same=a==b}}"
    );
    verify(
        &body.replace("U=Integer", "U=Boolean"),
        Some("E_TYPE"),
        false,
    );
    for (alias, base) in [("T", "K"), ("T", "Integer"), ("U", "V"), ("U", "Boolean")] {
        let mut graph = checked_json(&body);
        let nodes = graph["nodes"].as_object_mut().unwrap();
        let target = nodes
            .iter()
            .find(|(_, n)| n["name"] == base)
            .unwrap()
            .0
            .clone();
        nodes.values_mut().find(|n| n["name"] == alias).unwrap()["details"]["base_type"]["ref"] =
            target.into();
        assert!(
            ResolvedGraph::from_json(&graph.to_string()).is_err(),
            "{alias} -> {base}"
        );
    }
}

fn reject_source_redirects(body: &str, original: &str, others: &[&str]) {
    verify(body, None, true);
    let intact = checked_json(body);
    for other in others {
        let mut graph = intact.clone();
        let nodes = graph["nodes"].as_object_mut().unwrap();
        let key = |path: &str| {
            let path = serde_json::json!(path.split('.').collect::<Vec<_>>());
            nodes
                .iter()
                .find(|(_, n)| n["kind"] == "target" && n["path"] == path)
                .unwrap()
                .0
                .clone()
        };
        let (source, destination) = (key(original), key(other));
        let path = nodes
            .values_mut()
            .find(|n| {
                n["syntax_kind"] == "path"
                    && n["name_details"]["referenced_declaration"]["ref"] == source
            })
            .unwrap();
        path["name_details"]["referenced_declaration"]["ref"] = destination.into();
        assert!(
            ResolvedGraph::from_json(&graph.to_string()).is_err(),
            "{original} -> {other}"
        );
    }
}

#[test]
fn unused_exists_respects_component_ownership_and_resource_aliases() {
    let query = "public query find(k:Text){select {Items as i where exists Links e where true}}";
    let outer = format!("{ROWS} module A {{{query}}} create A as a");
    reject_source_redirects(&outer, "demo.Links", &["demo.Items"]);
    let module = format!("module M {{{ROWS} public alias Links as Ref public alias Ref as Next}}");
    let world = format!("{ROWS} {module} create M as m create M as sibling alias m as other");
    for source in ["m.Links", "m.Next", "other.Ref"] {
        let body = format!(
            "{world} {}",
            query.replace("exists Links", &format!("exists {source}"))
        );
        reject_source_redirects(
            &body,
            "demo.m.Links",
            &[
                "demo.Items",
                "demo.Links",
                "demo.m.Items",
                "demo.sibling.Links",
            ],
        );
    }
    let nested = format!(
        "{world} module N {{ public create M as inner }} create N as n module A {{{}}} create A as a",
        query.replace("exists Links", "exists n.inner.Links")
    );
    reject_source_redirects(
        &nested,
        "demo.n.inner.Links",
        &["demo.Links", "demo.m.Links"],
    );
    let resource_alias = format!(
        "{world} alias m.Links as R alias R as S {}",
        query.replace("exists Links", "exists S")
    );
    reject_source_redirects(
        &resource_alias,
        "demo.m.Links",
        &["demo.Links", "demo.sibling.Links"],
    );
    let split = "record Item {id:Text} resource Items of Item {identity(id) supplied} module A {public record Link {id:Text item:identity[Items]} public resource Links of Link {identity(id) supplied}} create A as a";
    reject_source_redirects(
        &format!(
            "{split} {}",
            query.replace("exists Links", "exists a.Links")
        ),
        "demo.a.Links",
        &["demo.Items"],
    );
}

#[test]
fn shared_and_external_existential_providers_round_trip() {
    let parser = Parser::embedded().unwrap();
    for (members, source) in [
        ("shared inherit m", "Links"),
        (ROWS, "m.Links"),
        (&format!("{ROWS} alias m as provider"), "provider.Links"),
    ] {
        let body = format!(
            "module M {{public record Item {{id:Text}} public resource Items of Item {{identity(id) supplied}} public record Link {{id:Text}} public resource Links of Link {{identity(id) supplied}}}} create M as m world Demo {{{members} query find(){{select {{Items as i where exists {source} e where true}}}}}} create Demo as demo build mainBuild {{world demo}}"
        );
        let docs =
            ApplicationDocuments::parse(&parser, &[("main.garns".to_owned(), body)]).unwrap();
        for report in [
            docs.check(false, 128).unwrap(),
            docs.analyze("main.garns", 128).unwrap(),
        ] {
            assert_eq!(report["passed"], true, "{}", report["diagnostics"]);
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
    }
}

#[test]
fn duplicate_detached_provider_paths_do_not_choose_by_record_order() {
    let parser = Parser::embedded().unwrap();
    let source = format!(
        "module M {{public record Entry {{id:Text}} public resource Entries of Entry {{identity(id) supplied}}}} create M as m create M as other world Demo {{{ROWS} alias other.Entries as Backup query find(){{select {{ Items as i where exists m.Entries e where true }}}}}} create Demo as demo build mainBuild {{world demo}}"
    );
    let docs = ApplicationDocuments::parse(&parser, &[("main.garns".to_owned(), source)]).unwrap();
    let raw = docs
        .checked_graph("main.garns", 128)
        .unwrap()
        .to_json()
        .unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&raw).unwrap().to_json().unwrap(),
        raw
    );
    let mut graph: serde_json::Value = serde_json::from_str(&raw).unwrap();
    for node in graph["nodes"].as_object_mut().unwrap().values_mut() {
        if node["path"][0] == "other" {
            node["path"][0] = "m".into();
        }
    }
    let error = ResolvedGraph::from_json(&graph.to_string()).err().unwrap();
    assert!(error.to_string().contains("redirected existential source"));
}
