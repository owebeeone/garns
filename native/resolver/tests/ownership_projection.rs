//! Typed resource declarations and symbolic inverse reads.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn check(source: &str, error: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let docs = ApplicationDocuments::parse(&parser, &[("main".into(), source.into())]).unwrap();
    let report = docs.check(true, 128).unwrap();
    let diagnostics = report["diagnostics"].as_array().unwrap();
    if let Some(code) = error {
        assert!(
            diagnostics.iter().any(|d| d["code"] == code),
            "{diagnostics:?}"
        );
    } else {
        assert_eq!(report["exit_code"], 0, "{report}");
    }
}

#[test]
fn external_keys_resolve_even_without_a_signature() {
    for (ty, code) in [
        ("Name", None),
        ("Missing", Some("E_NAME")),
        ("Row", Some("E_TYPE")),
    ] {
        check(
            &format!(
                "module M {{public type Name=Text public record Row {{}} public extern resource R {{identity {ty}}}}}"
            ),
            code,
        );
    }
}

const PAIR: &str = "
module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}
module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}
module Pair {
 public create ParentData as parents
 public create ChildData[parents] as children
}
module Consumer[component D:Pair.Surface] {
 query read(p:identity[D.parents.Parents]) {select {p.children}}
}
create Pair as first create Pair as second
create Consumer[first] as firstReader create Consumer[second] as secondReader";

#[test]
fn generic_inverse_uses_only_the_declared_component_surface() {
    check(PAIR, None);
    check(&PAIR.replace("p.children", "p.id"), None);
    check(&PAIR.replace("p.children", "p.absent"), Some("E_MEMBER"));
    check(&PAIR.replace("p.children", "q.children"), Some("E_NAME"));
    check(
        &PAIR.replace(
            "public create ChildData[parents] as children",
            "public create ChildData[parents] as children public create ChildData[parents] as more",
        ),
        Some("E_INVERSE_AMBIGUOUS"),
    );
    check(
        &PAIR.replace(
            "public create ChildData[parents] as children",
            "public create ParentData as other public create ChildData[other] as children",
        ),
        Some("E_MEMBER"),
    );
}

#[test]
fn transparent_aliases_preserve_the_external_identity_category() {
    let parser = Parser::embedded().unwrap();
    for (ty, accepted) in [("Row", false), ("Text", true)] {
        let source = format!("module M {{public record Row {{x:Text}} public type A={ty} public type B=A public extern resource R {{identity B}} public query read() {{select {{R}}}}}}
            world W {{public create M as m}} create W as w build mainBuild {{world w}}");
        let docs = ApplicationDocuments::parse(&parser, &[("main".into(), source)]).unwrap();
        for report in [
            docs.check(true, 128).unwrap(),
            docs.analyze("main", 128).unwrap(),
        ] {
            if accepted {
                assert_eq!(report["exit_code"], 0, "{report}");
            } else {
                assert_eq!(report["diagnostics"][0]["code"], "E_TYPE", "{report}");
            }
        }
    }
}
