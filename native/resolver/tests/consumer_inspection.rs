//! Direct declaration and instance assertions formerly available only through
//! the Python collector, module creation and freezing helpers.
use garns_engine::db::Db;
use garns_kernel::{Term, TermId};
use garns_resolver::{
    cst::after_token,
    declarations::{
        Core,
        kinds::{Kind, Visibility},
        model::ScopeRole,
    },
};
use garns_syntax::Parser;

#[test]
fn forward_references_keep_their_declaration_scope_and_origin() {
    let parser = Parser::embedded().unwrap();
    let source = "export module Outer[public type T] {\n module Inner {record Row {id:T} create Later as child}\n module Later {}\n}";
    let docs = vec![("/nested.garns".into(), parser.parse(source).ok().unwrap().0)];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    assert!(core.diagnostics().is_empty());
    let file = core.file_scopes().next().unwrap().1;
    let outer = core.lookup("Outer", file).unwrap();
    let scope = core.symbol(outer).members().unwrap();
    let inner = core.lookup("Inner", scope).unwrap();
    let members = core.symbol(inner).members().unwrap();
    assert_eq!(core.scope(scope).role, ScopeRole::Owned(outer));
    assert_eq!(core.symbol(inner).scope, scope);
    let formal = core.symbol(outer).formals[0];
    assert_eq!(core.symbol(formal).visibility, Visibility::Public);
    assert_eq!(core.lookup("T", members), Some(formal));
    let later = core.names(scope).get("Later").unwrap();
    assert_eq!(core.lookup("Later", members), Some(later));
    let modules: Vec<_> = core
        .declared()
        .iter()
        .copied()
        .filter(|id| core.symbol(*id).scope == scope && core.symbol(*id).kind() == Kind::Module)
        .collect();
    assert_eq!(modules, [inner, later]);
    assert_eq!(core.note(inner).column, 2);
    let row = core.lookup("Row", members).unwrap();
    let field = core
        .lookup("id", core.symbol(row).members().unwrap())
        .unwrap();
    assert_eq!(core.note(field).line, 2);
    assert_eq!(core.lookup("T", core.symbol(field).scope), Some(formal));
    assert_eq!(
        core.symbol(core.lookup("child", members).unwrap()).kind(),
        Kind::Instance
    );
}

#[test]
fn duplicate_reports_both_origins_and_keeps_following_declarations() {
    let parser = Parser::embedded().unwrap();
    let docs = vec![(
        "/duplicate.garns".into(),
        parser
            .parse("module A {}\nmodule A {}\nmodule B {}")
            .ok()
            .unwrap()
            .0,
    )];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    let error = &core.diagnostics()[0];
    assert_eq!((error.line, error.related[0].line), (2, 1));
    let file = core.file_scopes().next().unwrap().1;
    assert_eq!(
        core.symbol(core.lookup("B", file).unwrap()).kind(),
        Kind::Module
    );
}

