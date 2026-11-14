//! Selected component identities and member environments use native source tasks.
mod support;
use garns_resolver::templates::{Category, Term};
use support::{program, resolve};

#[test]
fn module_arguments_project_definitions_and_component_arguments_keep_selection() {
    for invocation in [
        "create Clone[data,data] as copied",
        "module Forward[...Xs] {public create Clone[Xs...] as child} create Forward[data,data] as forwarded",
        "module Defaults[public module Definition=data,public component Existing=data] {public create Definition as fresh} create Defaults[] as copied",
    ] {
        let receiver = if invocation.contains("Forward") {
            "forwarded.child"
        } else {
            "copied"
        };
        program(
            &format!(
                "module Data[public type Item] {{}} module Clone[public module Definition,public component Existing] {{public create Definition as fresh}} create Data[Text] as data {invocation} module Test {{alias Original=data;alias Existing={receiver}.Existing;alias Definition={receiver}.Definition;alias Fresh={receiver}.fresh;alias Item={receiver}.fresh.Item;alias T=Text}}"
            ),
            |s, scope| {
                let original = resolve(s, scope, "Original").unwrap();
                let Term::Component { definition, .. } = *s.store.term(original) else {
                    panic!("original must be a component");
                };
                assert_eq!(resolve(s, scope, "Existing").unwrap(), original);
                assert_eq!(resolve(s, scope, "Definition").unwrap(), definition);
                let fresh = resolve(s, scope, "Fresh").unwrap();
                assert_ne!(fresh, original);
                assert!(
                    matches!(s.store.term(fresh), Term::Component { definition: d, .. } if *d == definition)
                );
                assert_eq!(
                    resolve(s, scope, "Item").unwrap(),
                    resolve(s, scope, "T").unwrap()
                );
                let before = s.store.counters.instances;
                for _ in 0..2 {
                    assert_eq!(resolve(s, scope, "Fresh").unwrap(), fresh);
                    assert_eq!(resolve(s, scope, "Existing").unwrap(), original);
                }
                assert_eq!(s.store.counters.instances, before);
                assert_eq!(before, if invocation.contains("Forward") { 4 } else { 3 });
                support::assert_scheduler_roots(s);
            },
        );
    }
}

#[test]
fn module_projection_retains_nested_definition_lexical_type_captures() {
    program(
        "module Outer[type T] {public module Data {public alias Item=T} public create Data as data} module Clone[public module Definition,public component Existing] {public create Definition as fresh} create Outer[Text] as east create Outer[Integer] as west create Clone[east.data,east.data] as a create Clone[west.data,west.data] as b module Test {alias A=a.fresh.Item;alias B=b.fresh.Item;alias AT=a.Definition.Item;alias BT=b.Definition.Item;alias AE=a.Existing;alias BE=b.Existing;alias EO=east.data;alias WO=west.data;alias T=Text;alias I=Integer}",
        |s, scope| {
            for _ in 0..2 {
                for (name, expected) in [
                    ("A", "T"),
                    ("B", "I"),
                    ("AT", "T"),
                    ("BT", "I"),
                    ("AE", "EO"),
                    ("BE", "WO"),
                ] {
                    assert_eq!(
                        resolve(s, scope, name).unwrap(),
                        resolve(s, scope, expected).unwrap()
                    );
                }
            }
            assert_eq!(s.store.counters.instances, 8);
            support::assert_scheduler_roots(s);
        },
    );
}

#[test]
fn module_projection_preserves_read_only_effect_boundaries_and_error_recovery() {
    for warm_first in [false, true] {
        program(
            "module Data {} create Data as data module Clone[public module Definition=data] {public create Definition as fresh} module Pick[type T] {} specialize[type T] module Pick[T] requires supports(Clone[]) {} create Clone[] as copied alias Hidden=Clone[] module Test {alias Probe=Pick[Integer];alias HiddenAlias=Hidden;alias Real=data;alias Fresh=copied.fresh;alias Good=Text}",
            |s, scope| {
                if warm_first {
                    resolve(s, scope, "Real").unwrap();
                }
                for _ in 0..2 {
                    for name in ["Probe", "HiddenAlias"] {
                        let before = s.store.counters.instances;
                        assert_eq!(
                            resolve(s, scope, name).unwrap_err().code,
                            "E_SCHEDULER_UNSUPPORTED"
                        );
                        assert_eq!(s.store.counters.instances, before);
                        resolve(s, scope, "Good").unwrap();
                    }
                    let fresh = resolve(s, scope, "Fresh").unwrap();
                    assert_ne!(fresh, resolve(s, scope, "Real").unwrap());
                    assert_eq!(s.store.counters.instances, 3);
                }
                support::assert_scheduler_roots(s);
            },
        );
    }
}

