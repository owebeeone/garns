//! Inspect bound declarations in their original scopes, including private members.
use garns_engine::db::Db;
use garns_kernel::{EnvironmentId, FaultKind, Term, TermId};
use garns_resolver::cst::after_token;
use garns_resolver::declarations::{
    Core,
    kinds::{Kind, Visibility},
    model::{ScopeId, ScopeRole, SymbolId},
};
use garns_syntax::Parser;
use std::{fs, path::Path};

fn inspect(files: Vec<(&str, String)>, probe: &str, check: impl FnOnce(&Db<'_>, ScopeId) + Send) {
    garns_resolver::stack::run(8192, || {
        let parser = Parser::embedded().unwrap();
        let documents = files
            .into_iter()
            .chain([("probe.garns", probe.to_owned())])
            .map(|(name, text)| {
                (
                    format!("/p/{name}"),
                    parser
                        .parse(&text)
                        .unwrap_or_else(|_| panic!("invalid {name}"))
                        .0,
                )
            })
            .collect::<Vec<_>>();
        let mut core = Core::new(&parser, &documents).unwrap();
        core.link_all();
        assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
        let scope = core
            .file_scopes()
            .find(|(path, _)| *path == "/p/probe.garns")
            .unwrap()
            .1;
        let db = Db::library(core, 4096).unwrap();
        assert!(db.validate_headers().is_empty());
        check(
            &db,
            db.symbol(db.core.lookup("Probe", scope).unwrap())
                .members()
                .unwrap(),
        );
    })
    .unwrap();
}

fn root(db: &Db<'_>, scope: ScopeId, name: &str) -> TermId {
    let alias = db.symbol(db.core.lookup(name, scope).unwrap());
    let at = after_token(alias.origin.node().unwrap(), "=").unwrap();
    db.resolve(db.site(at, alias.members().unwrap())).unwrap()
}

fn member(db: &Db<'_>, receiver: TermId, scope: ScopeId, name: &str) -> TermId {
    let ScopeRole::Owned(owner) = db.core.scope(scope).role else {
        panic!("expected module scope")
    };
    let at = db.symbol(owner).origin.node().unwrap();
    db.member_in(receiver, db.site(at, scope), db.empty(), name)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

fn binding(db: &Db<'_>, term: TermId) -> (SymbolId, EnvironmentId) {
    match db.node(db.unalias(term)) {
        Term::Bound {
            symbol,
            environment,
            ..
        } => (symbol, environment),
        Term::Nominal { symbol, .. } => (symbol, db.empty()),
        other => panic!("expected declaration: {other:?}"),
    }
}

fn value_type(db: &Db<'_>, term: TermId) -> TermId {
    let (id, env) = binding(db, term);
    let symbol = db.symbol(id);
    let ty = symbol.declaration().unwrap().declared_type.unwrap();
    db.unalias(db.resolve_in(db.site(ty, symbol.scope), env).unwrap())
}

#[test]
fn provider_captures_enclosing_bindings() {
    let contract =
        include_str!("../../../examples/public-applications/openedx/field-contracts.garns");
    let probe = r#"
        import "field-contracts.garns" as fields
        create fields.DjangoFieldContract[Text, Integer] as words
        create fields.DjangoFieldContract[Integer, Text] as numbers
        module Probe {
            type Words = words
            type Numbers = numbers
        }
    "#;
    let swapped = probe
        .replace("Text, Integer", "Integer, Text")
        .replace("Integer, Text] as numbers", "Text, Integer] as numbers");
    for (source, reversed) in [(probe, false), (swapped.as_str(), true)] {
        inspect(
            vec![("field-contracts.garns", contract.into())],
            source,
            move |db, scope| {
                for (name, native, stored) in
                    [("Words", "Text", "Integer"), ("Numbers", "Integer", "Text")]
                {
                    let provider = member(db, root(db, scope, name), scope, "provider");
                    let hooks = value_type(db, provider);
                    for (method, input, output) in [
                        ("get_db_prep_value", native, stored),
                        ("from_db_value", stored, native),
                    ] {
                        let function = member(db, hooks, scope, method);
                        let (id, env) = binding(db, function);
                        let symbol = db.symbol(id);
                        let parameters = db
                            .g()
                            .first(symbol.origin.node().unwrap(), "parameters")
                            .unwrap();
                        let parameter = db.g().named(parameters, "parameter").nth(1).unwrap();
                        let ty = after_token(parameter, ":").unwrap();
                        let arg = db.resolve_in(db.site(ty, symbol.scope), env).unwrap();
                        let result = value_type(db, function);
                        let actual = (binding(db, arg).0, binding(db, result).0);
                        let expected = (
                            db.core.intrinsic(input).unwrap(),
                            db.core.intrinsic(output).unwrap(),
                        );
                        if reversed {
                            assert_ne!(actual, expected, "{name}.{method}");
                            assert_eq!(actual, (expected.1, expected.0));
                        } else {
                            assert_eq!(actual, expected, "{name}.{method}");
                        }
                    }
                }
            },
        );
    }
}

#[test]
fn selected_audit_subjects() {
    let app =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/public-applications/documenso");
    // Both resolvers classify the unmodified create as public. Also exercise
    // an explicitly private child without changing the application fixture.
    for (wrong_optionality, explicit_private) in [(false, false), (true, false), (false, true)] {
        let mut files = [
            "persisted-audit.garns",
            "persisted-values.garns",
            "persisted-contract-values.garns",
            "persisted-schema.garns",
            "persisted-shapes.garns",
            "main.garns",
        ]
        .map(|name| (name, fs::read_to_string(app.join(name)).unwrap()));
        if explicit_private {
            files[0].1 = files[0].1.replace(
                "create AuditProjection[Tables.V.UserId",
                "private create AuditProjection[Tables.V.UserId",
            );
        }
        if wrong_optionality {
            files[0].1 = files[0]
                .1
                .replace("subject: Subject", "subject: optional Subject")
                .replace("subject: optional Values.", "subject: Values.");
        }
        inspect(
            files.into(),
            r#"
        import "persisted-audit.garns" as audit
        module Probe { type Data = audit.PersistedExample.Data }
    "#,
            move |db, scope| {
                let data = root(db, scope, "Data");

                let Term::Component { instance, .. } = db.node(data) else {
                    panic!("expected selected Data component")
                };
                let key = db.store().instance_key(instance);
                let bundle_scope = db.symbol(key.declaration).members().unwrap();
                let env =
                    db.store()
                        .component_environment(key.environment, key.declaration, instance);
                let alias = db.symbol(
                    db.core
                        .names(bundle_scope)
                        .get("DocumentAuditEvent")
                        .unwrap(),
                );
                // The ordinary type alias evaluator forbids component creation.
                // Reflect on the actual RHS in the selected bundle environment.
                assert_eq!(alias.kind(), Kind::Type);
                assert!(alias.formals.is_empty());
                assert_eq!(alias.visibility, Visibility::Public);
                let at = after_token(alias.origin.node().unwrap(), "=").unwrap();
                let event = db
                    .resolve_in(db.site(at, alias.members().unwrap()), env)
                    .unwrap();
                let action = member(db, event, scope, "action");
                assert_eq!(db.symbol(binding(db, action).0).kind(), Kind::Field);
                let doc = value_type(db, member(db, event, scope, "subject"));

                let user = member(db, data, bundle_scope, "UserAudit");
                let event = member(db, user, bundle_scope, "Event");
                let user_subject = value_type(db, member(db, event, bundle_scope, "subject"));

                let (optional, plain) = if wrong_optionality {
                    (user_subject, doc)
                } else {
                    (doc, user_subject)
                };
                let Term::Application {
                    family, arguments, ..
                } = db.node(optional)
                else {
                    panic!("missing optional")
                };
                let Term::Family { symbol, .. } = db.node(family) else {
                    panic!("missing type family")
                };
                assert_eq!(Some(symbol), db.core.intrinsic("optional"));
                let args = db.store().elements(arguments).collect::<Vec<_>>();
                assert_eq!(args.len(), 1);
                let (document, user) = if wrong_optionality {
                    (plain, args[0])
                } else {
                    (args[0], plain)
                };
                assert_eq!(db.symbol(binding(db, document).0).name, "EnvelopeId");
                assert_eq!(db.symbol(binding(db, user).0).name, "UserId");
                if explicit_private {
                    assert_eq!(
                        db.member_in(data, db.site(at, scope), db.empty(), "UserAudit")
                            .unwrap_err()
                            .0,
                        FaultKind::Visibility
                    );
                }
            },
        );
    }
}