fn with_roots(source: &str, check: impl FnOnce(&Db<'_>, &dyn Fn(&str) -> TermId) + Send) {
    garns_resolver::stack::run(1024, || {
        let parser = Parser::embedded().unwrap();
        let docs = vec![(
            "/instance.garns".into(),
            parser.parse(source).ok().unwrap().0,
        )];
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        assert!(core.diagnostics().is_empty());
        let file = core.file_scopes().next().unwrap().1;
        let scope = core
            .symbol(core.lookup("Inspect", file).unwrap())
            .members()
            .unwrap();
        let db = Db::library(core, 128).unwrap();
        assert!(db.validate_headers().is_empty());
        check(&db, &|name| {
            let symbol = db.symbol(db.core.lookup(name, scope).unwrap());
            let value = after_token(symbol.origin.node().unwrap(), "=").unwrap();
            db.unalias(
                db.resolve(db.site(value, symbol.members().unwrap()))
                    .unwrap(),
            )
        });
    })
    .unwrap();
}

#[test]
fn equal_arguments_do_not_merge_children_or_their_creation_paths() {
    with_roots(
        "module A[type T] {record Row {id:T}}
        module B[type T] {public create A[T] as left public create A[T] as right}
        export create B[Text] as east export create B[Text] as west
        module Inspect {type EL=east.left type ER=east.right type WL=west.left type WR=west.right}",
        |db, get| {
            let mut seen = std::collections::HashSet::new();
            for (name, parent, child) in [
                ("EL", "east", "left"),
                ("ER", "east", "right"),
                ("WL", "west", "left"),
                ("WR", "west", "right"),
            ] {
                let t = get(name);
                assert_eq!(t, get(name));
                let Term::Component { instance, .. } = db.node(t) else {
                    panic!("missing component")
                };
                assert!(seen.insert(instance));
                let store = db.store();
                let path: Vec<_> = store
                    .creation_sites(store.instance_key(instance).creation)
                    .map(|s| db.symbol(s).name.as_str())
                    .collect();
                assert_eq!(path, [child, parent]);
            }
            assert_eq!(db.store().instance_count(), 6);
        },
    );
}

#[test]
fn captures_defaults_and_selected_bodies_preserve_concrete_fields() {
    with_roots("module B[type T] {type X=T module C {module A {public record Row {id:X}} public create A as a} public create C as c}
        create B[Text] as text create B[Integer] as integer
        module D[type T,type U=T] {public record Row {id:U}} create D[Text] as app
        module Box[type T] {public record Plain {id:T}}
        specialize[type U] module Box[list[U]] {public record Many {id:U}}
        specialize module Box[Text] {public record Exact {id:Text}}
        create Box[Text] as one create Box[list[Integer]] as many
        module Inspect {type A=text.c.a.Row type BRow=integer.c.a.Row type Default=app.Row type Full=one.Exact type Partial=many.Many}",
        |db,get|{
            for (name,kind) in [("A","Text"),("BRow","Integer"),("Default","Text"),("Full","Text"),("Partial","Integer")]{
                let Term::Bound{symbol,environment,..}=db.node(get(name)) else{panic!("{name}")};
                let field=db.symbol(db.core.lookup("id",db.symbol(symbol).members().unwrap()).unwrap());
                let ty=field.declaration().unwrap().declared_type.unwrap();
                let term=db.unalias(db.resolve_in(db.site(ty,field.scope),environment).unwrap());
                let mut term = term;
                while let Term::Declared {target,transparent:true,..}=db.node(term){term=db.unalias(target);}
                let Term::Nominal{symbol,..}=db.node(term) else{panic!("{name} {:?}",db.node(term))};
                assert_eq!(db.symbol(symbol).name,kind);
            }
        });
}

// The application report erases these two families. Check the selected
// declaration before unaliasing even when multiple bodies return Integer.
#[test]
fn guarded_alias_and_value_selection_preserves_exact_origin() {
    let parser = Parser::embedded().unwrap();
    for kind in ["alias", "value"] {
        let primary = format!("public {kind} F[type T,value N:Integer]");
        let check = |guard: &str, specials: &str, actual: &str, marker: &str| {
            let source = format!(
                "module M {{{primary} {guard} =T; {specials} public alias Chosen=F[{actual}];}} export create M as selected"
            );
            let docs = vec![("/test.garns".into(), parser.parse(&source).ok().unwrap().0)];
            let mut core = Core::new(&parser, &docs).unwrap();
            core.link_all();
            let db = Db::library(core, 128).unwrap();
            assert!(db.validate_headers().is_empty());
            let file = db.core.file_scopes().next().unwrap().1;
            let module = db
                .symbol(db.core.lookup("M", file).unwrap())
                .members()
                .unwrap();
            let alias = db.symbol(db.core.lookup("Chosen", module).unwrap());
            let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
            let term = db.resolve(db.site(rhs, alias.members().unwrap())).unwrap();
            let reference = match db.node(term) {
                Term::Alias { reference, .. } | Term::Declared { reference, .. } => reference,
                _ => term,
            };
            let selected = db
                .selected(reference)
                .unwrap_or_else(|| panic!("{source}: {:?}", db.node(term)));
            let column = db.core.note(selected).column;
            assert_eq!(column, source.find(marker).unwrap() + 1, "{source}");
        };
        let full = format!("specialize {kind} F[Text,1] requires evaluate(true) =Integer;");
        let partial = format!(
            "specialize[type U,value K:Integer] {kind} F[list[U],K] requires evaluate(K > 0) =Integer;"
        );
        let head = format!("{kind} F[type");
        for (actual, marker) in [
            ("Integer,1", &head),
            ("Text,1", &full),
            ("list[Integer],1", &partial),
        ] {
            check(
                "requires evaluate(N > 0)",
                &format!("{full} {partial}"),
                actual,
                marker,
            );
        }
        let pos = format!(
            "specialize[type U,value K:Integer] {kind} F[U,K] requires evaluate(K > 0) =Integer;"
        );
        let neg = format!(
            "specialize[type V,value L:Integer] {kind} F[V,L] requires evaluate(L < 0) =Integer;"
        );
        for order in [format!("{pos} {neg}"), format!("{neg} {pos}")] {
            for (actual, marker) in [
                ("Integer,1", &pos),
                ("Integer,-1", &neg),
                ("Integer,0", &head),
            ] {
                check("", &order, actual, marker);
            }
        }
    }
}
