//! Registration errors are global to a linked program. Runtime deduction,
//! replay and viability are local to the individual application.
use garns_decl::{cst::after_token, declarations::Core};
use garns_engine::{catalogue::Site, db::Db};
use garns_kernel::{FaultKind, TermId};
use garns_syntax::Parser;

fn program(source: &str, run: impl Fn(&Db<'_>)) {
    let parser = Parser::embedded().unwrap();
    let doc = parser.parse(source).ok().unwrap().0;
    let docs = vec![("/p/patterns.garns".into(), doc)];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    run(&Db::new(core, 128).unwrap());
}

fn query(db: &Db<'_>, name: &str) -> Result<TermId, (FaultKind, Site)> {
    let alias = db
        .core
        .symbols()
        .find(|(_, s)| s.name == name && s.kind() == garns_decl::declarations::kinds::Kind::NameAlias)
        .unwrap()
        .1;
    let rhs = after_token(alias.origin.node().unwrap(), "=").unwrap();
    db.resolve(db.site(rhs, alias.members().unwrap()))
}

#[test]
fn declaration_order_does_not_assign_guard_variables() {
    program(
        "module Pick[type A,type B] {}
        specialize[type X,type Y] module Pick[X,Y] requires supports(X.Item) {}
        specialize[type Q,type P] module Pick[P,Q] requires supports(P.Item) {}
        module Use {public alias Unrelated = Integer}",
        |db| {
            for _ in 0..2 {
                let (kind, at) = query(db, "Unrelated").unwrap_err();
                assert_eq!(kind, FaultKind::DuplicateSpecialization);
                assert_eq!(garns_decl::cst::position(db.loc(at).at).0, 3);
            }
        },
    );
}

#[test]
fn a_repeated_variadic_capture_tests_the_entire_sequence() {
    program(
        "module Tuple[...Ts] {}
        module Compare[module L,module R] {public alias Answer=Text}
        specialize[...A] module Compare[Tuple[A...],Tuple[A...]] {public alias Answer=Integer}
        module Use {
            public alias Same = Compare[Tuple[Text,Integer],Tuple[Text,Integer]].Answer
            public alias Short = Compare[Tuple[Text,Integer],Tuple[Text]].Answer
            public alias Empty = Compare[Tuple[],Tuple[]].Answer
            public alias Yes = Integer
            public alias No = Text
        }",
        |db| {
            for (name, expected) in [("Empty", "Yes"), ("Short", "No"), ("Same", "Yes"), ("Short", "No")] {
                let actual = query(db, name).unwrap();
                let wanted = query(db, expected).unwrap();
                assert!(db.store().equivalent(actual, wanted));
            }
        },
    );
}

#[test]
fn a_pending_guard_only_blocks_a_competing_winner() {
    program(
        "module Outer[value Flag:Boolean] {
        public module Pick[type T] {public alias Answer=Text}
        specialize[type X] module Pick[X] requires evaluate(Flag) {public alias Answer=Boolean}
        specialize module Pick[Integer] {public alias Answer=Integer}
        public alias Fixed=Pick[Integer].Answer
        public alias Conditional=Pick[Text].Answer
    }
    module Use {
        public alias Open=Outer.Conditional
        public alias Specific=Outer.Fixed
        public alias Enabled=Outer[true].Conditional
        public alias Disabled=Outer[false].Conditional
        public alias I=Integer
        public alias B=Boolean
        public alias T=Text
    }",
        |db| {
            let open = query(db, "Open").unwrap();
            assert!(db.store().contains_dependent(open));
            for (name, expected) in
                [("Specific", "I"), ("Disabled", "T"), ("Enabled", "B"), ("Specific", "I")]
            {
                let actual = query(db, name).unwrap();
                let wanted = query(db, expected).unwrap();
                assert!(db.store().equivalent(actual, wanted));
            }
            assert_eq!(query(db, "Open"), Ok(open));
        },
    );
}

#[test]
fn family_pattern_views_apply_their_own_default_before_forwarding() {
    program(
        "module Base {} module Other {} module Actual[...Items] {}
        alias Invoke[module F[module X=Base]]=F[]
        module Pick[module M] {public alias Answer=Text}
        specialize module Pick[Invoke[Actual]] {public alias Answer=Integer}
        module Use {
            public alias Match=Pick[Actual[Base]].Answer
            public alias Miss=Pick[Actual[Other]].Answer
            public alias I=Integer
            public alias T=Text
        }",
        |db| {
            for (name, expected) in [("Miss", "T"), ("Match", "I"), ("Miss", "T")] {
                let actual = query(db, name).unwrap();
                let wanted = query(db, expected).unwrap();
                assert!(db.store().equivalent(actual, wanted));
            }
        },
    );
}

#[test]
fn replay_an_empty_list_with_the_admitted_element_type() {
    program(
        "module Pick[type T,value Items:list[T]] {public alias Answer=Boolean}
        specialize[type X] module Pick[X,[]] {public alias Answer=X}
        module Use {
            public alias Numeric=Pick[Integer,[]].Answer
            public alias Words=Pick[Text,[]].Answer
            public alias Full=Pick[Integer,[1]].Answer
            public alias I=Integer
            public alias T=Text
            public alias B=Boolean
        }",
        |db| {
            for (name, expected) in
                [("Numeric", "I"), ("Words", "T"), ("Full", "B"), ("Words", "T"), ("Numeric", "I")]
            {
                let actual = query(db, name).unwrap();
                let wanted = query(db, expected).unwrap();
                assert!(db.store().equivalent(actual, wanted));
            }
        },
    );
}