#[test]
fn known_module_prefix_of_pending_binding_uses_projected_definition() {
    for (formal, known) in [("component M", "M"), ("...Xs", "Xs...")] {
        program(
            &format!(
                "module Data {{}} create Data as data module Need[module M,...Ys] {{}} module Forward[{formal}] {{public module Pending[...Tail] {{public alias Result=Need[{known},Tail...]}}}} create Forward[data] as forwarded module Test {{alias Original=data;alias Pending=forwarded.Pending.Result;alias Closed=forwarded.Pending[].Result}}"
            ),
            |s, scope| {
                let original = resolve(s, scope, "Original").unwrap();
                let Term::Component { definition, .. } = *s.store.term(original) else {
                    panic!("original must be a component");
                };
                let pending = resolve(s, scope, "Pending").unwrap();
                let Term::PendingApplication { segments, .. } = s.store.term(pending) else {
                    panic!(
                        "expected pending application, got {:?}",
                        s.store.term(pending)
                    );
                };
                let garns_resolver::templates::Segment::Known(prefix) = segments[0] else {
                    panic!("expected known prefix");
                };
                assert_eq!(s.store.element(prefix, 0), Some(definition));
                let closed = resolve(s, scope, "Closed").unwrap();
                let Term::Application { arguments, .. } = *s.store.term(closed) else {
                    panic!("expected closed application");
                };
                assert_eq!(s.store.element(arguments, 0), Some(definition));
                assert_eq!(resolve(s, scope, "Pending").unwrap(), pending);
                assert_eq!(s.store.counters.instances, 2);
                support::assert_scheduler_roots(s);
            },
        );
    }
}

#[test]
fn projected_module_arguments_keep_candidate_member_causality_and_privacy() {
    for (member, expected) in [
        ("public alias Item=Text", "T"),
        ("", "I"),
        ("private alias Item=Text", "I"),
    ] {
        program(
            &format!(
                "module Provider {{{member}}} create Provider as provider module Pick[module M] {{public alias Item=Integer}} specialize[module M] module Pick[M] requires supports(M.Item) {{public alias Item=Text}} create Pick[provider] as chosen module Test {{alias A=chosen.Item;alias I=Integer;alias T=Text}}"
            ),
            |s, scope| {
                for _ in 0..2 {
                    assert_eq!(
                        resolve(s, scope, "A").unwrap(),
                        resolve(s, scope, expected).unwrap()
                    );
                }
                assert_eq!(s.store.counters.instances, 2);
                support::assert_scheduler_roots(s);
            },
        );
    }
}

#[test]
fn module_projection_reuses_shared_definitions_with_linear_wide_creation_work() {
    let mut previous = None;
    for width in [8, 16, 32] {
        let creations = (0..width)
            .map(|index| format!("create Clone[data] as c{index} "))
            .collect::<String>();
        let aliases = (0..width)
            .map(|index| format!("alias A{index}=c{index}.fresh;"))
            .collect::<String>();
        program(
            &format!(
                "module Data {{}} module Clone[module M] {{public create M as fresh}} create Data as data {creations} module Test {{{aliases}}}"
            ),
            |s, scope| {
                let mut values = std::collections::BTreeSet::new();
                for index in 0..width {
                    assert!(values.insert(resolve(s, scope, &format!("A{index}")).unwrap()));
                }
                assert_eq!(s.store.counters.instances, 2 * width + 1);
                let work = [
                    s.store.counters.retained_tasks,
                    s.uses.retained_records(),
                    s.store.pack_work().stored_elements,
                    s.uses.pack_work().stored_elements,
                ];
                if let Some(previous) = previous {
                    for (now, before) in work.into_iter().zip(previous) {
                        assert!(
                            now <= 3 * before + 64,
                            "wide projection grew from {before} to {now}"
                        );
                    }
                }
                previous = Some(work);
                support::assert_scheduler_roots(s);
            },
        );
    }
}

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

