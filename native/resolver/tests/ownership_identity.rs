use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn check(source: &str, expected: &[&str]) {
    let parser = Parser::embedded().unwrap();
    let docs = ApplicationDocuments::parse(&parser, &[("main".into(), source.into())]).unwrap();
    let report = docs.check(true, 128).unwrap();
    let diagnostics = &report["diagnostics"];
    let codes: Vec<_> = diagnostics
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, expected, "{source}: {diagnostics}");
    if expected.is_empty() {
        assert_eq!(report["exit_code"], 0, "{source}: {report}");
    }
}

#[test]
fn instance_alias() {
    let source = "module Data {public record S {id:Text} public resource R of S {identity(id) supplied} public type Link=identity[R]} create Data as a create Data as b module Need[type T:a.Link] {} create Need[a.Link] as ok";
    check(source, &[]);
    check(
        &source.replace("Need[a.Link]", "Need[b.Link]"),
        &["E_CONSTRAINT"],
    );
}

#[test]
fn builtin_shadow() {
    let source = "module Data {public record S {id:Text} public resource R of S {identity(id) supplied}} create Data as identity module Uses {public type Ref=identity[identity.R]}";
    check(source, &[]);
}

#[test]
fn role_owner() {
    let source = "module Data {public record S {id:Text; owner:identity[R]} public resource R of S {identity(id) supplied}} module Need[target R:resource,role Owner:R.IdentityRole] {} create Data as a create Data as b create Need[a.R,a.R.owner] as ok";
    check(source, &[]);
    check(&source.replace("a.R.owner", "b.R.owner"), &["E_CONSTRAINT"]);
    check(&source.replace("a.R.owner", "a.R.id"), &["E_CONSTRAINT"]);
}

#[test]
fn governed_cycle() {
    let source = "module Refs[type G] {public type Governed=G} module Contracts[module W:Refs.Surface] {} module Domain[module C:Contracts.Surface] {public record S {id:Text} public resource R of S {identity(id) supplied}} module World {public type Governed=identity[domain.R] create Refs[Governed] as refs create Contracts[refs] as contracts create Domain[contracts] as domain} create World as one create World as two module Need[type T:one.Governed] {} create Need[one.Governed] as good";
    check(source, &[]);
    check(
        &source.replace("Need[one.Governed]", "Need[two.Governed]"),
        &["E_CONSTRAINT"],
    );
}

#[test]
fn universal_role() {
    let source = "module A {public record S {id:Text} public resource R of S {identity(id) supplied} public record Link {target:identity[R] value:Text} public resource L of Link {identity(target) natural}} module Need[role Slot:resource.IdentityRole] {} create Need[A.L.target] as good";
    check(source, &[]);
    check(
        &source.replace("A.L.target", "A.L.value"),
        &["E_CONSTRAINT"],
    );
}

#[test]
fn shared_provider() {
    let source = "module Example {public record Entry {id:Integer label:Text} public resource Entries of Entry {identity(id) supplied}} create Example as Canonical create Example as Stray module Links {public type OwnerId=identity[Stray.Entries] public record Link {id:Integer owner:OwnerId} public resource Links of Link {identity(id) supplied}} module Bundle {public shared inherit Canonical as Owners public create Links as Child} world W {public create Bundle as Data} export create W as Live";
    check(source, &[]);
    check(&source.replace("Stray.Entries", "Canonical.Entries"), &[]);
}

#[test]
fn role_tracks_the_selecting_resource_not_the_carrier_target() {
    let source = "module Data {
        public record S {id:Text; owner:optional[OwnerId]}
        public type OwnerId=identity[Other]
        public resource Other of S {identity(id) supplied}
        public resource First of S {identity(id) supplied}
        public alias Ref=First;
    }
    module Need[target R:resource,role Owner:R.IdentityRole] {}
    create Data as a create Need[a.First,a.Ref.owner] as ok";
    check(source, &[]);
    for bad in ["a.Other.owner", "a.S.owner", "a.First.id"] {
        check(&source.replace("a.Ref.owner", bad), &["E_CONSTRAINT"]);
    }
    check(&source.replace("type OwnerId", "value OwnerId"), &[]);
}

#[test]
fn lexical_families_still_shadow_identity() {
    check(
        "module Data {public type identity[type T]=T public type Label=identity[Text]} create Data as a",
        &[],
    );
}

#[test]
fn unguarded_creations_still_cycle() {
    check(
        "module F[component C] {} create F[b] as a create F[a] as b",
        &["E_INSTANCE_CYCLE"],
    );
}

#[test]
fn identity_role_header_is_proven_but_actual_field_is_still_checked() {
    let parser = Parser::embedded().unwrap();
    for (header, args) in [
        ("role O:resource.IdentityRole", ""),
        ("target T:resource, role O:T.IdentityRole", "a.R,"),
    ] {
        for (field, accepted) in [("owner", true), ("id", false)] {
            let source = format!("module D {{public record S {{id:Text;owner:identity[R]}} public resource R of S {{identity(id) supplied}}}}
                create D as a module Need[{header}] {{}}
                world Root {{public create Need[{args}a.R.{field}] as n}}
                create Root as root build mainBuild {{world root}}");
            let docs = ApplicationDocuments::parse(&parser, &[("main".into(), source)]).unwrap();
            for report in [
                docs.check(true, 128).unwrap(),
                docs.analyze("main", 128).unwrap(),
            ] {
                if accepted {
                    assert_eq!(report["exit_code"], 0, "{header}: {report}");
                } else {
                    assert_eq!(report["diagnostics"][0]["code"], "E_CONSTRAINT", "{report}");
                }
            }
        }
    }
}
