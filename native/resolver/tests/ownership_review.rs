//! Ownership is checked on the same concrete receiver before graph publication.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

const DATA: &str = "module Data {public record Row {id:Text} public resource Items of Row {identity(id) supplied}}";

fn verify(body: &str, valid: bool) {
    let parser = Parser::embedded().unwrap();
    let source = format!("{DATA} {body} create W as root build mainBuild {{world root}}");
    let files = [("a".to_owned(), source.clone())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(true, 128).unwrap(),
        docs.analyze("a", 128).unwrap(),
    ] {
        let codes: Vec<_> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["code"].as_str().unwrap())
            .collect();
        assert_eq!(
            codes,
            (!valid)
                .then_some("E_OWNER_REQUIRED")
                .into_iter()
                .collect::<Vec<_>>(),
            "{source} {}",
            report["mode"]
        );
    }
    if valid {
        docs.checked_graph("a", 128)
            .unwrap_or_else(|err| panic!("{source}: {err:?}"));
    } else {
        assert!(docs.checked_graph("a", 128).is_err());
    }
}

#[test]
fn parameter_types_and_inherited_types() {
    for decl in [
        "world W {public query q(x:identity[Data.Items]) {select {x.id}}}",
        "world W {public predicate check(x:identity[Data.Items])=true}",
        "module U {public type K=identity[Data.Items]} world W inherits U {}",
    ] {
        verify(decl, false);
        verify(
            &format!("create Data as d {}", decl.replace("Data.Items", "d.Items")),
            true,
        );
    }
}

#[test]
fn file_alias_cannot_launder_world_access() {
    let parser = Parser::embedded().unwrap();
    for aliases in [
        "alias root.Id as Forward",
        "alias root.Id as Mid alias Mid as Forward",
    ] {
        let source = format!(
            "world W {{public type Id=Text}} create W as root {aliases} module D {{public type K=Forward}} create D as d"
        );
        let files = [("a".to_owned(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let report = docs.check(false, 128).unwrap();
        assert_eq!(
            report["diagnostics"][0]["code"], "E_WORLD_DEPENDENCY",
            "{report}"
        );
    }
}

#[test]
fn inspection_and_authored_paths_do_not_share_permission() {
    use garns_engine::db::Db;
    use garns_kernel::FaultKind;
    use garns_resolver::{cst::after_token, declarations::Core};
    let parser = Parser::embedded().unwrap();
    let source = "world W {public type Id=Text} create W as root module D {type K=root.Id}";
    let docs = vec![("a".to_owned(), parser.parse(source).ok().unwrap().0)];
    for inspect_first in [true, false] {
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        let db = Db::library(core, 128).unwrap();
        let scope = db.core.file_scopes().next().unwrap().1;
        let module = db.symbol(db.core.lookup("D", scope).unwrap());
        let alias = db.symbol(db.core.lookup("K", module.members().unwrap()).unwrap());
        let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
        let site = db.site(rhs, alias.members().unwrap());
        for inspect in [inspect_first, !inspect_first, inspect_first] {
            if inspect {
                db.resolve(site).unwrap();
            } else {
                assert_eq!(
                    db.resolve_in(site, db.empty()).unwrap_err().0,
                    FaultKind::WorldDependency
                );
            }
        }
    }
}
