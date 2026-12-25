//! Ordered operation writes are checked against both abstract and selected owners.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn verify(source: &str, code: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(false, 128).unwrap(),
        docs.check(true, 128).unwrap(),
        docs.analyze("main.garns", 128).unwrap(),
    ] {
        let errors = report["diagnostics"].as_array().unwrap();
        if let Some(code) = code {
            assert!(
                errors.iter().any(|e| e["code"] == code),
                "{source}: {errors:?}"
            );
        } else {
            assert_eq!(report["passed"], true, "{source}: {errors:?}");
            assert!(errors.is_empty(), "{source}: {errors:?}");
        }
    }
}

const PATCH: &str = r#"
    module Ledger {
        public record Balance { id: Text spent: Integer }
        public resource Balances of Balance {identity(id) supplied}
    }
    module Client[component L: Ledger] {
        public record Entry { id: Text account: identity[L.Balances] cost: Integer }
        public resource Entries of Entry { identity(id) supplied }
        public operation post(entry: identity[Entries]) {
            effects { set entry.account {spent = entry.account.spent + entry.cost} }
        }
    }
    world W { public create Ledger as ledger public create Client[ledger] as client }
    create W as w build mainBuild {world w}
"#;

#[test]
fn patch_identity_field() {
    verify(PATCH, None);
    for (original, replacement, code) in [
        (
            "identity[L.Balances]",
            "identity[L.Balances] optional",
            "E_TYPE",
        ),
        ("spent =", "missing =", "E_MEMBER"),
        ("entry.cost", "entry.id", "E_TYPE"),
        ("set entry.account", "set entry.cost", "E_TYPE"),
        ("set entry.account", "set entry.unknown", "E_MEMBER"),
        (
            "identity[L.Balances]",
            "optional[identity[L.Balances]]",
            "E_TYPE",
        ),
    ] {
        verify(&PATCH.replace(original, replacement), Some(code));
    }
}

fn app(effects: &str) -> String {
    format!(
        r#"world W {{
        public record Item {{ id: Text }}
        public resource Items of Item {{identity(id) supplied}}
        public resource Others of Item {{identity(id) supplied}}
        public keyless resource Copies of Item {{}}
        public record Entry {{ id: Text item: identity[Items] }}
        public resource Entries of Entry {{identity(id) supplied}}
        public operation post(label: Text) {{
            effects {{ {effects} }}
        }}
    }} create W as w build mainBuild {{world w}}"#
    )
}

const BIND: &str = "let chosen = new Items {id = label}";
const USE: &str = "new Entries {id = label, item = chosen}";

#[test]
fn construction_identity() {
    verify(&app(&format!("{BIND} {USE}")), None);
    verify(
        &app(&format!(
            "if true {{ {BIND} {USE} }} else {{ {BIND} {USE} }}"
        )),
        None,
    );
    verify(&app(&format!("{BIND} if true {{ {USE} }}")), None);
}

#[test]
fn lexical_scope() {
    for (body, code) in [
        (format!("{USE} {BIND}"), "E_NAME"),
        (format!("{BIND} {BIND}"), "E_DUPLICATE"),
        (format!("if true {{ {BIND} }} {USE}"), "E_NAME"),
        (format!("if true {{ {BIND} }} else {{ {USE} }}"), "E_NAME"),
        (BIND.replace("chosen", "Entries"), "E_DUPLICATE"),
        (format!("{BIND} if true {{ {BIND} }}"), "E_DUPLICATE"),
        (BIND.replace("chosen", "label"), "E_DUPLICATE"),
        (BIND.replace("label", "chosen"), "E_NAME"),
        (BIND.replace("Items", "Copies"), "E_TYPE"),
        (BIND.replace("Items", "Item"), "E_TYPE"),
        (format!("{BIND} {USE}").replace("Items", "Others"), "E_TYPE"),
    ] {
        verify(&app(&body), Some(code));
    }
}
