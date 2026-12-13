//! Selected component identities and member environments use native source tasks.
mod support;
use garns_resolver::templates::{Category, Term};
use support::{program, resolve};

#[test]
fn selected_creations_are_shared_per_site_but_distinct_across_sites() {
    program(
        "module Box {} create Box as east create Box as west module Test {alias A=east;alias B=west}",
        |s, scope| {
            let east = resolve(s, scope, "A").unwrap();
            let west = resolve(s, scope, "B").unwrap();
            assert_ne!(east, west);
            assert_eq!(s.store.category(east), Some(Category::Component));
            assert!(matches!(s.store.term(east), Term::Component { .. }));
            let before = s.store.counters.instances;
            assert_eq!(resolve(s, scope, "A").unwrap(), east);
            assert_eq!(s.store.counters.instances, before);
            assert_eq!(before, 2);
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        },
    );
}

#[test]
fn selected_members_keep_defaults_and_enclosing_creation_bindings() {
    program(
        "module Leaf[public type Item] {} module Box[type T=Text] {public create Leaf[T] as child} create Box as east create Box[Integer] as west module Test {alias A=east.child.Item;alias B=west.child.Item;alias I=Integer;alias T=Text;alias EC=east.child;alias WC=west.child}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "T").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "B").unwrap(),
                resolve(s, scope, "I").unwrap()
            );
            assert_ne!(
                resolve(s, scope, "EC").unwrap(),
                resolve(s, scope, "WC").unwrap()
            );
            assert_eq!(s.store.counters.instances, 4);
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        },
    );
}

#[test]
fn creation_selects_the_specialized_definition_before_member_lookup() {
    program(
        "module Box[type T] {public alias Item=Text} specialize module Box[Integer] {public alias Item=Integer} create Box[Integer] as chosen module Test {alias A=chosen.Item;alias I=Integer}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "I").unwrap()
            );
            assert_eq!(s.store.counters.instances, 1);
        },
    );
}

#[test]
fn invalid_creation_targets_do_not_publish_instances_and_queries_recover() {
    for (source, code) in [
        ("create Integer as bad", "E_CREATE_DEFINITION"),
        (
            "module Box {} create Box as good create good as bad",
            "E_CREATE_DEFINITION",
        ),
        ("create bad as bad", "E_INSTANCE_CYCLE"),
        ("module Box[type T] {} create Box as bad", "E_ARITY"),
    ] {
        program(
            &format!("{source} module Test {{alias A=bad;alias Good=Text}}"),
            |s, scope| {
                assert_eq!(resolve(s, scope, "A").unwrap_err().code, code, "{source}");
                let before = s.store.counters.instances;
                resolve(s, scope, "Good").unwrap();
                assert_eq!(s.store.counters.instances, before);
                assert!(s.route_audit.root.is_empty());
                assert!(s.route_audit.in_task.is_empty());
            },
        );
    }
}

#[test]
fn owned_world_and_consumer_boundaries_are_checked_before_publication() {
    for (source, code) in [
        (
            "world App {} module Box {public create App as child} create Box as box",
            "E_WORLD_DEPENDENCY",
        ),
        (
            "build App {} module Box {public create App as child} create Box as box",
            "E_CONSUMER_CREATION",
        ),
        (
            "module App {} build Box {public create App as child} create Box as box",
            "E_CONFIGURATION_KIND",
        ),
    ] {
        program(
            &format!("{source} module Test {{alias A=box.child;alias Good=Text}}"),
            |s, scope| {
                assert_eq!(resolve(s, scope, "A").unwrap_err().code, code);
                assert_eq!(s.store.counters.instances, 1);
                resolve(s, scope, "Good").unwrap();
            },
        );
    }
}

#[test]
fn recursive_owned_creation_is_rejected_without_allocating_another_instance() {
    program(
        "module Box {public create Box as child} create Box as box module Test {alias A=box.child;alias Good=Text}",
        |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_INSTANCE_CYCLE");
            assert_eq!(s.store.counters.instances, 1);
            resolve(s, scope, "Good").unwrap();
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_INSTANCE_CYCLE");
            assert_eq!(s.store.counters.instances, 1);
        },
    );
}

