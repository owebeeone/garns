//! Definition paths become resource owners only when a concrete world selects them.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

const RESOURCE: &str =
    "public record Row {id:Text} public resource Items of Row {identity(id) supplied}";

fn verify(source: &str, selected: bool, expected: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let text = if selected {
        format!("{source} build mainBuild {{world root}}")
    } else {
        source.to_owned()
    };
    let files = [("a".to_owned(), text)];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let mut reports = vec![docs.check(false, 128).unwrap()];
    if selected {
        reports.push(docs.analyze("a", 128).unwrap());
    }
    for report in reports {
        let codes: Vec<_> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["code"].as_str().unwrap())
            .collect();
        assert_eq!(
            codes,
            expected.into_iter().collect::<Vec<_>>(),
            "{} {source}: {}",
            report["mode"],
            report["diagnostics"]
        );
    }
}

#[test]
fn uncreated_inner() {
    for (path, expected) in [("outer.Inner", Some("E_OWNER_REQUIRED")), ("inner", None)] {
        verify(&format!("module Outer {{public module Inner {{{RESOURCE}}}}}
            world Root {{create Outer as outer create outer.Inner as inner public type Key=identity[{path}.Items]}}
            create Root as root"), true, expected);
    }
}

#[test]
fn lexical_owner() {
    for (path, expected) in [
        ("Outer.Child", Some("E_OWNER_REQUIRED")),
        ("outer.Child", None),
    ] {
        verify(&format!("module Outer {{{RESOURCE} public module Child {{public type Key=identity[Items]}}}}
            world Root {{create Outer as outer create {path} as child}} create Root as root"), true, expected);
    }
}

#[test]
fn completion_follows_supplied_components() {
    let source = format!(
        "module Catalogue[public type Id] {{{RESOURCE}}}
        module Unsafe {{public type Key=identity[Catalogue[Text].Items]}}
        create Unsafe as unsafe world Root[component Supplied] {{}}"
    );
    verify(&source, false, None);
    verify(
        &format!("{source} create Root[unsafe] as root"),
        true,
        Some("E_OWNER_REQUIRED"),
    );
}

#[test]
fn module_argument_is_not_a_component() {
    verify(&format!("module Catalogue[public type Id] {{{RESOURCE}}}
        module Consumer[module Definition] {{public record Row {{owner:identity[Definition.Items]}}}}
        world Root {{create Consumer[Catalogue[Text]] as consumer}}
        create Root as root"), true, Some("E_OWNER_REQUIRED"));
}

#[test]
fn alias_world_access() {
    let world =
        "world Root {public type Id=Text public predicate valid()=true} create Root as root";
    for bad in [
        "module Wrong {alias root as selected}",
        "module Wrong {alias root.Id as Id}",
        "world Wrong {alias root as selected}",
        "alias root as other module Wrong {alias other.Id as Id}",
    ] {
        verify(&format!("{world} {bad}"), false, Some("E_WORLD_DEPENDENCY"));
    }
    verify(
        &format!("{world} alias root as other build mainBuild {{world other}}"),
        false,
        None,
    );
}

#[test]
fn nested_wrappers_keep_exact_context() {
    let definitions = format!(
        "module Data {{{RESOURCE}}}
        module Links[component D] {{public type Key=optional[list[identity[D.Items]]]}}
        create Data as left create Data as right
        create Links[left] as first create Links[right] as second"
    );
    verify(
        &format!(
            "{definitions} world Root[component A,component B] {{}} create Root[first,second] as root"
        ),
        true,
        None,
    );
    let symbolic = format!(
        "module Data {{{RESOURCE}}} module Unused {{public type Key=identity[Data.Items]}}"
    );
    verify(
        &format!(
            "{symbolic} create Unused as stray world Root {{module Nested {{public type Key=identity[Data.Items]}} }} create Root as root"
        ),
        true,
        None,
    );
    verify(
        &format!(
            "{symbolic} create Unused as stray module Holder[component C] {{}} create Holder[stray] as held world Root[component H] {{}} create Root[held] as root"
        ),
        true,
        Some("E_OWNER_REQUIRED"),
    );
}

#[test]
fn private_definition_projection_does_not_become_selected() {
    let data = format!("module Data {{{RESOURCE}}}");
    verify(
        &format!(
            "{data} world Root {{public type Key=optional[list[identity[Data.Items]]]}} create Root as root"
        ),
        true,
        Some("E_OWNER_REQUIRED"),
    );
    verify(
        &format!(
            "{data} world Root {{create Data as data public type Key=optional[list[identity[data.Items]]]}} create Root as root"
        ),
        true,
        None,
    );
}
