//! Semantic aliases have one producer; their callers project separate causes.
mod support;
use garns_resolver::templates::Session;
use support::{program, resolve};

fn execution(s: &mut Session<'_>) -> (u64, u64) {
    let runtime = s.metrics().1;
    (runtime.unique_tasks, runtime.polls)
}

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
            assert_eq!(resolve(s, scope, "A").unwrap(), integer);
            assert_eq!(resolve(s, scope, "B").unwrap(), integer);
            assert_eq!(resolve(s, scope, "C").unwrap(), text);
            let cold = execution(s);
            for name in ["B", "C", "A"] {
                resolve(s, scope, name).unwrap();
            }
            assert_eq!(execution(s), cold);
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
            assert!(s.metrics().1.stall_passes > 0);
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
                let work = execution(s);
                if let Some(first) = cold.replace(work) {
                    assert_eq!(work, first);
                }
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
fn protected_access_depends_on_requester_even_with_a_fixed_receiver() {
    let source = "module A[type T] {protected type P=Integer}
        specialize module A[Text] {protected type P=Text}
        module B[type U] inherits A[U] {public type X=A[Text].P}
        module Test {
            public alias Yes=B[Text].X
            public alias No=B[Integer].X
            public alias External=A[Text].P
        }";
    for order in [["Yes", "No", "External"], ["External", "No", "Yes"]] {
        program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    let result = resolve(s, scope, name);
                    if name == "Yes" {
                        result.unwrap();
                    } else {
                        assert_eq!(result.unwrap_err().code, "E_VISIBILITY", "{name}");
                    }
                }
            }
        });
    }
}
