//! Semantic aliases have one producer; their callers project separate causes.
mod support;
use support::{program, resolve};

#[test]
fn authored_alias_calls_share_one_body_per_semantic_binding() {
    program(
        "alias Identity[type T] = T module Test {
        public alias A=Identity[Integer]; public alias B=Identity[Integer];
        public alias C=Identity[Text]; public alias I=Integer; public alias T=Text
    }",
        |s, scope| {
            let integer = resolve(s, scope, "I").unwrap();
            let text = resolve(s, scope, "T").unwrap();
            let before = s.store.counters.source_alias_bodies;
            assert_eq!(resolve(s, scope, "A").unwrap(), integer);
            assert_eq!(resolve(s, scope, "B").unwrap(), integer);
            assert_eq!(s.store.counters.source_alias_bodies - before, 1);
            assert_eq!(resolve(s, scope, "C").unwrap(), text);
            assert_eq!(s.store.counters.source_alias_bodies - before, 2);
            for name in ["B", "C", "A"] {
                resolve(s, scope, name).unwrap();
            }
            assert_eq!(s.store.counters.source_alias_bodies - before, 2);
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        },
    );
}

#[test]
fn shared_alias_failure_projects_only_the_argument_it_reads() {
    let source = "module Known {}
        alias Missing[module Read, module Unused] = Read.Key
        module Dependent[module M] {public alias Result=Integer}
        specialize[module M] module Dependent[M] requires supports(Missing[M, Known]) {public alias Result=Text}
        module Literal[module M] {public alias Result=Integer}
        specialize[module M] module Literal[M] requires supports(Missing[Known, M]) {public alias Result=Text}
        module Test {public alias D=Dependent[Known].Result; public alias L=Literal[Known].Result; public alias I=Integer}";
    for order in [["D", "L"], ["L", "D"]] {
        program(source, |s, scope| {
            let integer = resolve(s, scope, "I").unwrap();
            for _ in 0..2 {
                for name in order {
                    let result = resolve(s, scope, name);
                    if name == "D" {
                        assert_eq!(result.unwrap(), integer);
                    } else {
                        assert_eq!(result.unwrap_err().code, "E_MEMBER");
                    }
                }
            }
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        });
    }
}

#[test]
fn alias_cycle_waits_on_the_existing_producer_and_leaves_healthy_work_usable() {
    program(
        "module Known {} alias Loop[module X] = Loop[X]
        module Choose[module M] {}
        specialize[module M] module Choose[M] requires supports(Loop[M]) {}
        module Test {public alias A=Choose[Known]; public alias B=Integer}",
        |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_ALIAS_CYCLE");
            assert_eq!(s.store.counters.source_alias_bodies, 1);
            assert!(s.store.counters.retained_stall_passes > 0);
            resolve(s, scope, "B").unwrap();
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        },
    );
}

#[test]
fn shared_alias_results_do_not_share_private_access_permissions() {
    let source = "module Secret {
        private alias Hidden=1;
        public alias Exposed=Secret.Hidden;
        public concept Allowed = supports(Secret.Hidden)
    }
    module Outside[type T] requires supports(Secret.Hidden) {}
    module Test {
        public alias Via=Secret.Exposed; public alias Inside=Secret.Allowed;
        public alias Direct=Secret.Hidden; public alias Probe=Outside[Integer];
        public alias One=1; public alias Yes=true
    }";
    for order in [
        ["Via", "Inside", "Direct", "Probe"],
        ["Direct", "Probe", "Inside", "Via"],
    ] {
        program(source, |s, scope| {
            let one = resolve(s, scope, "One").unwrap();
            let yes = resolve(s, scope, "Yes").unwrap();
            let mut cold = None;
            for _ in 0..2 {
                for name in order {
                    let result = resolve(s, scope, name);
                    match name {
                        "Via" => assert_eq!(result.unwrap(), one),
                        "Inside" => assert_eq!(result.unwrap(), yes),
                        _ => assert_eq!(result.unwrap_err().code, "E_VISIBILITY", "{name}"),
                    }
                }
                if let Some(before) = cold {
                    assert_eq!(s.store.counters.source_alias_bodies, before);
                }
                cold = Some(s.store.counters.source_alias_bodies);
            }
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        });
    }
}

