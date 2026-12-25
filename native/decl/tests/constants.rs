use garns_decl::{
    cst::{after_token, first_text},
    declarations::{
        Core,
        kinds::{Kind, Visibility},
        link_program,
    },
};
use garns_syntax::Parser;

#[test]
fn explicit_public_value_and_signed_literal_shape() {
    let parser = Parser::embedded().unwrap();
    let source = "module const{public intent Percent:Integer\n/// Scale.\npublic const FullScale:Percent=100;public const const:Percent=-1}";
    let text = parser.format_source(source).ok().unwrap().text;
    assert!(
        text.contains("public const FullScale: Percent = 100"),
        "{text}"
    );
    assert!(text.contains("public const const: Percent = -1"), "{text}");
    assert_eq!(parser.format_source(&text).ok().unwrap().text, text);
    let docs = [("test.garns".to_owned(), parser.parse(&text).ok().unwrap().0)];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
    let grammar = core.grammar();
    let values: Vec<_> = core
        .symbols()
        .filter(|(_, s)| s.kind() == Kind::Value)
        .collect();
    assert_eq!(values.len(), 2);
    for (_, symbol) in values {
        assert_eq!(symbol.visibility, Visibility::Public);
        let ty = symbol.declaration().unwrap().declared_type.unwrap();
        assert_eq!(grammar.rule(ty), "type_ref");
        assert_eq!(first_text(ty), Some("Percent"));
        let node = symbol.origin.node().unwrap();
        assert_eq!(grammar.rule(node), "constant_decl");
        let literal = after_token(node, "=").unwrap();
        match symbol.name.as_str() {
            "FullScale" => {
                assert_eq!(grammar.rule(literal), "number");
                assert_eq!(first_text(literal), Some("100"));
            }
            "const" => {
                assert_eq!(grammar.rule(literal), "negate");
                assert_eq!(
                    first_text(grammar.first(literal, "number").unwrap()),
                    Some("1")
                );
            }
            name => panic!("unexpected constant {name}"),
        }
    }
}

#[test]
fn only_typed_module_literals() {
    let parser = Parser::embedded().unwrap();
    for invalid in [
        "public const A: T = 1",
        "world W { public const A: T = 1 }",
        "module M { const A: T = 1 }",
        "module M { private const A: T = 1 }",
        "module M { protected const A: T = 1 }",
        "module M { public override const A: T = 1 }",
        "module M { public const A = 1 }",
        "module M { public const A: T }",
        "module M { public const A: T = x }",
        "module M { public const A: T = 1 + 2 }",
        "module M { public const A: T = - -1 }",
    ] {
        assert!(parser.parse(invalid).is_err(), "{invalid}");
    }
    for (source, code) in [
        ("module M { public const A: T = 1.0 }", "E_TYPE"),
        ("module M { public const A: T = -1E2 }", "E_TYPE"),
        ("specialize module M { public const A: T = 1 }", "E_TYPE"),
        (
            "module M { public const A: T = 1 public const A: T = 2 }",
            "E_DUPLICATE",
        ),
    ] {
        let result =
            link_program(&parser, &[("test.garns".to_owned(), source.to_owned())]).unwrap();
        assert!(
            result.diagnostics.iter().any(|d| d.code == code),
            "{source}: {:?}",
            result.diagnostics
        );
    }
}