#[test]
fn causal_surface_routes_release_host_borrows_before_projecting_uses() {
    let source = "module Contract {public type Item=Text} module Provider {public type Item=Text} module Empty {} module Need[module M:Contract.Surface] {} module NeedComponent[component C:Contract.Surface] {} create Need[Provider] as ordinary create Provider as provider create NeedComponent[provider] as selected create Need[Empty] as bad module Pick[module M] {public alias Result=Integer} specialize[module M] module Pick[M] requires supports(Need[M]) {public alias Result=Text} alias PublicSurface=Contract.Surface module Test {alias O=ordinary;alias C=selected;alias P=Pick[Provider].Result;alias A=PublicSurface;alias Bad=bad;alias T=Text}";
    for order in [["O", "C", "P", "A"], ["A", "P", "C", "O"]] {
        program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    let value =
                        resolve(s, scope, name).unwrap_or_else(|error| panic!("{name}: {error:?}"));
                    if name == "P" {
                        let text = resolve(s, scope, "T").unwrap();
                        assert!(s.store.equivalent(value, text));
                    }
                    if name == "A" {
                        assert!(matches!(s.store.term(value), Term::Surface(_)));
                    }
                }
                let error = resolve(s, scope, "Bad").unwrap_err();
                assert_eq!(error.code, "E_CONSTRAINT", "{error:?}");
            }
            assert_eq!(s.store.counters.instances, 3);
            support::assert_scheduler_roots(s);
        });
    }
}

#[test]
fn null_actuals_use_declared_kind_admission_without_becoming_constants() {
    program(
        "module Types[type T] {} module Values[value N] {} module Lists[type T] {} create Types[null] as badType create Values[null] as badValue create Lists[list[null]] as badList module Test {alias T=badType;alias V=badValue;alias L=badList;alias Good=Text}",
        |s, scope| {
            for _ in 0..2 {
                for (name, code) in [
                    ("T", "E_ARGUMENT_KIND"),
                    ("V", "E_CONSTANT_UNSUPPORTED"),
                    ("L", "E_ARGUMENT_KIND"),
                ] {
                    assert_eq!(resolve(s, scope, name).unwrap_err().code, code);
                    resolve(s, scope, "Good").unwrap();
                }
            }
            assert_eq!(s.store.counters.instances, 0);
            support::assert_scheduler_roots(s);
        },
    );
}

#[test]
fn external_identity_key_has_a_real_field_origin_and_selected_owner() {
    program(
        "module Data {public extern resource R {identity Text}} create Data as east create Data as west module Test {alias A=east.R.key;alias B=west.R.key;alias I=identity[east.R].key}",
        |s, scope| {
            let east = resolve(s, scope, "A").unwrap();
            let west = resolve(s, scope, "B").unwrap();
            assert_ne!(east, west);
            assert_eq!(resolve(s, scope, "I").unwrap(), east);
            let Term::ContextualField { referent, owner } = *s.store.term(east) else {
                panic!("key has no selected owner");
            };
            let Term::ContextualField {
                owner: other_owner, ..
            } = *s.store.term(west)
            else {
                panic!("second key has no owner");
            };
            assert!(!s.store.equivalent(owner, other_owner));
            let Term::Bound { symbol, .. } = *s.store.term(referent) else {
                panic!("key has no field declaration");
            };
            let field = s.core.symbol(symbol);
            assert_eq!(field.name, "key");
            assert_eq!(
                field.kind(),
                garns_resolver::declarations::kinds::Kind::Field
            );
            assert_eq!(
                field.visibility,
                garns_resolver::declarations::kinds::Visibility::Public
            );
            assert_eq!(
                garns_resolver::cst::first_text(field.origin.node().unwrap()),
                Some("identity")
            );
            assert!(field.declaration().unwrap().declared_type.is_some());
            assert_eq!(s.store.counters.instances, 2);
            support::assert_scheduler_roots(s);
        },
    );
}

