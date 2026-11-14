//! Exact numeric admission uses declared ranges; codec laws stay explicit.
use garns_resolver::application_report::check_documents;
use garns_syntax::Parser;
use serde_json::{Value, json};
fn report(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let documents = vec![(
        "/virtual/main.garns".to_owned(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid synthetic source: {source}"))
            .0,
    )];
    check_documents(&parser, &documents, 256)
}
fn program(low: &str, high: &str, unit: &str, epoch: &str, logical: &str) -> String {
    format!(
        "module D {{public primitive Instant {{epoch unix;unit microsecond;precision exact;minimum -1000;maximum 1000}} public primitive Physical {{epoch {epoch};unit {unit};precision exact;minimum {low};maximum {high}}} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires Bounded}} representation_catalogue C {{backend storage {{default representation for {logical}=D.Physical}}}}"
    )
}
fn accepted(source: &str) -> Value {
    let r = report(source);
    assert_eq!(r["diagnostics"], json!([]), "source={source}\n{r}");
    assert_eq!(r["complete"], true, "{r}");
    r
}
fn rejected(source: &str, code: &str) {
    let r = report(source);
    assert!(
        r["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == code),
        "source={source}\n{r}"
    );
    assert_eq!(r["complete"], false, "{r}");
}
#[test]
fn exact_numeric_domain_and_codec_boundary() {
    let r = accepted(&program(
        "-1000",
        "1000",
        "microsecond",
        "unix",
        "D.Instant",
    ));
    let checks = r["representation_checks"].as_array().unwrap();
    assert_eq!(checks.len(), 1, "{r}");
    assert_eq!(checks[0]["logical_range"], json!(["-1/1000", "1/1000"]));
    assert_eq!(checks[0]["logical_quantum"], "1/1000000");
    assert_eq!(checks[0]["admitted_numeric_domain"], true);
    assert_eq!(checks[0]["codec_laws_proved"], false);
}
#[test]
fn range_precision_epoch_and_unknown_domains_fail_with_specific_evidence() {
    rejected(
        &program("-999", "1000", "microsecond", "unix", "D.Instant"),
        "E_REPRESENTATION_RANGE",
    );
    rejected(
        &program("-1000", "1000", "millisecond", "unix", "D.Instant"),
        "E_REPRESENTATION_PRECISION",
    );
    rejected(
        &program("-1000", "1000", "microsecond", "other", "D.Instant"),
        "E_REPRESENTATION_EPOCH",
    );
    rejected(
        &program("-1000", "1000", "microsecond", "unix", "Text"),
        "E_UNPROVEN_DOMAIN",
    );
}
#[test]
fn predicate_and_validation_input_bounds_use_the_exact_logical_grid() {
    accepted(&program("-100", "100", "microsecond", "unix", "D.Small"));
    let direct = program("-100", "100", "microsecond", "unix", "D.Small")
        .replace("requires Bounded", "requires $ >= -100 and $ <= 100");
    accepted(&direct);
    rejected(
        &direct.replace("minimum -100;", "minimum -99;"),
        "E_REPRESENTATION_RANGE",
    );
    let fractional = program("1", "1000", "microsecond", "unix", "D.Small").replace(
        "value >= -100 and value <= 100",
        "value > 0.5 and value <= 100",
    );
    accepted(&fractional);
    rejected(
        &fractional.replace("minimum 1;", "minimum 2;"),
        "E_REPRESENTATION_RANGE",
    );
}
#[test]
fn specialized_support_uses_actual_selected_carrier_and_backend_tag() {
    let base = "module D {public primitive Instant {epoch unix;unit microsecond;precision exact;minimum -100;maximum 100} public record Tag {backend_name:Text default \"storage\"}} module F[type T]; specialize module F[D.Instant] {public type Logical=D.Instant public type Carrier=D.Instant public type Backend=D.Tag} create F[D.Instant] as chosen ";
    accepted(&format!(
        "{base} representation_catalogue C {{backend storage {{default representation for D.Instant=chosen}}}}"
    ));
    rejected(
        &format!(
            "{base} representation_catalogue C {{backend wrong {{default representation for D.Instant=chosen}}}}"
        ),
        "E_REPRESENTATION_BACKEND",
    );
}
#[test]
fn distinct_alias_chains_preserve_arbitrary_precision_ranges() {
    let mut source="module D {public primitive Instant {epoch unix;unit microsecond;precision exact;minimum -123456789012345678901234567890;maximum 123456789012345678901234567890} public type A0=Instant ".to_owned();
    for step in 1..=40 {
        source.push_str(&format!("public type A{step}=A{} ", step - 1));
    }
    source.push_str("} representation_catalogue C {backend storage {default representation for D.A40=D.Instant}}");
    let r = accepted(&source);
    assert_eq!(
        r["representation_checks"][0]["logical_range"],
        json!([
            "-12345678901234567890123456789/100000",
            "12345678901234567890123456789/100000"
        ])
    );
}
#[test]
fn overlay_and_copy_project_actual_resource_fields() {
    let base = format!(
        "{} module M {{public record Shape {{id:Text}} public resource R of Shape {{identity(id) supplied}}}} create M as app world Root {{public shared inherit app}} create Root as W deployment P {{world W store main=backend(\"storage\",\"test\") authority main for app.R ",
        program("-1000", "1000", "microsecond", "unix", "D.Instant")
    );
    accepted(&format!(
        "{base} on main {{represent primitive D.Instant using D.Physical}} replica Copy of app.R on main {{source main;fields id}}}}"
    ));
    rejected(
        &format!("{base} replica Copy of app.R on main {{source main;fields missing}}}}"),
        "E_MEMBER",
    );
    accepted(&format!(
        "{base} replica Copy of app.R on main {{source main;fields all;order authority_epoch,revision}}}}"
    ));
    rejected(
        &format!("{base} replica Copy of app.R on main {{source main;fields all,id}}}}"),
        "E_MEMBER",
    );
    rejected(
        &format!("{base} on app {{represent primitive D.Instant using D.Physical}}}}"),
        "E_REPRESENTATION_STORE",
    );
    rejected(
        &format!("{base} }}").replace("authority main for", "authority app for"),
        "E_CONFIGURATION_KIND",
    );
}
fn counted(step: &str, depth: usize) -> String {
    format!(
        "module D {{public primitive Instant {{epoch unix;unit microsecond;precision exact;minimum -1000;maximum 1000}} public primitive Physical {{epoch unix;unit microsecond;precision exact;minimum -1000;maximum 1000}}}} module C[value N:Integer]; specialize module C[0] {{public type T=D.Instant}} specialize[value N:Integer] module C[N] {{public type T={step}}} representation_catalogue Catalogue {{backend storage {{default representation for C[{depth}].T=D.Physical}}}}"
    )
}
#[test]
fn domain_chains_distinguish_actual_instances_from_cyclic_declarations() {
    for depth in [2, 5, 30, 32] {
        let result = report(&counted("C[N-1].T", depth));
        assert_eq!(result["diagnostics"], json!([]), "{result}");
        assert_eq!(result["passed"], true, "{result}");
        // The actual unbound candidate body remains pending in the reference,
        // although this concrete mapping's numeric domain is admitted.
        assert_eq!(result["complete"], false, "{result}");
        assert!(
            !result["dependent_obligations"]
                .as_array()
                .unwrap()
                .is_empty(),
            "{result}"
        );
        assert_eq!(
            result["representation_checks"].as_array().unwrap().len(),
            1,
            "{result}"
        );
    }
    rejected(&counted("C[N].T", 2), "E_REPRESENTATION_DOMAIN");
    rejected(&counted("C[N-1].T", 33), "E_REPRESENTATION_DOMAIN");
}
#[test]
fn representation_reports_match_live_reference_when_supplied() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let Ok(python) = std::env::var("GARNS_REFERENCE_PYTHON") else {
        return;
    };
    let member = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let script = r#"
import json,sys
from pathlib import Path
from garns import parser as syntax
from garns.frontend.resolver import Resolver
source=sys.stdin.read();p=Path('/virtual/main.garns')
d=syntax.tree_document(syntax.parse_text(source,syntax.make_parser()),source,str(p))
r=Resolver({p:d}).run()
print(json.dumps({'passed':r['passed'],'complete':r['complete'],'codes':sorted(d['code'] for d in r['diagnostics']),'representation_checks':r['representation_checks']}))
"#;
    let sources = [
        "module D {public primitive Instant {epoch unix;unit microsecond;precision exact;minimum -10;maximum 10} public format F:Instant {}} representation_catalogue C {backend storage {default representation for D.F=D.Instant}}".to_owned(),
        "module M {format F:Missing {}}".to_owned(),
        "module M {format F:Text {canonical Missing}}".to_owned(),
        "module M {format F:Text {canonical Text}}".to_owned(),
        "module M[type T] {format F:T {}}".to_owned(),
        "module D {} module M {format F:D {}}".to_owned(),
        counted("C[N-1].T",2),
        counted("C[N-1].T",32),
        counted("C[N-1].T",33),
        counted("C[N].T",2),
        "module D {public primitive Instant {epoch unix;unit microsecond;precision exact;minimum -1000;maximum 1000} public type Alias=Instant} representation_catalogue C {backend storage {default representation for D.Alias=D.Instant}}".to_owned(),
        program("-1000", "1000", "microsecond", "unix", "D.Instant"),
        program("-999", "1000", "microsecond", "unix", "D.Instant"),
        program("-1000", "1000", "millisecond", "unix", "D.Instant"),
        program("-1000", "1000", "microsecond", "other", "D.Instant"),
        program("-100", "100", "microsecond", "unix", "D.Small"),
        program("-1000", "1000", "microsecond", "unix", "Text"),
        program("-100", "100", "microsecond", "unix", "D.Small")
            .replace("requires Bounded", "requires $ >= -100 and $ <= 100"),
        program("1", "1000", "microsecond", "unix", "D.Small").replace(
            "value >= -100 and value <= 100",
            "value > 0.5 and value <= 100",
        ),
    ];
    for source in sources {
        let native = report(&source);
        let mut process = Command::new(&python)
            .args(["-c", script])
            .current_dir(member)
            .env("PYTHONPATH", member)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        process
            .stdin
            .take()
            .unwrap()
            .write_all(source.as_bytes())
            .unwrap();
        let output = process.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let reference: Value = serde_json::from_slice(&output.stdout).unwrap();
        let mut codes = native["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["code"].clone())
            .collect::<Vec<_>>();
        codes.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        assert_eq!(
            json!({"passed":native["passed"],"complete":native["complete"],"codes":codes,"representation_checks":native["representation_checks"]}),
            reference,
            "source={source}"
        );
    }
}
#[test]
fn numeric_domain_revisit_and_cycle_errors_are_domain_specific() {
    rejected(&counted("C[N].T", 2), "E_REPRESENTATION_DOMAIN");
    rejected(&counted("C[N-1].T", 33), "E_REPRESENTATION_DOMAIN");
}
#[test]
fn negative_fraction_rounding_singletons_and_unproved_facts_stay_exact() {
    let fractional = program("0", "1000", "microsecond", "unix", "D.Small").replace(
        "value >= -100 and value <= 100",
        "value > -0.5 and value <= 100",
    );
    accepted(&fractional);
    rejected(
        &fractional.replace("minimum 0;", "minimum 1;"),
        "E_REPRESENTATION_RANGE",
    );
    let singleton = program("-1000", "1000", "millisecond", "unix", "D.Instant").replacen(
        "minimum -1000;maximum 1000",
        "minimum 0;maximum 0",
        1,
    );
    accepted(&singleton);
    rejected(
        &program("-1000", "1000", "microsecond", "unix", "D.Instant")
            .replace("precision exact", "precision approximate"),
        "E_UNPROVEN_DOMAIN",
    );
    rejected(
        &program("-1000", "1000", "microsecond", "unix", "D.Instant").replacen(
            "minimum -1000",
            "minimum 0.5",
            1,
        ),
        "E_UNPROVEN_DOMAIN",
    );
    rejected(
        &program("-1000", "1000", "microsecond", "unix", "D.Instant").replacen(
            "minimum -1000;maximum 1000",
            "minimum 2;maximum 1",
            1,
        ),
        "E_REPRESENTATION_DOMAIN",
    );
}
#[test]
fn formats_keep_actual_carriers_and_check_only_reference_bearing_properties() {
    let source = "module D {public primitive Instant {epoch unix;unit microsecond;precision exact;minimum -10;maximum 10} public format F:Instant {}} representation_catalogue C {backend storage {default representation for D.F=D.Instant}}";
    let result = accepted(source);
    assert_eq!(
        result["representation_checks"][0]["logical"],
        "/virtual/main.garns:111:format:F"
    );
    assert_eq!(
        result["representation_checks"][0]["codec_laws_proved"],
        false
    );
    accepted(
        "module M {format F:Text {unique_text_keys;preserve_unknown;missing_distinct_from_null;canonical Text;max_depth 16;max_bytes 1024;max_number_digits 40;max_abs_exponent 500;operations compare,encode}}",
    );
    accepted("module M[type T] {format F:T {}}");
    accepted("module D {} module M {format F:D {}}");
    rejected("module M {format F:Missing {}}", "E_NAME");
    rejected("module M {format F:Text {canonical Missing}}", "E_NAME");
}
#[test]
fn format_nominal_fields_use_the_checked_carrier() {
    accepted("module M {format F:Text {} record R {value:F}} create M as m");
}
