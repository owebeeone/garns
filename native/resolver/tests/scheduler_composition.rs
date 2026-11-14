//! Inherited and borrowed members resolve through the source scheduler.
mod support;
use garns_resolver::templates::Term;
use support::{program, resolve};

#[test]
fn inherited_members_keep_applied_type_bindings() {
    program(
        "module Base[public type T] {public alias Item=T} module Child inherits Base[Text] {} create Child as child module Test {alias A=child.Item;alias T=Text}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "T").unwrap()
            );
            support::assert_scheduler_roots(s);
        },
    );
}

#[test]
fn inherited_lexical_names_and_named_base_views_keep_owner_context() {
    program(
        "module Base[public type T] {public alias Item=T public create Leaf[T] as leaf} module Leaf[public type Item] {} module Child inherits Base[Text] as base {public alias Result=Item} create Child as child module Test {alias A=child.Result;alias B=child.base.Item;alias L=child.leaf;alias BL=child.base.leaf;alias T=Text}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "T").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "B").unwrap(),
                resolve(s, scope, "T").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "L").unwrap(),
                resolve(s, scope, "BL").unwrap()
            );
            assert_eq!(s.store.counters.instances, 2);
            support::assert_scheduler_roots(s);
        },
    );
}

#[test]
fn shared_members_preserve_borrowed_identity_and_lexical_body_bindings() {
    program(
        "module Base[public type T] {public alias Item=T public alias Use=Item public create Leaf[T] as leaf} module Leaf[public type Item] {} module Child[component C] {public shared inherit C public alias Result=Item} create Base[Text] as provider create Child[provider] as child module Test {alias A=child.Result;alias B=child.Use;alias L=child.leaf;alias BL=provider.leaf;alias T=Text}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "T").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "B").unwrap(),
                resolve(s, scope, "T").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "L").unwrap(),
                resolve(s, scope, "BL").unwrap()
            );
            assert_eq!(s.store.counters.instances, 3);
            support::assert_scheduler_roots(s);
        },
    );
}

#[test]
fn diamonds_deduplicate_bound_origins_and_report_distinct_bindings() {
    for (right, valid) in [("Text", true), ("Integer", false)] {
        program(
            &format!(
                "module Base[type T] {{public alias Item=T}} module Left inherits Base[Text] {{}} module Right inherits Base[{right}] {{}} module Joined inherits Left,Right {{}} create Joined as joined module Test {{alias A=joined.Item;alias T=Text}}"
            ),
            |s, scope| {
                if valid {
                    assert_eq!(
                        resolve(s, scope, "A").unwrap(),
                        resolve(s, scope, "T").unwrap()
                    );
                } else {
                    assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_AMBIGUOUS");
                }
                support::assert_scheduler_roots(s);
            },
        );
    }
}

#[test]
fn inheritance_cycles_retire_and_queries_recover() {
    program(
        "module A inherits B {} module B inherits A {} create A as a module Test {alias Bad=a.Item;alias Good=Text}",
        |s, scope| {
            for _ in 0..2 {
                assert_eq!(
                    resolve(s, scope, "Bad").unwrap_err().code,
                    "E_INHERITANCE_CYCLE"
                );
                resolve(s, scope, "Good").unwrap();
            }
            support::assert_scheduler_roots(s);
        },
    );
}