#[test]
fn component_observation_in_guards_cannot_allocate_an_unselected_creation() {
    program(
        "module Box {} create Box as box module Pick[type T] {} specialize[type T] module Pick[T] requires supports(box) {} module Test {alias A=Pick[Integer];alias Good=Text}",
        |s, scope| {
            let error = resolve(s, scope, "A").unwrap_err();
            assert_eq!(error.code, "E_SCHEDULER_UNSUPPORTED");
            assert_eq!(s.store.counters.instances, 0);
            resolve(s, scope, "Good").unwrap();
        },
    );
}

#[test]
fn ordinary_creation_arguments_select_dependencies_without_speculative_permission() {
    program(
        "module Provider[public type Item] {} module Box[public component C] {public alias Item=C.Item} create Provider[Text] as provider create Box[provider] as box module Test {alias A=box.Item;alias T=Text}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "T").unwrap()
            );
            assert_eq!(s.store.counters.instances, 2);
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        },
    );
}

#[test]
fn selected_component_arguments_retain_candidate_member_causality_and_privacy() {
    for (provider, expected) in [
        (
            "module Provider {public alias Item=Text}",
            Ok::<&str, &str>("Text"),
        ),
        ("module Provider {}", Ok("Integer")),
        ("module Provider {private alias Item=Text}", Ok("Integer")),
    ] {
        program(
            &format!(
                "{provider} create Provider as provider module Pick[component C] {{public alias Item=Integer}} specialize[component C] module Pick[C] requires supports(C.Item) {{public alias Item=Text}} create Pick[provider] as chosen module Test {{alias A=chosen.Item;alias I=Integer;alias T=Text}}"
            ),
            |s, scope| {
                let result = resolve(s, scope, "A");
                match expected {
                    Ok(name) => {
                        let expected =
                            resolve(s, scope, if name == "Text" { "T" } else { "I" }).unwrap();
                        assert_eq!(result.unwrap(), expected);
                    }
                    Err(code) => {
                        assert_eq!(result.unwrap_err().code, code);
                    }
                }
                assert!(s.route_audit.root.is_empty());
                assert!(s.route_audit.in_task.is_empty());
            },
        );
    }
}

#[test]
fn direct_private_component_access_is_hard_and_does_not_poison_authorized_access() {
    program(
        "module Provider {private alias Hidden=Text;public alias Visible=Hidden} create Provider as provider module Test {alias A=provider.Hidden;alias Good=provider.Visible;alias T=Text}",
        |s, scope| {
            for _ in 0..2 {
                assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_VISIBILITY");
                assert_eq!(
                    resolve(s, scope, "Good").unwrap(),
                    resolve(s, scope, "T").unwrap()
                );
            }
            assert_eq!(s.store.counters.instances, 1);
        },
    );
}

#[test]
fn identical_arguments_under_distinct_parents_never_merge_children() {
    program(
        "module Leaf[type T] {} module Box[type T] {public create Leaf[T] as left public create Leaf[T] as right} create Box[Text] as east create Box[Text] as west module Test {alias EL=east.left;alias ER=east.right;alias WL=west.left;alias WR=west.right}",
        |s, scope| {
            let mut components = std::collections::BTreeSet::new();
            for name in ["EL", "ER", "WL", "WR"] {
                assert!(components.insert(resolve(s, scope, name).unwrap()));
            }
            assert_eq!(s.store.counters.instances, 6);
            for name in ["WR", "EL", "WL", "ER"] {
                assert!(components.contains(&resolve(s, scope, name).unwrap()));
            }
            assert_eq!(s.store.counters.instances, 6);
        },
    );
}