#[test]
fn signature_metadata_defers_creation_constraints_but_demanded_slots_keep_effect_mode() {
    program(
        "module Data {public record Row {id:Text} public resource R of Row {identity(id) supplied} public type Link=identity[R]} create Data as a create Data as b module Need[type T:a.Link] {} create Need[a.Link] as good create Need[b.Link] as bad module Pick[type X] {} specialize[type X] module Pick[X] requires supports(Need[a.Link]) {} alias Hidden=Need[a.Link] module Test {alias Good=good;alias Bad=bad;alias Probe=Pick[Text];alias HiddenAlias=Hidden;alias Healthy=Text}",
        |s, scope| {
            assert_eq!(s.store.counters.instances, 0);
            for name in ["Probe", "HiddenAlias"] {
                assert_eq!(
                    resolve(s, scope, name).unwrap_err().code,
                    "E_SCHEDULER_UNSUPPORTED"
                );
                assert_eq!(s.store.counters.instances, 0);
            }
            let good = resolve(s, scope, "Good").unwrap();
            for _ in 0..2 {
                assert_eq!(resolve(s, scope, "Good").unwrap(), good);
                assert_eq!(resolve(s, scope, "Bad").unwrap_err().code, "E_CONSTRAINT");
                let before = s.store.counters.instances;
                for name in ["Probe", "HiddenAlias"] {
                    assert_eq!(
                        resolve(s, scope, name).unwrap_err().code,
                        "E_SCHEDULER_UNSUPPORTED"
                    );
                    assert_eq!(s.store.counters.instances, before);
                }
                resolve(s, scope, "Healthy").unwrap();
            }
            assert_eq!(s.store.counters.instances, 3);
            support::assert_scheduler_roots(s);
        },
    );
}

#[test]
fn required_runtime_values_cannot_bind_constant_formals() {
    program(
        "module App {requires value supplied:Integer module Box[value N:Integer] {} public create Box[supplied] as box} create App as app module Test {alias Bad=app.box;alias Good=Text}",
        |s, scope| {
            for _ in 0..2 {
                let error = resolve(s, scope, "Bad").unwrap_err();
                assert_eq!(error.code, "E_CONSTANT_RUNTIME", "{error:?}");
                resolve(s, scope, "Good").unwrap();
                assert_eq!(s.store.counters.instances, 1);
            }
        },
    );
}

#[test]
fn nominal_intent_constraints_follow_declared_carriers_without_evaluating_refinements() {
    program(
        "module D {public intent Positive:Integer requires $>0 public intent More:Positive} module M[type T:D.Positive] {} create M[D.More] as good create M[Integer] as bad module Test {alias Good=good;alias Bad=bad;alias Healthy=Text}",
        |s, scope| {
            for _ in 0..2 {
                resolve(s, scope, "Good").unwrap();
                assert_eq!(resolve(s, scope, "Bad").unwrap_err().code, "E_CONSTRAINT");
                resolve(s, scope, "Healthy").unwrap();
            }
        },
    );
    program(
        "module D {public intent Loop:Loop} module M[type T:D.Loop] {} create M[Integer] as bad module Test {alias Bad=bad;alias Healthy=Text}",
        |s, scope| {
            assert_eq!(resolve(s, scope, "Bad").unwrap_err().code, "E_CONSTRAINT");
            resolve(s, scope, "Healthy").unwrap();
        },
    );
}

#[test]
fn module_surfaces_admit_actual_resource_and_callable_contracts() {
    let source = "module Data {public record Shape {id:Text} public resource R of Shape {identity(id) supplied}} module M[component D:Data.Surface,target T:D.R] {} create Data as left create Data as right create M[left,left.R] as good create M[left,right.R] as bad module Test {alias Good=good;alias Bad=bad;alias Surface=left.Surface;alias Twice=left.Surface.Surface;alias Definition=Data.Surface;alias DefinitionTwice=Data.Surface.Surface;alias Healthy=Text}";
    program(source, |s, scope| {
        for _ in 0..2 {
            assert_eq!(
                resolve(s, scope, "Surface").unwrap(),
                resolve(s, scope, "Twice").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "Definition").unwrap(),
                resolve(s, scope, "DefinitionTwice").unwrap()
            );
            resolve(s, scope, "Good").unwrap();
            assert_eq!(resolve(s, scope, "Bad").unwrap_err().code, "E_CONSTRAINT");
            resolve(s, scope, "Healthy").unwrap();
        }
    });
    for (parameter, expected) in [("Text", None), ("Integer", Some("E_CONSTRAINT"))] {
        program(
            &format!(
                "module Required {{public policy P(x:Text):true}} module Provider {{public policy P(y:{parameter}):false}} module Need[module M:Required.Surface] {{}} create Need[Provider] as chosen module Test {{alias Actual=chosen;alias Healthy=Text}}"
            ),
            |s, scope| {
                let actual = resolve(s, scope, "Actual");
                if let Some(code) = expected {
                    assert_eq!(actual.unwrap_err().code, code);
                } else {
                    actual.unwrap();
                }
                resolve(s, scope, "Healthy").unwrap();
            },
        );
    }
}