#[test]
fn closed_alias_preserves_captured_member_bindings() {
    let source = "module Box[value N:Integer] {public alias Value=N}
        module Bundle[...Items] {public alias First=Items...[0].Value}
        module Test {
            public alias Instance=Box[7]
            public alias Wrapped=Bundle[Instance]
            public alias Direct=Instance.Value
            public alias Nested=Wrapped.First
            public alias Expected=7
        }";
    for order in [["Direct", "Nested"], ["Nested", "Direct"]] {
        program(source, |s, scope| {
            let expected = resolve(s, scope, "Expected").unwrap();
            for _ in 0..2 {
                for name in order {
                    let actual = resolve(s, scope, name).unwrap();
                    assert_eq!(s.constant_value(actual), s.constant_value(expected));
                }
            }
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        });
    }
}

#[test]
fn enclosing_bindings_respect_each_candidates_rejection_permission() {
    let source = "module TypeKey {public alias Key=Integer}
        module ValueKey {public alias Key=\"key\"}
        module Outer[module M] {
            public module Pick[value N:Integer] {public alias Result=0}
            specialize[value N:Integer] module Pick[N] requires evaluate(M.Key==\"key\") {public alias Result=1}
            public alias Result=Pick[1].Result
        }
        module Use[module M] {public alias Result=Text}
        specialize[module M] module Use[M] requires supports(Outer[M].Result) {public alias Result=Integer}
        module Test {public alias Direct=Outer[TypeKey].Result;public alias Probe=Use[TypeKey].Result;
            public alias Good=Use[ValueKey].Result;public alias I=Integer;public alias T=Text}";
    for order in [["Direct", "Probe", "Good"], ["Good", "Probe", "Direct"]] {
        program(source, |s, scope| {
            let integer = resolve(s, scope, "I").unwrap();
            let text = resolve(s, scope, "T").unwrap();
            for _ in 0..2 {
                for name in order {
                    if name == "Good" {
                        assert_eq!(resolve(s, scope, name).unwrap(), integer);
                    } else if name == "Probe" {
                        // D-25: a transparent member alias retains the cause.
                        // This enclosing probe's M is an actual input; Pick's N
                        // cannot grant permission for its unrelated lexical M.
                        assert_eq!(resolve(s, scope, name).unwrap(), text);
                    } else {
                        assert_eq!(
                            resolve(s, scope, name).unwrap_err().code,
                            "E_CONSTANT_RUNTIME",
                            "{name}"
                        );
                    }
                }
            }
            support::assert_scheduler_roots(s);
        });
    }
}

#[test]
fn selected_owner_reference_aliases_select_the_same_creation_without_permission_leaks() {
    let source = "module Data[public type Item] {} world Root {public create Data[Text] as left public alias left as right public alias right as again private alias left as hidden} create Root as root module Pick[component C] {public alias Item=Integer} specialize[component C] module Pick[C] requires supports(C.right) {public alias Item=Text} create Pick[root] as picked module Test {alias Original=root.left;alias Alias=root.right;alias Again=root.again;alias Private=root.hidden;alias Probe=picked.Item;alias Good=Text}";
    for warm in [false, true] {
        program(source, |s, scope| {
            if warm { resolve(s, scope, "Alias").unwrap(); }
            let before = s.store.counters.instances;
            assert_eq!(resolve(s, scope, "Probe").unwrap_err().code, "E_SCHEDULER_UNSUPPORTED");
            assert_eq!(s.store.counters.instances, before.max(1));
            let selected = resolve(s, scope, "Again").unwrap();
            assert_eq!(resolve(s, scope, "Alias").unwrap(), selected);
            assert_eq!(resolve(s, scope, "Original").unwrap(), selected);
            assert_eq!(s.store.counters.instances, 2);
            let private = resolve(s, scope, "Private").unwrap_err();
            assert_eq!(private.code, "E_VISIBILITY");
            assert!(!private.related.is_empty());
            assert_eq!(resolve(s, scope, "Probe").unwrap_err().code, "E_SCHEDULER_UNSUPPORTED");
            resolve(s, scope, "Good").unwrap();
            assert_eq!(s.store.counters.instances, 2);
            support::assert_scheduler_roots(s);
        });
    }
}

#[test]
fn selected_owner_alias_cycles_still_retire_and_leave_healthy_work_usable() {
    program("module Box {public alias b as a public alias a as b} create Box as box module Test {alias Bad=box.a;alias Good=Text}", |s, scope| {
        for _ in 0..2 {
            assert_eq!(resolve(s, scope, "Bad").unwrap_err().code, "E_ALIAS_CYCLE");
            resolve(s, scope, "Good").unwrap();
        }
        assert_eq!(s.store.counters.instances, 1);
        support::assert_scheduler_roots(s);
    });
}
