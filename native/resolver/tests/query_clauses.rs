//! Source and join rows share the runtime expression checker with authority.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn verify(body: &str, error: Option<&str>) -> Value {
    let parser = Parser::embedded().unwrap();
    let source = format!(
        "module Helpers {{ requires pure function render(raw:Text):Text }}
        world Demo {{
            record User {{ id: Integer code: Text }}
            resource Users of User {{ identity(id) supplied }}
            record Entry {{ id: Integer owner: identity[Users] label: Text }}
            source Entries of Entry {{ key(id) }}
            requires context actor: identity[Users]
            requires pure function lengthOf(raw:Text):optional Integer
            query find(user:identity[Users]) {{ {body} }}
        }} create Demo as demo build mainBuild {{ world demo }}"
    );
    let files = [("main.garns".to_owned(), source)];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let selected = docs.analyze("main.garns", 128).unwrap();
    for report in [&docs.check(false, 128).unwrap(), &selected] {
        let ds = &report["diagnostics"];
        assert_eq!(report["passed"], error.is_none(), "{body} {ds}");
        if let Some(expected) = error {
            assert!(
                ds.as_array().unwrap().iter().any(|d| d["code"] == expected),
                "{body} {ds}"
            );
        }
    }
    if error.is_none() && body.contains(" join ") {
        let err = docs.checked_graph("main.garns", 128).err().unwrap();
        assert_eq!(err.code(), "E_GRAPH_UNSUPPORTED");
    }
    selected
}

#[test]
fn source_calls_are_typed_and_live() {
    let report = verify(
        "from Entries as e where lengthOf(e.label) == e.id show text=Helpers.render(e.label)",
        None,
    );
    for name in ["lengthOf", "render", "Entries"] {
        assert!(
            report["reference_edges"]
                .as_array()
                .unwrap()
                .iter()
                .any(|edge| { edge["origin"]["name"] == "find" && edge["target"]["name"] == name }),
            "{}",
            report["reference_edges"]
        );
    }
    assert!(
        !report["reference_groups"]
            .to_string()
            .contains("E_REFERENCE_FUNCTION"),
        "{}",
        report["reference_groups"]
    );
    verify(
        "from Entries as e show text=Helpers.render(e.id)",
        Some("E_ARGUMENT_KIND"),
    );
    verify("from Entries as e where lengthOf(e.label)", Some("E_TYPE"));
    verify(
        "from Entries as e show value=lengthOf()",
        Some("E_ARGUMENT_KIND"),
    );
    verify("from Entries as e show value=actor(e.id)", Some("E_TYPE"));
    verify(
        "from Entries as lengthOf show value=lengthOf(lengthOf.label)",
        Some("E_NATIVE_REPORT_UNSUPPORTED"),
    );
    verify(
        "from Entries as e show text=lengthOf(e.missing)",
        Some("E_MEMBER"),
    );
}

#[test]
fn authority_precedes_alias_and_checks_each_condition() {
    verify(
        "authority {user == actor; user.id == 1} from Entries as e where e.owner == user",
        None,
    );
    verify(
        "authority {user == actor; user.id} from Entries as e",
        Some("E_TYPE"),
    );
    verify(
        "authority {e.owner == actor} from Entries as e",
        Some("E_NATIVE_REPORT_UNSUPPORTED"),
    );
}

#[test]
fn join_requires_a_complete_unconditional_right_key() {
    let report = verify(
        "select { from Entries as e join Users as u on e.id == u.id where u.code == e.label show name=u.code }",
        None,
    );
    assert!(
        !report["reference_groups"]
            .to_string()
            .contains("E_REFERENCE_RELATION"),
        "{}",
        report["reference_groups"]
    );
    verify(
        "from Entries as e join Users as u on e.id == u.id show name=e.label, name=u.code",
        Some("E_COLLECTION_PROJECTION"),
    );
    verify(
        "from Entries as e join Users as e on e.id == e.id",
        Some("E_COLLECTION_JOIN"),
    );
    verify(
        "from Entries as e join Users as user on e.id == user.id",
        Some("E_COLLECTION_ALIAS"),
    );
    for condition in [
        "e.label == u.code",
        "e.label == u.id",
        "e.id != u.id",
        "u.id == u.id",
    ] {
        verify(
            &format!("from Entries as e join Users as u on {condition}"),
            Some("E_COLLECTION_JOIN"),
        );
    }
    verify(
        "from Entries as e join Users as u on e.id == u.id show value=u.missing",
        Some("E_MEMBER"),
    );
}

#[test]
fn single_source_labels_are_distinct() {
    verify("from Entries as e show number=e.id, name=e.label", None);
    verify(
        "from Entries as e show name=e.id, name=e.label",
        Some("E_COLLECTION_PROJECTION"),
    );
}
