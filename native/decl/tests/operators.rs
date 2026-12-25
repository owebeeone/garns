use garns_decl::declarations::{Core, link_program};
use garns_syntax::Parser;

#[test]
fn contextual_keyword_and_layout() {
    let parser = Parser::embedded().unwrap();
    let source = "module operator{public intent operator:Integer\npublic operator+(operator,operator):operator}";
    let text = parser.format_source(source).ok().unwrap().text;
    assert!(
        text.contains("public operator +(operator, operator): operator"),
        "{text}"
    );
    assert_eq!(parser.format_source(&text).ok().unwrap().text, text);
    for invalid in [
        "module M {operator +(A,B):A}",
        "module M {private operator +(A,B):A}",
        "module M {public override operator +(A,B):A}",
        "world W {public operator +(A,B):A}",
        "public operator +(A,B):A",
        "module M {public operator /(A,B):A}",
        "module M {public operator -(A):A}",
        "module M {public operator *(A,B,C):A}",
        "module M {public operator *(A,B)}",
        "module M {public operator *(A,B):A {}}",
        "module M {public operator +[type T](A,B):A}",
    ] {
        assert!(parser.parse(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn canonical_ordered_signatures() {
    let parser = Parser::embedded().unwrap();
    let source = r#"module M {
        /// Arithmetic.
        public operator +(A, B): A
        public operator +(B, A): B
        public operator +(A, A): A
        public operator -(T, B): B
        public operator *(B, N): V
        public value V = T
        public type T = A
        public alias A as N
        public intent A: Integer requires $ >= 0
        public intent B = Integer
    }"#;
    let docs = [(
        "test.garns".to_owned(),
        parser.parse(source).ok().unwrap().0,
    )];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
    let name = |id| core.symbol(id).name.as_str();
    let rows: Vec<_> = core
        .operators
        .iter()
        .map(|&(l, op, r, t)| (name(l), op, name(r), name(t)))
        .collect();
    assert_eq!(
        rows,
        [
            ("A", "+", "B", "A"),
            ("B", "+", "A", "B"),
            ("A", "+", "A", "A"),
            ("A", "-", "B", "B"),
            ("B", "*", "A", "A"),
        ]
    );
}

#[test]
fn duplicate_signatures_preserve_both_sites() {
    let parser = Parser::embedded().unwrap();
    for (a, b) in [("A", "B"), ("B", "A")] {
        let source = format!(
            "module M {{ public intent A: Integer public intent B: Integer public alias N = A
            public operator +(N,B):{a}
            public operator +(A,B):{b} }}"
        );
        let result = link_program(&parser, &[("test.garns".to_owned(), source)]).unwrap();
        let d = &result.diagnostics;
        assert_eq!(d.len(), 1, "{d:?}");
        assert_eq!(d[0].code, "E_DUPLICATE", "{d:?}");
        assert_eq!(d[0].line, 3);
        assert_eq!(d[0].related[0].line, 2);
        assert!(d[0].message.contains("+(M.A, M.B)"));
    }
}

#[test]
fn rejects_invalid_signatures_without_a_use_site() {
    let parser = Parser::embedded().unwrap();
    for source in [
        "module M[type T] {public intent A: Integer public operator +(A,A):A}",
        "module M {private intent A: Integer public operator +(A,A):A}",
        "module M {public intent A[type T]: Integer public operator +(A,A):A}",
        "module M {public intent A: Text public operator +(A,A):A}",
        "module M {public intent A: Integer public operator +(A,Integer):A}",
        "module M {public intent A: Integer public operator +(A,A):Integer}",
        "module M {public intent A: Integer public intent B: Integer public operator +(A,A):B}",
        "module M {public intent A: Integer public intent B: A public operator +(A,B):A}",
        "module M {public intent A: Integer public operator +(A,optional[A]):A}",
        "module M {public intent A: Integer public type T = A requires $ > 0 public operator +(T,A):A}",
        "module M {public type T = Integer requires $ >= 0 public intent A: T public operator +(A,A):A}",
        "module M {public intent A: Integer public intent B: Integer private intent C: Integer public operator *(A,B):C}",
        "module M {public intent A: Integer} module N {public operator +(M.A,M.A):M.A}",
        "module M {public intent A: Integer} module N inherits M {public operator +(A,A):A}",
        "module M {public alias T = U public alias U = T public operator +(T,T):T}",
        "module M[type T]; specialize module M[Integer] {public intent A: Integer public operator +(A,A):A}",
    ] {
        let result =
            link_program(&parser, &[("test.garns".to_owned(), source.to_owned())]).unwrap();
        assert!(
            result.diagnostics.iter().any(|d| d.code == "E_TYPE"),
            "{source} {:?}",
            result.diagnostics
        );
    }
}