#[test]
fn contextual_fields_retain_exact_resource_owner_and_canonical_declared_environment() {
    program(
        "module Data[public type T] {public record Detail {value:Integer} public record Row {id:T detail:Detail} public resource First of Row {identity(id) supplied} public resource Second of Row {identity(id) supplied}} create Data[Text] as data module Test {alias First=data.First.id;alias Again=data.First.id;alias Second=data.Second.id;alias Canonical=data.Row.id;alias Nested=data.First.detail.value;alias Detail=data.Detail.value;alias Constraint=data.First.IdentityRole}",
        |s, scope| {
            let first = resolve(s, scope, "First").unwrap();
            let again = resolve(s, scope, "Again").unwrap();
            let second = resolve(s, scope, "Second").unwrap();
            let canonical = resolve(s, scope, "Canonical").unwrap();
            let (field, owner) = match s.store.term(first) {
                Term::ContextualField { referent, owner } => (*referent, *owner),
                other => panic!("expected owner-aware field, got {other:?}"),
            };
            assert_eq!(first, again);
            assert!(s.store.equivalent(field, canonical));
            assert_ne!(first, second);
            let (other_field, other_owner) = match s.store.term(second) {
                Term::ContextualField { referent, owner } => (*referent, *owner),
                _ => panic!("contextual second field"),
            };
            assert!(s.store.equivalent(field, other_field));
            assert!(!s.store.equivalent(owner, other_owner));
            let nested = resolve(s, scope, "Nested").unwrap();
            let detail = resolve(s, scope, "Detail").unwrap();
            assert!(s.store.equivalent(nested, detail));
            assert!(!matches!(
                s.store.term(nested),
                Term::ContextualField { .. }
            ));
            let role = resolve(s, scope, "Constraint").unwrap();
            assert!(
                matches!(s.store.term(role),Term::IdentityRole{owner:actual} if s.store.equivalent(*actual,owner))
            );
        },
    );
}

#[test]
fn identity_role_constraints_keep_selected_owner_through_aliases_and_carriers() {
    program(
        "module Data {public intent Link:identity[Other] public record Row {id:Text direct:identity[Other] maybe:optional[identity[Other]] nominal:Link} public resource First of Row {identity(id) supplied} public resource Second of Row {identity(id) supplied} public resource Other of Row {identity(id) supplied}} create Data as data module Borrow[component D] {public alias field=D.First.direct public alias again=field} create Borrow[data] as borrowed module Need[target R:resource,role P:R.IdentityRole] {} create Need[data.First,data.First.direct] as good create Need[data.First,data.First.maybe] as optionalGood create Need[data.First,data.First.nominal] as nominalGood create Need[data.First,borrowed.again] as aliasGood create Need[data.First,data.Second.direct] as wrongOwner create Need[data.First,data.First.id] as wrongType module Test {alias Good=good;alias Optional=optionalGood;alias Nominal=nominalGood;alias Alias=aliasGood;alias Owner=wrongOwner;alias Type=wrongType;alias A=borrowed.field;alias B=borrowed.again;alias Healthy=Text}",
        |s, scope| {
            for _ in 0..2 {
                for name in ["Good", "Optional", "Nominal", "Alias"] {
                    resolve(s, scope, name).unwrap();
                }
                for name in ["Owner", "Type"] {
                    let error = resolve(s, scope, name).unwrap_err();
                    assert_eq!(error.code, "E_CONSTRAINT", "{name}: {error:?}");
                }
                let a = resolve(s, scope, "A").unwrap();
                let b = resolve(s, scope, "B").unwrap();
                assert!(s.store.equivalent(a, b));
                resolve(s, scope, "Healthy").unwrap();
            }
        },
    );
}

#[test]
fn identity_role_target_reads_the_declared_carrier_instead_of_the_field_owner() {
    program(
        "module Data {public intent Link:identity[Other] public record Row {id:Text direct:identity[Other] maybe:optional[identity[Other]] nominal:Link} public resource First of Row {identity(id) supplied} public resource Other of Row {identity(id) supplied} public extern resource External {identity identity[Other]}} create Data as data module TargetOf[target R:resource,role P:R.IdentityRole] {public alias Value=IdentityRoleTarget(P)} create TargetOf[data.First,data.First.direct] as targetOf module Test {alias Abstract=TargetOf.Value;alias Bound=targetOf.Value;alias Direct=IdentityRoleTarget(data.First.direct);alias Maybe=IdentityRoleTarget(data.First.maybe);alias Nominal=IdentityRoleTarget(data.First.nominal);alias Key=IdentityRoleTarget(data.External.key);alias Expected=data.Other;alias Wrong=IdentityRoleTarget(data.First.id);alias Healthy=Text}",
        |s, scope| {
            for _ in 0..2 {
                let expected = resolve(s, scope, "Expected").unwrap();
                let pending = resolve(s, scope, "Abstract").unwrap();
                assert!(matches!(
                    s.store.term(pending),
                    Term::PendingApplication { .. }
                ));
                assert!(s.store.contains_dependent(pending));
                for name in ["Bound", "Direct", "Maybe", "Nominal", "Key"] {
                    let actual = resolve(s, scope, name).unwrap();
                    assert!(
                        s.store.equivalent(actual, expected),
                        "{name}: {:?}",
                        s.store.term(actual)
                    );
                }
                assert_eq!(
                    resolve(s, scope, "Wrong").unwrap_err().code,
                    "E_ROLE_TARGET"
                );
                resolve(s, scope, "Healthy").unwrap();
            }
        },
    );
}

