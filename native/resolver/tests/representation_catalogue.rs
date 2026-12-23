//! Numeric mappings can be proved independently of runtime codec laws.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

#[test]
fn catalogue_checks_labels_names_and_unsupported_layouts() {
    let parser = Parser::embedded().unwrap();
    for (body, error) in [
        ("", None),
        ("backend Local {}", None),
        ("backend Local {} backend Remote.Db {}", None),
        ("backend Local[Text] {}", Some("E_STATIC_PATH")),
        (
            "backend Local {} backend Remote {default representation for Text=Missing}",
            Some("E_NAME"),
        ),
        (
            "backend Local {layout Text=Missing()}",
            Some("E_NATIVE_REPORT_UNSUPPORTED"),
        ),
    ] {
        let files = [(
            "main.garns".into(),
            format!("representation_catalogue C {{ {body} }}"),
        )];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let report = docs.check(true, 128).unwrap();
        let diagnostics = report["diagnostics"].as_array().unwrap();
        assert_eq!(report["passed"], error.is_none(), "{body}: {diagnostics:?}");
        assert_eq!(
            diagnostics.len(),
            usize::from(error.is_some()),
            "{body}: {diagnostics:?}"
        );
        if let Some(code) = error {
            assert_eq!(diagnostics[0]["code"], code, "{body}");
        }
    }
}

const BASE:&str="module D {
 public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1e3; maximum 1000}
 public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -100; maximum 100}
 public predicate Bounds(x:Instant)=x > -100.5 and 100.5 > x
 public intent Small:Instant requires Bounds
}";
fn mapped(logical: &str, implementation: &str) -> String {
    format!(
        "representation_catalogue Entries {{backend storage {{default representation for {logical}={implementation}}}}}"
    )
}

fn check(source: &str, expected: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".into(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for strict in [false, true] {
        let r = docs.check(strict, 128).unwrap();
        assert!(r.get("representation_checks").is_none());
        let d = r["diagnostics"].as_array().unwrap();
        assert_eq!(r["passed"], expected.is_none(), "{source} {d:?}");
        assert_eq!(d.len(), usize::from(expected.is_some()), "{source} {d:?}");
        if let Some(code) = expected {
            assert_eq!(d[0]["code"], code, "{source} {d:?}");
        }
    }
}

#[test]
fn bounds_require_an_exact_nonempty_interval() {
    let source = format!("{BASE} {}", mapped("D.Small", "D.Physical"));
    check(&source, None);
    for (from, to, code) in [
        ("minimum -100;", "minimum -99;", "E_REPRESENTATION_RANGE"),
        ("100.5 > x", "-101 > x", "E_REPRESENTATION_DOMAIN"),
        ("and", "or", "E_UNPROVEN_DOMAIN"),
        ("epoch unix;", "epoch other;", "E_REPRESENTATION_EPOCH"),
        (
            "unit microsecond;",
            "unit millisecond;",
            "E_REPRESENTATION_PRECISION",
        ),
        ("minimum -100;", "minimum -99.5;", "E_UNPROVEN_DOMAIN"),
        ("for D.Small", "for Text", "E_UNPROVEN_DOMAIN"),
        ("for D.Small", "for D.Instant", "E_REPRESENTATION_RANGE"),
    ] {
        let modified = source.rsplit_once(from).unwrap();
        check(&format!("{}{to}{}", modified.0, modified.1), Some(code));
    }
    check(
        &source.replace("requires Bounds", "requires $ >= -100 and $ <= 100"),
        None,
    );
    check(
        &source.replace("requires Bounds", "requires $ > 0.5 and $ < 1"),
        Some("E_REPRESENTATION_DOMAIN"),
    );
}

#[test]
fn mapping_resolves_chosen_instance_and_literal_backend() {
    let source = format!(
        "{BASE} module Tags {{ public record Tag {{ backend_name:Text default \"storage\" }} }}
 module Support[type T]; specialize module Support[D.Instant] {{
 public type Logical=D.Instant public type Carrier=D.Instant public type Backend=Tags.Tag }}
 create Support[D.Instant] as chosen {}",
        mapped("D.Instant", "chosen")
    );
    check(&source, None);
    check(
        &source.replace("backend storage", "backend other"),
        Some("E_REPRESENTATION_BACKEND"),
    );
    check(
        &source.replace("Logical=D.Instant", "Logical=D.Physical"),
        Some("E_REPRESENTATION_TYPE"),
    );
    check(
        &source.replace("Carrier=D.Instant", "Carrier=D.Physical"),
        Some("E_REPRESENTATION_RANGE"),
    );
}

#[test]
fn changing_bindings_end_at_the_selected_specialization() {
    let source = format!(
        "{BASE} module C[value N:Integer];
 specialize module C[0] {{public type T = D.Instant}}
 specialize[value N:Integer] module C[N] {{public type T = C[N-1].T}} {}",
        mapped("C[33].T", "D.Instant")
    );
    check(&source, None);
    check(&source.replace("C[N-1]", "C[N]"), Some("E_ALIAS_CYCLE"));
}

#[test]
fn overlay_checks_both_carrier_and_copied_fields() {
    let source=format!("{BASE} module M {{public record Shape {{id:Text}} public resource R of Shape {{identity(id) supplied}}}}
 create M as app world Root {{public shared inherit app}} create Root as W
 deployment P {{world W store main=backend(\"storage\", \"test\") authority main for app.R
 on main {{represent primitive D.Instant using D.Instant}}
 replica Copy of app.R on main {{source main; fields id}}}}");
    check(&source, None);
    check(
        &source.replace("fields id", "fields missing"),
        Some("E_MEMBER"),
    );
    check(
        &source.replace("using D.Instant", "using D.Physical"),
        Some("E_REPRESENTATION_RANGE"),
    );
    check(
        &source.replace("source main", "source app.R"),
        Some("E_REPRESENTATION_STORE"),
    );
}
