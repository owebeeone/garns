//! A keyless declaration supplies occurrences, never individual identities.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

const LINKS: &str = "keyless resource Links of Link {}";
fn verify(body: &str, expected: Option<&str>) -> Value {
    let text = format!(
        "world Demo {{
        record Item {{ id:Integer }}
        resource Items of Item {{ identity(id) supplied }}
        record Link {{ label:Text identity item:optional identity[Items] }}
        {body}
    }} create Demo as demo build mainBuild {{world demo}}"
    );
    let files = [("main.garns".to_owned(), text)];
    let parser = Parser::embedded().unwrap();
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let selected = docs.analyze("main.garns", 128).unwrap();
    for report in [&docs.check(true, 128).unwrap(), &selected] {
        let diagnostics = &report["diagnostics"];
        assert_eq!(report["passed"], expected.is_none(), "{body} {diagnostics}");
        if let Some(code) = expected {
            assert!(
                diagnostics
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == code),
                "{body} {diagnostics}"
            );
        }
    }
    selected
}

#[test]
fn declared_rows_support_scans_and_correlated_reads_without_keys() {
    let report = verify(
        &format!(
            "{LINKS}
      query tags() {{from Links as l show label=l.label}}
      query tagged() {{from Items as i where exists Links l where l.item == i}}"
        ),
        None,
    );
    let links = report["relation_checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["relation"]["name"] == "Links")
        .unwrap();
    assert_eq!(links["keys"], serde_json::json!([]));
    for name in ["tags", "tagged"] {
        assert!(
            report["reference_edges"]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["origin"]["name"] == name && e["target"]["name"] == "Links")
        );
    }
}

#[test]
fn keys_and_missing_or_scalar_rows_are_rejected() {
    for suffix in [
        "{}",
        "of Integer {}",
        "of Link {identity(label) natural}",
        "of Link {identity Text}",
        "of Link {unique(label)}",
    ] {
        verify(&format!("keyless resource Links {suffix}"), Some("E_TYPE"));
    }
}

#[test]
fn no_occurrence_identity_or_unique_right_proof() {
    for (body, code) in [
        ("query invalid() {from Links as l where l == l}", "E_TYPE"),
        ("record Other {identity edge: Links}", "E_TYPE"),
        ("record Other {edge:identity[Links]}", "E_CONSTRAINT"),
        (
            "record Other {edge:optional identity[Links]}",
            "E_CONSTRAINT",
        ),
        (
            "record Other {edge:identity[Items] inverse linked} keyless resource Edges of Other {}",
            "E_INVERSE_ROLE",
        ),
        (
            "query invalid() {from Links as a join Links as b on a.label == b.label}",
            "E_COLLECTION_JOIN",
        ),
    ] {
        verify(&format!("{LINKS} {body}"), Some(code));
    }
}

#[test]
fn appends_preserve_duplicate_occurrences_and_check_fields() {
    verify(
        &format!(
            r#"{LINKS} operation add() {{effects {{new Links {{label="a"}} new Links {{label="a"}}}}}}"#
        ),
        None,
    );
    for (fields, code) in [
        ("item=null", "E_MEMBER"),
        ("label=1", "E_CONSTANT_OPERAND_TYPE"),
        ("label=\"a\", extra=1", "E_MEMBER"),
        ("label=\"a\", label=\"a\"", "E_DUPLICATE"),
    ] {
        verify(
            &format!("{LINKS} operation add() {{effects {{new Links {{{fields}}}}}}}"),
            Some(code),
        );
    }
}

#[test]
fn only_explicit_boolean_filters_may_update_or_remove_keyless_rows() {
    for (stmt, error) in [
        ("set Links where row.label == old {label=next}", None),
        ("set Links where row.label {label=next}", Some("E_TYPE")),
        (
            "set Links where row.other == old {label=next}",
            Some("E_MEMBER"),
        ),
        (
            "set Links where row.label == old {other=next}",
            Some("E_MEMBER"),
        ),
        ("set Links {label=next}", Some("E_NAME")),
        (
            "set Links where row.label == old {item=next}",
            Some("E_TYPE"),
        ),
        (
            "set Links where row.label == old {label=next,label=old}",
            Some("E_DUPLICATE"),
        ),
        (
            "remove Links where row.label == old and row.item != null",
            None,
        ),
        ("remove Links", Some("E_TYPE")),
        ("remove Links where row.label == old", None),
        ("remove Links where true", None),
        ("remove Links where row.label", Some("E_TYPE")),
        ("remove Links where row.bad == old", Some("E_MEMBER")),
        (
            "remove Links where true preserving label",
            Some("E_NATIVE_REPORT_UNSUPPORTED"),
        ),
        (
            "remove Items where true",
            Some("E_NATIVE_REPORT_UNSUPPORTED"),
        ),
    ] {
        verify(
            &format!("{LINKS} operation edit(old:Text,next:Text) {{effects {{{stmt}}}}}"),
            error,
        );
    }
}

#[test]
fn relationship_shorthand_checks_the_target_formal_before_selection() {
    let parser = Parser::embedded().unwrap();
    for (constraint, resource, valid) in [
        ("keyless resource", LINKS, false),
        (
            "resource",
            "resource Links of Link {identity(id) supplied}",
            true,
        ),
    ] {
        let text = format!(
            "module F[target X:{constraint}] {{public record Other {{identity edge:X}}}}
             world Demo {{
                 record Link {{id:Integer}}
                 {resource}
                 record Holder {{id:Integer value:F[Links].Other}}
                 resource Holders of Holder {{identity(id) supplied}}
                 query links() {{select {{Links}}}}
                 query holders() {{select {{Holders}}}}
             }} create Demo as demo build mainBuild {{world demo}}"
        );
        let files = [("main.garns".to_owned(), text)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for report in [
            docs.check(true, 128).unwrap(),
            docs.analyze("main.garns", 128).unwrap(),
        ] {
            let diagnostics = &report["diagnostics"];
            assert_eq!(
                report["passed"], valid,
                "{constraint} {} {diagnostics}",
                report["mode"]
            );
            if valid {
                assert_eq!(report["exit_code"], 0, "{report}");
            } else {
                assert!(
                    diagnostics
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|d| d["code"] == "E_TYPE"),
                    "{diagnostics}"
                );
            }
        }
    }
}
