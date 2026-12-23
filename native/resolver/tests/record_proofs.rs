//! Proving the kind of a generic type does not bind a concrete component.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn check(text: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), text.to_owned())];
    ApplicationDocuments::parse(&parser, &files)
        .unwrap()
        .check(true, 128)
        .unwrap()
}

#[test]
fn public_intent_carriers_prove_only_compatible_rules() {
    let prefix = "module Values {public intent Code:Text public intent Key:Integer}
        module Data[public module S:Values.Surface] {}
        module Use[component C:Data] {record R {code:C.S.Code k:C.S.Key ";
    for (rule, status) in [
        ("length(code)<=8", 0),
        ("k>=-12 and k<=24", 0),
        ("length(k)<=8", 1),
        ("code>=1", 1),
    ] {
        let report = check(&format!("{prefix}rule:{rule}}}}}"));
        assert_eq!(report["exit_code"], status, "{report}");
    }
    let open = check("module M[module S] {record R {x:S.Code rule:length(x)<=8}}");
    assert_eq!(open["exit_code"], 3);
}

#[test]
fn query_equalities_preserve_pending_siblings_and_provider_identity() {
    let source = "module V {public intent Code:Integer}
        module D {public record Item {id:Integer} public resource Items of Item {identity(id) supplied}}
        module M[module S:V.Surface, component A:D, component B:D, type T] {
          record R {id:Integer key v:S.Code item:identity[A.Items] y:T}
          resource Rows of R {identity(id) supplied}
          query q(other:identity[Rows]) {from Rows as r where TEST show member=r.item}}";
    for (condition, exit) in [
        ("r.v==other.id", 0),
        ("r.v==other.v", 0),
        ("r.y==other.y and r.v==other.v", 3),
        ("r.v==other.id and r.y==other.y", 3),
    ] {
        let r = check(&source.replace("TEST", condition));
        assert_eq!(r["exit_code"], exit, "{r}");
    }
    let mixed = source
        .replace("TEST", "r.item==other.second")
        .replace(" y:T", " second:identity[B.Items] y:T");
    assert_eq!(check(&mixed)["exit_code"], 3);
}