#[test]
fn inherited_visibility_and_override_rules_are_enforced() {
    for (source, query, code) in [
        (
            "module Base {private alias Secret=Text} module Child inherits Base {}",
            "child.Secret",
            "E_MEMBER",
        ),
        (
            "module Base {protected type Hidden=Text} module Child inherits Base {}",
            "child.Hidden",
            "E_VISIBILITY",
        ),
        (
            "module Base {public type Item=Text} module Child inherits Base {public type Item=Integer}",
            "child.Item",
            "E_OVERRIDE_REQUIRED",
        ),
        (
            "module Base {public type Item=Text} module Child inherits Base {public override type Item=Integer}",
            "child.Item",
            "E_OVERRIDE_FORBIDDEN",
        ),
        (
            "module Base {} module Child inherits Base {public override type Item=Integer}",
            "child.Item",
            "E_OVERRIDE_MISSING",
        ),
        (
            "module Base {public replaceable type Item=Text} module Child inherits Base {public override type Item=Integer}",
            "child.Item",
            "E_OVERRIDE_CONTRACT",
        ),
        (
            "module Base {} module Child inherits Base as Item {public type Item=Text}",
            "child.Item",
            "E_INHERITANCE_ALIAS",
        ),
        (
            "module Base {} module Child inherits Base as one,Base as one {}",
            "child.Missing",
            "E_INHERITANCE_ALIAS",
        ),
    ] {
        program(
            &format!(
                "{source} create Child as child module Test {{alias A={query};alias Good=Text}}"
            ),
            |s, scope| {
                let result = resolve(s, scope, "A");
                assert_eq!(result.unwrap_err().code, code, "{source}");
                resolve(s, scope, "Good").unwrap();
                support::assert_scheduler_roots(s);
            },
        );
    }
    for member in [
        "public override type Item=Text",
        "public alias Item=Integer",
    ] {
        program(
            &format!(
                "module Base {{public replaceable type Item=Text}} module Child inherits Base {{{member}}} create Child as child module Test {{alias A=child.Item;alias I=Integer;alias T=Text}}"
            ),
            |s, scope| {
                let actual = resolve(s, scope, "A").unwrap();
                let expected = resolve(
                    s,
                    scope,
                    if member.contains("override") {
                        "T"
                    } else {
                        "I"
                    },
                )
                .unwrap();
                assert!(s.store.equivalent(actual, expected));
            },
        );
    }
}

#[test]
fn protected_shared_members_are_available_only_inside_the_derived_body() {
    for (member, expected) in [
        ("protected type Hidden=Text", "E_VISIBILITY"),
        ("private type Hidden=Text", "E_MEMBER"),
    ] {
        program(
            &format!(
                "module Base {{{member}}} create Base as provider module Child[component C] {{public shared inherit C public alias Exposed=Hidden}} create Child[provider] as child module Test {{alias A=child.Hidden;alias E=child.Exposed;alias T=Text}}"
            ),
            |s, scope| {
                assert_eq!(resolve(s, scope, "A").unwrap_err().code, expected);
                if member.starts_with("protected") {
                    let actual = resolve(s, scope, "E").unwrap();
                    let expected = resolve(s, scope, "T").unwrap();
                    assert!(
                        s.store.equivalent(actual, expected),
                        "actual {:?}, expected {:?}",
                        s.store.term(actual),
                        s.store.term(expected)
                    );
                } else {
                    assert_eq!(resolve(s, scope, "E").unwrap_err().code, "E_NAME");
                }
            },
        );
    }
}

#[test]
fn optional_type_spellings_share_formed_binding_and_errors() {
    program(
        "module Types[type T] {public alias Prefix=optional list[T] public alias Generic=optional[list[T]]} module Test {alias A=Types[Text].Prefix;alias B=Types[Text].Generic;alias OpenA=Types.Prefix;alias OpenB=Types.Generic;alias Bad=optional[1];alias Arity=optional[Text,Text];alias Good=Text}",
        |s, scope| {
            let a = resolve(s, scope, "A").unwrap();
            let b = resolve(s, scope, "B").unwrap();
            assert!(s.store.equivalent(a, b));
            let open_a = resolve(s, scope, "OpenA").unwrap();
            let open_b = resolve(s, scope, "OpenB").unwrap();
            assert!(s.store.contains_dependent(open_a));
            assert!(s.store.equivalent(open_a, open_b));
            assert_eq!(
                resolve(s, scope, "Bad").unwrap_err().code,
                "E_ARGUMENT_KIND"
            );
            assert_eq!(resolve(s, scope, "Arity").unwrap_err().code, "E_ARITY");
            assert_eq!(resolve(s, scope, "A").unwrap(), a);
            resolve(s, scope, "Good").unwrap();
            support::assert_scheduler_roots(s);
        },
    );
}