#[test]
fn signature_defaults_and_constraints_cannot_allocate_during_read_only_queries() {
    for parameter in ["component C=provider", "component C:provider"] {
        for warm_first in [false, true] {
            program(
                &format!(
                    "module Provider {{}} create Provider as provider module Factory[{parameter}] {{}} module Pick[type T] {{}} specialize[type T] module Pick[T] requires supports(Factory[]) {{}} alias Hidden=Factory[] module Test {{alias A=Pick[Integer];alias Alias=Hidden;alias Real=provider;alias Good=Text}}"
                ),
                |s, scope| {
                    if warm_first {
                        resolve(s, scope, "Real").unwrap();
                    }
                    for _ in 0..2 {
                        for name in ["A", "Alias"] {
                            let before = s.store.counters.instances;
                            assert_eq!(
                                resolve(s, scope, name).unwrap_err().code,
                                "E_SCHEDULER_UNSUPPORTED"
                            );
                            assert_eq!(s.store.counters.instances, before);
                            resolve(s, scope, "Good").unwrap();
                        }
                        resolve(s, scope, "Real").unwrap();
                    }
                    assert_eq!(s.store.counters.instances, 1);
                },
            );
        }
    }
}

#[test]
fn component_defaults_are_demanded_only_when_an_ordinary_binder_needs_them() {
    for argument in ["", "[other]"] {
        program(
            &format!(
                "module Provider {{public alias Item=Text}} module Other {{public alias Item=Integer}} create Provider as provider create Other as other module Factory[public component C=provider] {{public alias Item=C.Item}} create Factory{argument} as used module Test {{alias A=used.Item;alias I=Integer;alias T=Text}}"
            ),
            |s, scope| {
                let expected =
                    resolve(s, scope, if argument.is_empty() { "T" } else { "I" }).unwrap();
                assert_eq!(resolve(s, scope, "A").unwrap(), expected);
                assert_eq!(s.store.counters.instances, 2);
            },
        );
    }
}

#[test]
fn surface_constraints_check_selected_component_bindings_and_public_members() {
    for (provider, argument, valid) in [
        ("module Provider {public type Item=Text}", "", true),
        ("module Provider {}", "", false),
        ("module Provider {private type Item=Text}", "", false),
        ("module Provider {public type Item=Integer}", "", false),
        ("module Provider[public type Item] {}", "[Text]", true),
        ("module Provider[public type Item] {}", "[Integer]", false),
    ] {
        program(
            &format!(
                "module Contract {{public type Item=Text}} {provider} module Need[component C:Contract.Surface] {{}} create Provider{argument} as provider create Need[provider] as needs module Test {{alias A=needs;alias Good=Text}}"
            ),
            |s, scope| {
                let result = resolve(s, scope, "A");
                if valid {
                    assert!(matches!(
                        s.store.term(result.unwrap()),
                        Term::Component { .. }
                    ));
                } else {
                    assert_eq!(result.unwrap_err().code, "E_CONSTRAINT");
                }
                resolve(s, scope, "Good").unwrap();
            },
        );
    }
}

#[test]
fn lexical_unbound_captures_do_not_allocate_a_completed_component() {
    program(
        "module Outer[type T] {public module Inner {public alias Item=T} public create Inner as child} module Forward[type U] {public alias Child=Outer[U].child} create Outer[Text] as text create Outer[Integer] as integer module Test {alias Open=Outer.child;alias Forwarded=Forward.Child;alias T=text.child.Item;alias I=integer.child.Item;alias TextType=Text;alias IntegerType=Integer}",
        |s, scope| {
            for warm in [false, true] {
                for name in ["Open", "Forwarded"] {
                    match resolve(s, scope, name) {
                        Err(error) => {
                            assert_eq!(error.code, "E_SCHEDULER_UNSUPPORTED");
                        }
                        Ok(term) => {
                            assert!(
                                s.store.contains_dependent(term),
                                "{name}: {:?}",
                                s.store.term(term)
                            );
                            assert!(!matches!(s.store.term(term), Term::Component { .. }));
                        }
                    }
                }
                assert_eq!(s.store.counters.instances, if warm { 4 } else { 0 });
                assert_eq!(
                    resolve(s, scope, "T").unwrap(),
                    resolve(s, scope, "TextType").unwrap()
                );
                assert_eq!(
                    resolve(s, scope, "I").unwrap(),
                    resolve(s, scope, "IntegerType").unwrap()
                );
                assert_eq!(s.store.counters.instances, 4);
            }
        },
    );
}

