use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

#[test]
fn diagnose_inheritance_and_predicate_boundaries() {
    let parser = Parser::embedded().unwrap();
    for (source, expected) in [
        (
            "module A {public type T=Text} module B {public type T=Integer} module C inherits A,B {public type X=T}",
            "E_AMBIGUOUS",
        ),
        (
            "module Base {public replaceable type Item=Text} create Base as base module Child {public shared inherit base public override type Item=Integer}",
            "E_SHARED_OVERRIDE",
        ),
        (
            "world Root {public predicate valid()=true} create Root as root module Wrong {predicate check()=root.valid()}",
            "E_WORLD_DEPENDENCY",
        ),
        (
            "module A {public predicate P(value:Text)=length($)>0}",
            "E_VALIDATION_INPUT",
        ),
        (
            "module A inherits B {} module B inherits C {} module C inherits A {}",
            "E_INHERITANCE_CYCLE",
        ),
        (
            "module Base {public type Item=Text} module C inherits Base {public type X=Missing}",
            "E_NAME",
        ),
    ] {
        let files = [("main.garns".into(), source.into())];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for strict in [false, true] {
            let r = docs.check(strict, 128).unwrap();
            let errors = r["diagnostics"].as_array().unwrap();
            assert_eq!(errors.len(), 1, "{source} {errors:?}");
            assert_eq!(errors[0]["code"], expected, "{source} {errors:?}");
            if expected == "E_INHERITANCE_CYCLE" {
                let path: Vec<_> = errors[0]["related"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|n| n["declaration"].as_str().unwrap())
                    .collect();
                assert_eq!(path, ["C", "A", "B"]);
            }
        }
    }
}

#[test]
fn evidence_is_supplied() {
    let parser = Parser::embedded().unwrap();
    for (body, expected) in [
        (
            "public operation Leak(input:{proof:Evidence}) {}",
            "E_HOST_EVIDENCE_INPUT",
        ),
        ("public predicate Forge()=Evidence()", "E_HOST_CONSTRUCTION"),
        ("public predicate Forge()=Caller()", "E_HOST_CONSTRUCTION"),
    ] {
        let source = format!(
            "module A {{public extern signature Evidence {{function valid(): Boolean}} public extern context Caller {{proof:Evidence}} {body}}}"
        );
        let files = [("main.garns".into(), source)];
        let report = ApplicationDocuments::parse(&parser, &files)
            .unwrap()
            .check(false, 128)
            .unwrap();
        let errors = report["diagnostics"].as_array().unwrap();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0]["code"], expected, "{body}");
    }
}