#[test]
fn deployment_extends_uses_the_same_bound_base_dependencies() {
    program(
        "deployment Base {public alias Item=Text} deployment Child extends Base {} module Test {alias A=Child.Item;alias T=Text}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "T").unwrap()
            );
            support::assert_scheduler_roots(s);
        },
    );
    program(
        "module Base {} deployment Child extends Base {} module Test {alias A=Child.Item;alias T=Text}",
        |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_PARENT_KIND");
            resolve(s, scope, "T").unwrap();
        },
    );
    program(
        "deployment Base extends Child {} deployment Child extends Base {} module Test {alias A=Child.Item;alias T=Text}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_INHERITANCE_CYCLE"
            );
            resolve(s, scope, "T").unwrap();
        },
    );
}

#[test]
fn inherited_member_probes_keep_caller_specific_rejection_permission() {
    for (base, expected) in [
        ("public alias Item=Text", "T"),
        ("", "I"),
        ("private alias Item=Text", "I"),
    ] {
        program(
            &format!(
                "module Base {{{base}}} module Child inherits Base {{}} module Pick[module M] {{public alias Result=Integer}} specialize[module M] module Pick[M] requires supports(M.Item) {{public alias Result=Text}} module Test {{alias A=Pick[Child[]].Result;alias T=Text;alias I=Integer}}"
            ),
            |s, scope| {
                for _ in 0..2 {
                    assert_eq!(
                        resolve(s, scope, "A").unwrap(),
                        resolve(s, scope, expected).unwrap()
                    );
                }
                support::assert_scheduler_roots(s);
            },
        );
    }
}

#[test]
fn pending_shared_edges_stay_explicit_and_definitions_do_not_become_components() {
    program(
        "module Child[component C] {public shared inherit C} module Test {alias A=Child.Item;alias Good=Text}",
        |s, scope| {
            for _ in 0..2 {
                let pending = resolve(s, scope, "A").unwrap();
                assert!(matches!(s.store.term(pending), Term::Member { .. }));
                resolve(s, scope, "Good").unwrap();
                assert_eq!(s.store.counters.instances, 0);
            }
            support::assert_scheduler_roots(s);
        },
    );
    program(
        "module Base {} module Child {public shared inherit Base} module Test {alias A=Child.Item;alias Good=Text}",
        |s, scope| {
            for _ in 0..2 {
                assert_eq!(
                    resolve(s, scope, "A").unwrap_err().code,
                    "E_SHARED_INSTANCE"
                );
                resolve(s, scope, "Good").unwrap();
                assert_eq!(s.store.counters.instances, 0);
            }
        },
    );
}

#[test]
fn target_constraints_admit_resources_and_compare_exact_selected_targets() {
    program(
        "module Provider {record Row {id:Text} public resource Items of Row {identity(id) supplied}} module Need[target T:resource] {public alias Target=T} create Provider as provider create Need[provider.Items] as chosen module Test {alias A=chosen.Target;alias P=provider.Items;alias Bad=Need[Text]}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "P").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "Bad").unwrap_err().code,
                "E_ARGUMENT_KIND"
            );
        },
    );
    program(
        "module Provider {record Row {id:Text} public resource First of Row {identity(id) supplied} public resource Second of Row {identity(id) supplied} public module Need[target T:First] {public alias Target=T} public create Need[First] as good public create Need[Second] as bad} create Provider as provider module Test {alias A=provider.bad;alias Good=provider.good.Target;alias P=provider.First}",
        |s, scope| {
            for _ in 0..2 {
                assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_CONSTRAINT");
                assert_eq!(
                    resolve(s, scope, "Good").unwrap(),
                    resolve(s, scope, "P").unwrap()
                );
            }
            support::assert_scheduler_roots(s);
        },
    );
}

