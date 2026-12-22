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
    for change in ["for unknown", "for stamp"] {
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
