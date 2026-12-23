use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn analyze(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    docs.analyze("main.garns", 128).unwrap()
}

const POLICY: &str = "module Base {public replaceable policy Allow(x:Text):true} module Child inherits Base {public override policy Allow(x:Text):false}
world HostWorld {public create Child as app}
create HostWorld as hostWorld build mainBuild {world hostWorld}";
const VIEW: &str = "module M {public record R {id:Text; name:Text} public source S of R {key(id)} public extern context Caller {allowed:Boolean} public policy Allowed:Caller.allowed public contextual view V of R {key(id) depends {S;Caller} authority {Allowed} select {from S as s show id=s.id,name=s.name}}}
world HostWorld {public create M as app public query accessRows() {select {app.V}}}
create HostWorld as hostWorld build mainBuild {world hostWorld}";
const REQUIRED: &str = "module M {public record R {id:Text; name:Text} public source S of R {key(id)} public extern context Evidence {allowed:Boolean} requires context Caller:Evidence public contextual view V of R {key(id) depends {S;Caller} authority {Caller.allowed} select {from S as s show id=s.id,name=s.name}}}
world HostWorld {public create M as app public query accessRows() {select {app.V}}}
create HostWorld as hostWorld build mainBuild {world hostWorld}";
const MEMBER: &str = "module A {public enum Action {go,stop} public signature Host {function permits(action:Action) : Boolean} public member host:Host public predicate P()=host.permits(go) protected contextual key(input:{name:Text})=input.name}
world HostWorld {public create A as app}
create HostWorld as hostWorld build mainBuild {world hostWorld}";
const EVIDENCE: &str = "module A {public extern signature Evidence {function valid() : Boolean} public extern context Caller {proof:Evidence} requires context trusted:Caller public predicate P()=trusted.proof.valid() public operation run() {authority {P()}}}
world HostWorld {public create A as app}
create HostWorld as hostWorld build mainBuild {world hostWorld}";
const FORMAT: &str = "module A {public primitive Id {base Integer} public signature Codec {function encode(value:Text) : Bytes} public member codec:Codec public format Doc:Text {canonical codec}}
world HostWorld {public create A as app}
create HostWorld as hostWorld build mainBuild {world hostWorld}";
#[test]
fn selected_contracts() {
    for source in [POLICY, VIEW, REQUIRED, MEMBER, EVIDENCE, FORMAT] {
        let report = analyze(source);
        assert_eq!(report["exit_code"], 0, "{source} {report}");
    }
}

#[test]
fn selected_contract_failures() {
    for (source, expected) in [
        (
            POLICY.replace("x:Text):false", "x:Integer):false"),
            "E_OVERRIDE_CONTRACT",
        ),
        (POLICY.replace("replaceable ", ""), "E_OVERRIDE_FORBIDDEN"),
        (VIEW.replace("S;Caller", "S"), "E_DEPENDS_MISSING"),
        (
            REQUIRED.replace("S;Caller", "S;Evidence"),
            "E_DEPENDS_MISSING",
        ),
        (
            REQUIRED.replace("allowed:Boolean", "allowed:Text"),
            "E_TYPE",
        ),
        (
            EVIDENCE.replace("run()", "run(e:Evidence)"),
            "E_HOST_EVIDENCE_INPUT",
        ),
        (MEMBER.replace("permits(go)", "permits(missing)"), "E_NAME"),
        (MEMBER.replace("permits(go)", "permits()"), "E_ARITY"),
        (MEMBER.replace("input.name", "input.other"), "E_MEMBER"),
        (EVIDENCE.replace("proof.valid", "proof.missing"), "E_MEMBER"),
        (EVIDENCE.replace(" : Boolean", " : Text"), "E_TYPE"),
        (
            EVIDENCE.replace("function valid()", "associated target valid"),
            "E_TYPE",
        ),
        (
            EVIDENCE.replace(" : Boolean", " : Boolean throws Text"),
            "E_TYPE",
        ),
        (
            VIEW.replace("allowed:Boolean", "allowed:Boolean optional"),
            "E_NATIVE_REPORT_UNSUPPORTED",
        ),
        (FORMAT.replace("codec:Codec", "codec:Text"), "E_TYPE"),
    ] {
        let report = analyze(&source);
        assert!(
            report["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == expected),
            "{source} expected {expected} in {}",
            report["diagnostics"]
        );
    }
}

#[test]
fn ordinary_helper_and_unused_signature_remain_selectable() {
    let source = "module A {public signature S {x:Text}
        protected contextual label(x:Text)=x}
        world W {public create A as app} create W as w build mainBuild {world w}";
    let report = analyze(source);
    assert_eq!(report["exit_code"], 0, "{}", report["diagnostics"]);
}

#[test]
fn method_operands_are_not_unconditionally_enum_labels() {
    for source in [
        MEMBER.replace("P()", "P(go:Text)"),
        MEMBER.replace("go", "true"),
    ] {
        let report = analyze(&source);
        assert!(
            !report["diagnostics"].as_array().unwrap().is_empty(),
            "{source}"
        );
    }
}

#[test]
fn required_context_reachability() {
    for (source, consumer, origin, host, label) in [
        (
            REQUIRED,
            "public query accessRows() {select {app.V}}",
            "V",
            "Caller",
            "Caller(): Evidence",
        ),
        (
            EVIDENCE,
            "public operation run() {authority {P()}}",
            "P",
            "trusted",
            "trusted(): Caller",
        ),
    ] {
        let used = analyze(source);
        let edges = &used["reference_edges"];
        assert!(
            edges
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["origin"]["name"] == origin
                    && e["target"]["name"] == host
                    && e["signature"]["label"] == label),
            "{edges}"
        );
        let unused = analyze(&source.replace(consumer, ""));
        assert_eq!(unused["coverage_complete"], false);
        assert!(
            unused["reference_groups"]
                .to_string()
                .contains("E_REFERENCE_FUNCTION"),
            "{}",
            unused["reference_groups"]
        );
    }
}