#[test]
fn bare_family_and_canonical_signature_inspection_does_not_consume_component_defaults() {
    program(
        "module Provider {} create Provider as provider module Factory[component C=provider] {} module Pick[type T] {} specialize[type T] module Pick[T] requires supports(Factory) {} alias Inspect=Factory module Test {alias A=Pick[Integer];alias B=Inspect;alias Good=Text}",
        |s, scope| {
            for _ in 0..2 {
                for name in ["A", "B"] {
                    // This assertion concerns effect freedom, regardless of the
                    // current bare-family description coverage result.
                    let _ = resolve(s, scope, name);
                    assert_eq!(s.store.counters.instances, 0);
                    resolve(s, scope, "Good").unwrap();
                }
            }
        },
    );
}

#[test]
fn unselected_nested_definition_still_cannot_fill_a_component_formal() {
    program(
        "module Outer {public module Inner {}} module Need[component C] {} create Need[Outer.Inner] as bad module Test {alias A=bad}",
        |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_ARGUMENT_KIND");
            assert_eq!(s.store.counters.instances, 0);
        },
    );
}

#[test]
fn supplied_captured_definitions_are_checked_transitively_before_allocation() {
    for receiver in ["Outer.Inner", "Outer[Text].Inner", "Outer[Integer].Inner"] {
        program(
            &format!(
                "module Outer[type T] {{public module Inner {{public alias Item=T}}}} module Use[module M] {{public alias Item=M.Item}} create Use[{receiver}] as supplied module Test {{alias A=supplied;alias Item=supplied.Item;alias Good=Text;alias I=Integer}}"
            ),
            |s, scope| {
                if receiver == "Outer.Inner" {
                    for _ in 0..2 {
                        assert_eq!(
                            resolve(s, scope, "A").unwrap_err().code,
                            "E_SCHEDULER_UNSUPPORTED"
                        );
                        assert_eq!(s.store.counters.instances, 0);
                        resolve(s, scope, "Good").unwrap();
                    }
                } else {
                    let value = resolve(s, scope, "A").unwrap();
                    assert!(matches!(s.store.term(value), Term::Component { .. }));
                    let expected = resolve(
                        s,
                        scope,
                        if receiver.contains("Text") {
                            "Good"
                        } else {
                            "I"
                        },
                    )
                    .unwrap();
                    assert_eq!(resolve(s, scope, "Item").unwrap(), expected);
                    assert_eq!(resolve(s, scope, "A").unwrap(), value);
                    assert_eq!(s.store.counters.instances, 1);
                }
            },
        );
    }
    program(
        "module Outer[type T] {public module Inner {}} module Use[...Ms] {} create Use[Outer.Inner,Outer.Inner] as bad module Test {alias A=bad}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_SCHEDULER_UNSUPPORTED"
            );
            assert_eq!(s.store.counters.instances, 0);
        },
    );
}

#[test]
fn first_class_family_interfaces_may_remain_open_but_lexical_captures_may_not() {
    for (definition, family, valid) in [
        ("module Provider[type T] {}", "Provider", true),
        (
            "module Outer[type T] {public module Provider[type U] {}}",
            "Outer.Provider",
            false,
        ),
        (
            "module Outer[type T] {public module Provider[type U] {}}",
            "Outer[Text].Provider",
            true,
        ),
    ] {
        program(
            &format!(
                "{definition} module Use[module F[type T]] {{}} create Use[{family}] as used module Test {{alias A=used;alias Good=Text}}"
            ),
            |s, scope| {
                if valid {
                    let actual = resolve(s, scope, "A").unwrap();
                    assert!(matches!(s.store.term(actual), Term::Component { .. }));
                    assert_eq!(s.store.counters.instances, 1);
                } else {
                    assert_eq!(
                        resolve(s, scope, "A").unwrap_err().code,
                        "E_SCHEDULER_UNSUPPORTED"
                    );
                    assert_eq!(s.store.counters.instances, 0);
                }
                resolve(s, scope, "Good").unwrap();
            },
        );
    }
}