#[test]
fn row_and_context_policy_constraints_use_authored_parameter_types() {
    program(
        "module Data {public record Row{id:Text} public resource R of Row{identity(id) supplied} public policy Good(r:identity[R]):true public policy Wrong(r:Text):true public policy Context(s:Text):true} create Data as data module Need[policy P:row(data.R)] {} module ContextNeed[policy P:context(Text)] {} create Need[data.Good] as good create Need[data.Wrong] as wrong create ContextNeed[data.Context] as contextGood create ContextNeed[data.Good] as contextWrong module Test {alias Good=good;alias Wrong=wrong;alias Context=contextGood;alias ContextWrong=contextWrong;alias Constructor=row(data.R);alias Healthy=Text}",
        |s, scope| {
            for _ in 0..2 {
                for name in ["Good", "Context", "Constructor"] {
                    resolve(s, scope, name).unwrap();
                }
                for name in ["Wrong", "ContextWrong"] {
                    let error = resolve(s, scope, name).unwrap_err();
                    assert_eq!(error.code, "E_CONSTRAINT", "{name}: {error:?}");
                }
                resolve(s, scope, "Healthy").unwrap();
            }
        },
    );
}

#[test]
fn authored_structural_types_have_real_fields_and_scheduled_nested_type_checks() {
    program(
        "module EmptyNeed[type T:{}] {} module Need[type T:{id:Text}] {} module Models{public record Good{id:Text} public record Wrong{id:Integer} public type Anonymous={id:Text}} create EmptyNeed[Models.Good] as emptyGood create Need[Models.Good] as good create Need[Models.Anonymous] as anonymous create Need[Models.Wrong] as wrong module Data[type T]{public type Shape={id:T nested:{value:Text}}} create Data[Text] as east create Data[Integer] as west module Test {alias EmptyGood=emptyGood;alias Empty={};alias EmptyAgain=Empty;alias EmptyMissing=Empty.NotHere;alias Good=good;alias Anonymous=anonymous;alias Wrong=wrong;alias E=east.Shape.id;alias W=west.Shape.id;alias Missing={nested:{value:Unavailable}};alias Healthy=Text}",
        |s, scope| {
            for _ in 0..2 {
                resolve(s, scope, "EmptyGood").unwrap();
                assert_eq!(
                    resolve(s, scope, "Empty").unwrap(),
                    resolve(s, scope, "EmptyAgain").unwrap()
                );
                assert_eq!(
                    resolve(s, scope, "EmptyMissing").unwrap_err().code,
                    "E_MEMBER"
                );
                resolve(s, scope, "Good").unwrap();
                resolve(s, scope, "Anonymous").unwrap();
                let error = resolve(s, scope, "Wrong").unwrap_err();
                assert_eq!(error.code, "E_CONSTRAINT", "{error:?}");
                let east = resolve(s, scope, "E").unwrap();
                let west = resolve(s, scope, "W").unwrap();
                assert!(!s.store.equivalent(east, west));
                let Term::Bound { symbol: a, .. } = *s.store.term(east) else {
                    panic!("actual anonymous field");
                };
                let Term::Bound { symbol: b, .. } = *s.store.term(west) else {
                    panic!("actual anonymous field");
                };
                assert_eq!(a, b);
                assert_eq!(
                    s.core.symbol(a).kind(),
                    garns_resolver::declarations::kinds::Kind::Field
                );
                let error = resolve(s, scope, "Missing").unwrap_err();
                assert_eq!(error.code, "E_NAME", "{error:?}");
                resolve(s, scope, "Healthy").unwrap();
            }
        },
    );
}
