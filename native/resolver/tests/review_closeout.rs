mod support;
use garns_resolver::cst::after_token;
use garns_resolver::declarations::model::{Diagnostic, ScopeId};
use garns_resolver::templates::{Session, TermId};
fn scheduled(s: &mut Session<'_>, scope: ScopeId, name: &str) -> Result<TermId, Diagnostic> {
    let v = s.core.symbol(s.core.names(scope).get(name).unwrap());
    let rhs = after_token(v.origin.node().unwrap(), "=").unwrap();
    s.resolve_scheduled(rhs, v.members().unwrap(), s.store.empty_environment())
        .map(|t| s.store.unalias(t))
}
fn pattern(source: &str) {
    for reverse in [false, true] {
        support::program(source, |s, scope| {
            let mut names = ["Actual", "Normal", "A", "Wanted"];
            if reverse {
                names.reverse();
            }
            for _ in 0..2 {
                let mut values = std::collections::BTreeMap::new();
                for name in names {
                    values.insert(name, scheduled(s, scope, name).unwrap());
                }
                assert_eq!(
                    values["Actual"], values["Normal"],
                    "ordinary forwarding control"
                );
                assert_eq!(
                    values["A"], values["Wanted"],
                    "pattern and ordinary completion must agree"
                );
            }
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        });
    }
}
#[test]
fn family_pattern_with_variadic_actual() {
    pattern(
        "module Base {} module V[...Xs] {}
        alias Build[module F[module X=Base]]=F[]
        module Pick[module M] {public alias Result=Integer}
        specialize module Pick[Build[V]] {public alias Result=Text}
        module Test {public alias Actual=V[Base];public alias Normal=Build[V];
            public alias A=Pick[V[Base]].Result;public alias Wanted=Text}",
    );
}
#[test]
fn family_pattern_with_extra_defaults() {
    pattern(
        "module Base {} module Other {} module V[module X,module Y=Other] {}
        alias Build[module F[module X=Base]]=F[]
        module Pick[module M] {public alias Result=Integer}
        specialize module Pick[Build[V]] {public alias Result=Text}
        module Test {public alias Actual=V[Base,Other];public alias Normal=Build[V];
            public alias A=Pick[V[Base,Other]].Result;public alias Wanted=Text}",
    );
}
#[test]
fn pending_tail_must_not_hide_known_wrong_prefix_type() {
    support::program("module Need[value X:Integer,...Ys] {}
        module Open[...Xs] {public alias Bad=Need[\"bad\",Xs...];public alias Good=Need[1,Xs...]}
        module Test {public alias Bad=Open.Bad;public alias Good=Open.Good;public alias BoundBad=Open[].Bad}", |s,scope| {
            let good=scheduled(s,scope,"Good").unwrap();
            assert!(s.store.contains_dependent(good));
            assert_eq!(scheduled(s,scope,"BoundBad").unwrap_err().code,"E_CONSTANT_OPERAND_TYPE");
            let bad=scheduled(s,scope,"Bad");
            assert!(s.route_audit.root.is_empty());assert!(s.route_audit.in_task.is_empty());
            assert_eq!(bad.unwrap_err().code,"E_CONSTANT_OPERAND_TYPE");
        });
}
#[test]
fn same_named_type_members_are_distinct_constraints() {
    support::program("module Root {public type A=Integer;public type B=Text}
        module Pick[...Xs];
        specialize[value A:Root.A] module Pick[A] {public alias Result=Integer}
        specialize[value B:Root.B] module Pick[B] {public alias Result=Text}
        module Test {public alias A=Pick[42].Result;public alias B=Pick[\"x\"].Result;public alias I=Integer;public alias T=Text}", |s,scope| {
            let a=scheduled(s,scope,"A").unwrap();let i=scheduled(s,scope,"I").unwrap();assert_eq!(a,i);
            let b=scheduled(s,scope,"B").unwrap();let t=scheduled(s,scope,"T").unwrap();assert_eq!(b,t);
            assert!(s.route_audit.root.is_empty());assert!(s.route_audit.in_task.is_empty());
        });
}

#[test]
fn private_surface_members_must_not_depend_on_request_scope() {
    let source="module Shape[type T] {public type Item=T}
        module Outer[type X] {private type Item=X;
            public module Check[module M[type V]:Shape[V].Surface] {public alias Result=M[Integer]}
            public alias Checked=Check[Outer].Result
            public alias Own=Outer[Integer].Item
        }
        module Global[module M[type V]:Shape[V].Surface] {public alias Result=M[Integer]}
        module Public[type X] {public type Item=X}
        module Test {public alias Inside=Outer[Integer].Checked;public alias Outside=Global[Outer].Result;
            public alias Allowed=Outer[Integer].Own;public alias Wanted=Integer;public alias PublicOK=Global[Public].Result}";
    let mut failures = Vec::new();
    for order in [["Inside", "Outside"], ["Outside", "Inside"]] {
        support::program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    let result = scheduled(s, scope, name);
                    eprintln!("order={order:?} {name}={result:?}");
                    assert!(s.route_audit.root.is_empty());
                    assert!(s.route_audit.in_task.is_empty());
                    if !matches!(result,Err(ref e) if e.code=="E_FAMILY_RESULT_SURFACE") {
                        failures.push(format!("order={order:?} {name}={result:?}"));
                    }
                }
                let allowed = scheduled(s, scope, "Allowed").unwrap();
                let wanted = scheduled(s, scope, "Wanted").unwrap();
                assert!(s.store.equivalent(allowed, wanted));
                scheduled(s, scope, "PublicOK").unwrap();
            }
        });
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn supplied_family_extra_defaults_keep_dependency_and_value_context() {
    for (parameters, actual) in [
        ("module X,module Y=X", "Base,Base"),
        ("module X,value N:Integer=1+2", "Base,3"),
        ("module X,value Ns:list[Integer]=[]", "Base,[]"),
        (
            "module X,type T=Integer,value Ns:list[T]=[]",
            "Base,Integer,[]",
        ),
    ] {
        pattern(&format!(
            "module Base {{}} module V[{parameters}] {{}}
            alias Build[module F[module X=Base]]=F[]
            module Pick[module M] {{public alias Result=Integer}}
            specialize module Pick[Build[V]] {{public alias Result=Text}}
            module Test {{public alias Actual=V[{actual}];public alias Normal=Build[V];
                public alias A=Pick[V[{actual}]].Result;public alias Wanted=Text}}"
        ));
    }
}

#[test]
fn supplied_variadic_family_accepts_a_formal_fixed_default_and_empty_pack() {
    pattern(
        "module Base {} module V[...Xs] {}
        alias Build[module F[module X=Base,...Ys]]=F[]
        module Pick[module M] {public alias Result=Integer}
        specialize module Pick[Build[V]] {public alias Result=Text}
        module Test {public alias Actual=V[Base];public alias Normal=Build[V];
            public alias A=Pick[V[Base]].Result;public alias Wanted=Text}",
    );
}

#[test]
fn supplied_family_patterns_keep_deduced_variables_when_rebound() {
    pattern(
        "module Base {} module V[...Xs] {}
        alias Build[module T,module F[module X=T]]=F[]
        module Pick[module T,module M] {public alias Result=Integer}
        specialize[module T] module Pick[T,Build[T,V]] {public alias Result=Text}
        module Test {public alias Actual=V[Base];public alias Normal=Build[Base,V];
            public alias A=Pick[Base,V[Base]].Result;public alias Wanted=Text}",
    );
}

#[test]
fn pending_prefix_uses_slot_context_without_guessing_suffix_positions() {
    let source = r#"module Need[value X:Integer,...Ys] {}
        module Typed[type T,value X:T,...Ys] {}
        module Lists[value X:list[Integer],...Ys] {}
        module Defaults[value X:Integer,value N:Integer=1/0,...Ys] {}
        module Auto[...Xs] {} module Takes[module M,...Ys] {}
        module Open[...Xs] {
            public alias Bad=Need["bad",Xs...]
            public alias TypedBad=Typed[Integer,"bad",Xs...]
            public alias Good=Need[1,Xs...]
            public alias TypedGood=Typed[Integer,1,Xs...]
            public alias Empty=Lists[[],Xs...]
            public alias Opaque=Need[Xs...,"bad"]
            public alias DefaultPending=Defaults[1,Xs...]
            public alias ModulePending=Takes[Auto,Xs...]
        }
        module Captured[...Xs] {public module Inner[...Ys] {public alias A=Need[Xs...,Ys...]}}
        module Test {
            public alias Bad=Open.Bad;public alias TypedBad=Open.TypedBad;
            public alias Good=Open.Good;public alias TypedGood=Open.TypedGood;
            public alias Empty=Open.Empty;public alias Opaque=Open.Opaque;
            public alias DefaultPending=Open.DefaultPending;public alias ModulePending=Open.ModulePending;
            public alias CapturedBad=Captured["bad"].Inner.A
        }"#;
    for reverse in [false, true] {
        support::program(source, |s, scope| {
            let mut names = [
                "Bad",
                "TypedBad",
                "CapturedBad",
                "Good",
                "TypedGood",
                "Empty",
                "Opaque",
                "DefaultPending",
                "ModulePending",
            ];
            if reverse {
                names.reverse();
            }
            for _ in 0..2 {
                for name in names {
                    let result = scheduled(s, scope, name);
                    if matches!(name, "Bad" | "TypedBad" | "CapturedBad") {
                        assert_eq!(
                            result.unwrap_err().code,
                            "E_CONSTANT_OPERAND_TYPE",
                            "{name}"
                        );
                    } else {
                        let term = result.unwrap_or_else(|e| panic!("{name}: {e:?}"));
                        assert!(s.store.contains_dependent(term), "{name}");
                    }
                }
            }
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        });
    }
}