#[test]
fn known_symbolic_base_layout_uses_actual_binder_environment_without_creation() {
    program(
        "module Base[type T] {public alias Item=T} module Child[type U] inherits Base[U] {public alias Result=Item} module Test {alias Open=Child.Result;alias Closed=Child[Text].Result;alias T=Text}",
        |s, scope| {
            let open = resolve(s, scope, "Open").unwrap();
            assert!(s.store.contains_dependent(open));
            assert!(matches!(s.store.term(open), Term::Variable { .. }));
            assert_eq!(
                resolve(s, scope, "Closed").unwrap(),
                resolve(s, scope, "T").unwrap()
            );
            assert_eq!(resolve(s, scope, "Open").unwrap(), open);
            assert_eq!(s.store.counters.instances, 0);
            support::assert_scheduler_roots(s);
        },
    );
    program(
        "module Base[type T] {public alias Item=Text} specialize module Base[Text] {public alias Item=Integer} module Child[type U] inherits Base[U] {} module Test {alias Open=Child.Item;alias Closed=Child[Text].Item;alias I=Integer}",
        |s, scope| {
            let open = resolve(s, scope, "Open").unwrap();
            assert!(matches!(s.store.term(open), Term::Member { .. }));
            assert!(s.store.contains_dependent(open));
            assert_eq!(
                resolve(s, scope, "Closed").unwrap(),
                resolve(s, scope, "I").unwrap()
            );
            assert_eq!(s.store.counters.instances, 0);
        },
    );
}

#[test]
fn shared_formal_ambiguity_preserves_provider_identity_before_dereference() {
    for (middle, edges, expected, instances) in [
        (
            "",
            "public shared inherit first public shared inherit second",
            Some("E_AMBIGUOUS"),
            3,
        ),
        (
            "",
            "public shared inherit first public shared inherit first",
            None,
            2,
        ),
        (
            "module Left[component C] {public shared inherit C} module Right[component C] {public shared inherit C} create Left[first] as left create Right[first] as right",
            "public shared inherit left public shared inherit right",
            None,
            4,
        ),
    ] {
        program(
            &format!(
                "module Base[public type T] {{}} create Base[Text] as first create Base[Text] as second {middle} world App {{{edges}}} create App as app module Test {{alias Actual=app.T;alias TextType=Text}}"
            ),
            |s, scope| {
                for _ in 0..2 {
                    let actual = resolve(s, scope, "Actual");
                    if let Some(code) = expected {
                        assert_eq!(actual.unwrap_err().code, code);
                    } else {
                        let expected = resolve(s, scope, "TextType").unwrap();
                        assert!(s.store.equivalent(actual.unwrap(), expected));
                    }
                    assert_eq!(s.store.counters.instances, instances);
                }
            },
        );
    }
}

#[test]
fn missing_base_names_are_lexical_errors_and_private_candidates_do_not_mask_public_ones() {
    for source in [
        "module Child inherits Missing {} create Child as child",
        "module Data {} module Child[module P] inherits Missing {} create Child[Data] as child",
    ] {
        program(
            &format!("{source} module Test {{alias Actual=child.Any;alias Healthy=Text}}"),
            |s, scope| {
                for _ in 0..2 {
                    assert_eq!(resolve(s, scope, "Actual").unwrap_err().code, "E_NAME");
                    resolve(s, scope, "Healthy").unwrap();
                }
            },
        );
    }
    program(
        "module Base {private type Hidden=Text} module Child inherits Base {public type Leak=Hidden} create Child as child module Test {alias Actual=child.Leak;alias Healthy=Text}",
        |s, scope| {
            for _ in 0..2 {
                let diagnostic = resolve(s, scope, "Actual").unwrap_err();
                assert_eq!(diagnostic.code, "E_VISIBILITY");
                assert!(
                    diagnostic
                        .related
                        .iter()
                        .any(|note| note.declaration == "Hidden")
                );
                resolve(s, scope, "Healthy").unwrap();
            }
        },
    );
    program(
        "module Private {private type Item=Integer} module Public {public type Item=Text} module Child inherits Private,Public {} create Child as child module Test {alias Actual=child.Item;alias Expected=Text}",
        |s, scope| {
            let expected = resolve(s, scope, "Expected").unwrap();
            let actual = resolve(s, scope, "Actual").unwrap();
            assert!(s.store.equivalent(actual, expected));
        },
    );
}