#[test]
fn component_surface_projection_retains_selected_bindings_and_public_only_admission() {
    for (provider, first, second, valid) in [
        ("module Provider {public type Item=Text}", "", "", true),
        (
            "module Provider[public type Item] {}",
            "[Text]",
            "[Text]",
            true,
        ),
        (
            "module Provider[public type Item] {}",
            "[Text]",
            "[Integer]",
            false,
        ),
    ] {
        program(
            &format!(
                "{provider} module Need[component C,component D:C.Surface] {{}} create Provider{first} as first create Provider{second} as second create Need[first,second] as needs module Test {{alias A=needs;alias Surface=first.Surface;alias Good=Text}}"
            ),
            |s, scope| {
                let surface = resolve(s, scope, "Surface").unwrap();
                assert!(matches!(s.store.term(surface), Term::Surface(_)));
                let before = s.store.counters.instances;
                assert_eq!(resolve(s, scope, "Surface").unwrap(), surface);
                assert_eq!(s.store.counters.instances, before);
                for _ in 0..2 {
                    if valid {
                        let actual = resolve(s, scope, "A").unwrap();
                        assert!(matches!(s.store.term(actual), Term::Component { .. }));
                    } else {
                        assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_CONSTRAINT");
                    }
                    resolve(s, scope, "Good").unwrap();
                }
            },
        );
    }
}

#[test]
fn transitive_capture_failures_do_not_poison_concrete_calls_in_either_order() {
    let source = "module Outer[type T] {public module Inner {public alias Item=T}} module Use[module M] {public alias Item=M.Item} create Use[Outer.Inner] as bad create Use[Outer[Text].Inner] as good module Forward[type U] {public create Use[Outer[U].Inner] as child} module Test {alias Bad=bad;alias Good=good.Item;alias Dependent=Forward.child;alias Healthy=Text}";
    for order in [["Bad", "Good"], ["Good", "Bad"]] {
        program(source, |s, scope| {
            let text = resolve(s, scope, "Healthy").unwrap();
            for _ in 0..2 {
                for name in order {
                    if name == "Bad" {
                        assert_eq!(
                            resolve(s, scope, name).unwrap_err().code,
                            "E_SCHEDULER_UNSUPPORTED"
                        );
                    } else {
                        assert_eq!(resolve(s, scope, name).unwrap(), text);
                    }
                }
                assert_eq!(
                    resolve(s, scope, "Dependent").unwrap_err().code,
                    "E_SCHEDULER_UNSUPPORTED"
                );
                assert_eq!(s.store.counters.instances, 1);
            }
        });
    }
}

#[test]
fn component_derived_surfaces_reject_missing_and_private_members_without_recreation() {
    for other in ["module Other {}", "module Other {private type Item=Text}"] {
        program(
            &format!(
                "module Provider {{public type Item=Text}} {other} module Need[component C,component D:C.Surface] {{}} create Provider as first create Other as second create Need[first,second] as bad module Test {{alias A=bad;alias Good=Text}}"
            ),
            |s, scope| {
                for _ in 0..2 {
                    assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_CONSTRAINT");
                    assert_eq!(s.store.counters.instances, 2);
                    resolve(s, scope, "Good").unwrap();
                }
            },
        );
    }
    program(
        "module Provider {public type Item=Text} module Need[component C,component D:C.Surface] {} create Provider as provider create Need[provider,provider] as needs module Test {alias A=needs}",
        |s, scope| {
            let first = resolve(s, scope, "A").unwrap();
            assert_eq!(resolve(s, scope, "A").unwrap(), first);
            assert_eq!(s.store.counters.instances, 2);
        },
    );
}
