//! Outcome-1 goldens enter at the authored RHS. Every dependency must execute
//! in the existing scheduler, including registration and type-valued aliases.
#[path = "support/graph_golden.rs"]
mod graph_golden;
mod support;
use garns_resolver::cst::after_token;
use garns_resolver::declarations::model::ScopeId;
use garns_resolver::templates::{Session, TermId};

fn scheduled(s: &mut Session<'_>, scope: ScopeId, name: &str) -> TermId {
    let view = s.core.symbol(s.core.names(scope).get(name).unwrap());
    let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
    let term = s
        .resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
        .unwrap();
    s.store.unalias(term)
}

fn check_warm_read(s: &mut Session<'_>, scope: ScopeId, name: &str, expected: TermId) {
    let entries = s.route_audit.scheduler.get("entry").copied();
    let (cold, before, _) = s.metrics();
    assert_eq!(scheduled(s, scope, name), expected);
    let (warm, after, _) = s.metrics();
    assert_eq!(s.route_audit.scheduler.get("entry").copied(), entries);
    assert_eq!(after.unique_tasks, before.unique_tasks);
    assert_eq!(after.polls, before.polls);
    assert_eq!(warm.work.matcher_steps, cold.work.matcher_steps);
    assert_eq!(warm.work.ordering_pairs, cold.work.ordering_pairs);
}

#[test]
fn peeling_enters_and_finishes_in_the_scheduler() {
    let source = include_str!("data/templates/peeling.garns");
    graph_golden::check(
        source,
        &[&["Test", "empty"], &["Test", "many"]],
        "templates/peeling.resolved.garns.json",
    );
    for reverse in [false, true] {
        support::program(source, move |s, scope| {
            let names = if reverse {
                ["many", "empty"]
            } else {
                ["empty", "many"]
            };
            let expected = s.core.lookup("Integer", scope).unwrap();
            for _ in 0..2 {
                for name in names {
                    let value = scheduled(s, scope, name);
                    assert!(
                        matches!(s.store.term(value), garns_resolver::templates::Term::Nominal { symbol, .. } if *symbol == expected)
                    );
                }
            }
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
            assert!(s.metrics().1.unique_tasks > 0);
            assert_eq!(
                s.route_audit.scheduler.get("entry").copied(),
                Some(2),
                "only the two cold roots enter the scheduler"
            );
        });
    }
}

#[test]
fn forwarding_and_zip_enter_and_finish_in_the_scheduler() {
    graph_golden::check(
        include_str!("data/templates/expansions.garns"),
        &[
            &["Test", "forward"],
            &["Test", "zip"],
            &["Test", "empty"],
            &["Test", "captured_family"],
            &["Test", "captured_application"],
        ],
        "templates/expansions.resolved.garns.json",
    );
}

#[test]
fn early_review_regressions_are_scheduler_only() {
    support::program(
        "module F[type T = Integer] {} module Test[type T] { public alias A = T.Member; public alias B = F[]; public alias C = F[Text] }",
        |s, scope| {
            let a = scheduled(s, scope, "A");
            assert!(matches!(
                s.store.term(a),
                garns_resolver::templates::Term::Member { .. }
            ));
            scheduled(s, scope, "B");
            scheduled(s, scope, "C");
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        },
    );
    support::program(include_str!("data/templates/peeling.garns"), |s, scope| {
        let value = scheduled(s, scope, "many");
        check_warm_read(s, scope, "many", value);
        assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
        assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
    });
}

#[test]
fn pack_builtins_indices_and_type_defaults_are_scheduler_dependencies() {
    graph_golden::check(
        "module Tuple[...Xs] {} module Pair[type A, type B] {} module Select[...Xs] { public alias First = Xs...[0]; public alias Last = Xs...[2]; public alias Count = pack_length[Xs...]; public alias At = pack_element[1, Xs...]; public alias Project = Pair[Xs, Boolean]...[1] } module Default[type T, type U = T] { public alias Result = Pair[T, U] } module Test { public alias first = Select[Text, Integer, Boolean].First; public alias last = Select[Text, Integer, Boolean].Last; public alias length = Select[Text, Integer, Boolean].Count; public alias element = Select[Text, Integer, Boolean].At; public alias projection = Select[Text, Integer, Boolean].Project; public alias defaults = Default[Text].Result }",
        &[
            &["Test", "first"],
            &["Test", "last"],
            &["Test", "length"],
            &["Test", "element"],
            &["Test", "projection"],
            &["Test", "defaults"],
        ],
        "templates/inline_pack_builtins_indices_and_type_defaults_are_scheduler_dependencies.resolved.garns.json",
    );
}

fn answer(
    s: &mut Session<'_>,
    scope: ScopeId,
    name: &str,
) -> Result<TermId, garns_resolver::declarations::model::Diagnostic> {
    let view = s.core.symbol(s.core.names(scope).get(name).unwrap());
    let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
    s.resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
        .map(|term| s.store.unalias(term))
}

#[test]
fn variadic_failures_never_execute_the_old_route() {
    support::program(
        "module Tuple[...Xs] {} module Pair[type A, type B] {} module Outer[...Ks] { public module Inner[...Vs] { public alias Result = Tuple[Pair[Ks, Vs]...] } } module Index[...Xs] { public alias Far = Xs...[4294967296]; public alias Negative = Xs...[-1]; public alias Empty = Xs...[0] } module Test { public alias mismatch = Outer[Text].Inner[Integer, Boolean].Result; public alias far = Index[Text].Far; public alias negative = Index[Text].Negative; public alias empty = Index[].Empty; public alias missing = Tuple[Missing]; public alias closed_list = [1] }",
        |s, scope| {
            for _ in 0..2 {
                for (name, code) in [
                    ("mismatch", "E_PACK_LENGTH_MISMATCH"),
                    ("far", "E_PACK_INDEX"),
                    ("negative", "E_PACK_INDEX"),
                    ("empty", "E_PACK_INDEX"),
                    ("missing", "E_NAME"),
                ] {
                    assert_eq!(answer(s, scope, name).unwrap_err().code, code, "{name}");
                }
            }
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        },
    );
}

#[test]
fn source_cycles_and_limits_leave_a_reusable_session() {
    support::program(
        "module Test { public alias A = B; public alias B = A; public alias Good = Integer }",
        |s, scope| {
            for _ in 0..2 {
                assert_eq!(answer(s, scope, "A").unwrap_err().code, "E_ALIAS_CYCLE");
            }
            scheduled(s, scope, "Good");
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        },
    );
    support::program_with_depth(
        "module Test { public alias A = B; public alias B = C; public alias C = D; public alias D = E; public alias E = F; public alias F = G; public alias G = Integer; public alias Good = Integer }",
        5,
        |s, scope| {
            assert_eq!(answer(s, scope, "A").unwrap_err().code, "E_ALIAS_LIMIT");
            scheduled(s, scope, "Good");
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        },
    );
}

#[test]
fn concept_warm_reads_reuse_completed_semantic_work() {
    support::program(
        "concept Yes[value N:Integer] = evaluate(N > 0) module Test { public alias A = Yes[1] }",
        |s, scope| {
            let value = scheduled(s, scope, "A");
            assert_eq!(
                s.constant_value(value),
                Some(&garns_values::Constant::Boolean(true))
            );
            check_warm_read(s, scope, "A", value);
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        },
    );
}

#[test]
fn formal_dependent_constraints_and_closed_failures_use_graph_dependencies() {
    support::program(
        "module F[type T, value N:T] {} module Bad[type T = Missing] {} module Test { public alias Good = F[Integer, 1]; public alias Wrong = F[Text, 1]; public alias Unsupported = Bad[] }",
        |s, scope| {
            for _ in 0..2 {
                scheduled(s, scope, "Good");
                assert_eq!(
                    answer(s, scope, "Wrong").unwrap_err().code,
                    "E_CONSTANT_OPERAND_TYPE"
                );
                assert_eq!(answer(s, scope, "Unsupported").unwrap_err().code, "E_NAME");
            }
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        },
    );
}

#[test]
fn recursive_written_constructors_reach_the_result_in_one_scheduler() {
    graph_golden::check(
        "module Tuple[...Items] {} module Len[module X]; specialize module Len[Tuple[]] { public alias Result = 0 } specialize[value H:Integer, ...T] module Len[Tuple[H, T...]] { public alias Result = Len[Tuple[T...]].Result + 1 } module Test { public alias Empty = Len[Tuple[]].Result; public alias Many = Len[Tuple[1,2,3,4]].Result }",
        &[&["Test", "Empty"], &["Test", "Many"]],
        "templates/recursive_written_constructors.resolved.garns.json",
    );
}
#[test]
fn family_defaults_and_forwarding_keep_the_authored_contract() {
    graph_golden::check(
        include_str!("data/templates/defaults.garns"),
        &[
            &["Test", "dependent_default"],
            &["Test", "formal_default"],
            &["Test", "forwarded_contract"],
        ],
        "templates/defaults.resolved.garns.json",
    );
}

#[test]
fn family_pack_patterns_are_scheduler_selections() {
    graph_golden::check(
        include_str!("data/templates/family_patterns.garns"),
        &[
            &["Test", "fixed"],
            &["Test", "variadic"],
            &["Test", "incompatible"],
            &["Test", "captured_family"],
            &["Test", "captured_application"],
            &["Test", "applied_family"],
            &["Test", "applied_item"],
            &["Test", "reapplied_family"],
            &["Test", "applied_pack"],
            &["Test", "incompatible_application"],
        ],
        "templates/family_patterns.resolved.garns.json",
    );
}
#[test]
fn forwarding_alias_templates_and_public_formals_keep_identity() {
    graph_golden::check(
        "module Tuple[...Xs] {} alias Forward[...Xs] = Tuple[Boolean, Xs..., Integer] module Count[public type A, ...Xs]; specialize[type H, ...T] module Count[H,T...] {} module Test { public alias A = Forward[Text]; public alias B = Count[Text, Integer].A }",
        &[&["Test", "A"], &["Test", "B"]],
        "templates/inline_forwarding_alias_templates_and_public_formals_keep_identity.resolved.garns.json",
    );
}
#[test]
fn alias_patterns_are_scheduler_only() {
    graph_golden::check(
        include_str!("data/templates/alias_patterns.garns"),
        &[
            &["Test", "wrapped"],
            &["Test", "identity"],
            &["Test", "member_match"],
            &["Test", "member_miss"],
            &["Test", "successor_match"],
            &["Test", "successor_miss"],
            &["Test", "family_alias"],
        ],
        "templates/alias_patterns.resolved.garns.json",
    );
}
#[test]
fn alias_probes_are_scheduler_only() {
    graph_golden::check(
        include_str!("data/templates/alias_probes.garns"),
        &[
            &["Test", "present"],
            &["Test", "absent"],
            &["Test", "mismatch"],
            &["Test", "forwarded_present"],
            &["Test", "forwarded_absent"],
            &["Test", "computed"],
            &["Test", "computed_value"],
            &["Test", "computed_mismatch"],
            &["Test", "indexed_alias"],
            &["Test", "indexed_value"],
        ],
        "templates/alias_probes.resolved.garns.json",
    );
}
#[test]
fn argument_probes_are_scheduler_only() {
    graph_golden::check(
        include_str!("data/templates/argument_probes.garns"),
        &[
            &["Test", "direct_present"],
            &["Test", "direct_missing"],
            &["Test", "nested_present"],
            &["Test", "nested_missing"],
            &["Test", "default_present"],
            &["Test", "default_missing"],
            &["Test", "identity_present"],
            &["Test", "identity_missing"],
            &["Test", "calculated"],
            &["Test", "holder_present"],
            &["Test", "holder_missing"],
            &["Test", "pack_present"],
            &["Test", "pack_missing"],
            &["Test", "pack_empty"],
            &["Test", "pack_long"],
            &["Test", "pack_wrong_kind"],
            &["Test", "member_template_present"],
            &["Test", "member_template_missing"],
            &["Test", "dependent_value_type_valid"],
            &["Test", "dependent_value_type_invalid"],
            &["Test", "zipped_equal"],
            &["Test", "zipped_unequal"],
            &["Test", "evaluated_guard_true"],
            &["Test", "evaluated_guard_false"],
            &["Test", "guard_or_true"],
            &["Test", "guard_or_false"],
            &["Test", "guard_implies_false"],
            &["Test", "guard_implies_true"],
        ],
        "templates/argument_probes.resolved.garns.json",
    );
}
#[test]
fn index_probes_are_scheduler_only() {
    graph_golden::check(
        include_str!("data/templates/index_probes.garns"),
        &[
            &["Test", "fixed_short"],
            &["Test", "fixed_long"],
            &["Test", "indexed"],
            &["Test", "indexed_far"],
            &["Test", "forwarded"],
            &["Test", "forwarded_far"],
            &["Test", "literal"],
            &["Test", "matrix"],
            &["Test", "matrix_value"],
            &["Test", "unreached_expected_type"],
        ],
        "templates/index_probes.resolved.garns.json",
    );
}
#[test]
fn family_probes_are_scheduler_only() {
    graph_golden::check(
        include_str!("data/templates/family_probes.garns"),
        &[
            &["Test", "present"],
            &["Test", "absent"],
            &["Test", "formal_default"],
            &["Test", "forwarded_default"],
            &["Test", "pack"],
            &["Test", "empty_pack"],
        ],
        "templates/family_probes.resolved.garns.json",
    );
}
#[test]
fn nested_probes_are_scheduler_only() {
    graph_golden::check(
        include_str!("data/templates/nested_probes.garns"),
        &[
            &["Test", "member_present"],
            &["Test", "member_missing"],
            &["Test", "wrapped_present"],
            &["Test", "wrapped_missing"],
            &["Test", "index_valid"],
            &["Test", "index_far"],
            &["Test", "index_wrong_type"],
            &["Test", "value_valid"],
            &["Test", "value_wrong_type"],
            &["Test", "pack_present"],
            &["Test", "pack_missing"],
            &["Test", "pack_empty"],
            &["Test", "pack_wrong_kind"],
            &["Test", "family_present"],
            &["Test", "family_missing"],
            &["Test", "or_member"],
            &["Test", "or_value"],
            &["Test", "or_neither"],
            &["Test", "and_both"],
            &["Test", "and_member_missing"],
            &["Test", "and_value_false"],
            &["Test", "first_present"],
            &["Test", "first_missing"],
            &["Test", "first_empty"],
            &["Test", "selected_present"],
            &["Test", "selected_missing"],
            &["Test", "selected_far"],
            &["Test", "selected_negative"],
            &["Test", "wrapped_index_present"],
            &["Test", "wrapped_index_missing"],
            &["Test", "builtin_present"],
            &["Test", "builtin_missing"],
            &["Test", "builtin_empty"],
            &["Test", "builtin_length_nonempty"],
            &["Test", "builtin_length_empty"],
            &["Test", "builtin_last_present"],
            &["Test", "builtin_last_missing"],
            &["Test", "builtin_last_empty"],
            &["Test", "list_positive"],
            &["Test", "list_negative"],
            &["Test", "list_empty"],
            &["Test", "captured_present"],
            &["Test", "captured_missing"],
            &["Test", "selected_body_present"],
            &["Test", "selected_body_missing"],
            &["Test", "selected_pack_present"],
            &["Test", "selected_pack_missing"],
            &["Test", "selected_tail_present"],
            &["Test", "selected_tail_missing"],
            &["Test", "selected_tail_empty"],
            &["Test", "selected_default"],
            &["Test", "selected_pack_empty"],
            &["Test", "selected_pack_wrong_kind"],
            &["Test", "constructor_present"],
            &["Test", "constructor_missing"],
            &["Test", "higher_present"],
            &["Test", "higher_missing"],
            &["Test", "type_constructor_present"],
            &["Test", "type_constructor_missing"],
        ],
        "templates/nested_probes.resolved.garns.json",
    );
}

#[test]
fn written_module_families_auto_apply_but_captured_families_do_not() {
    graph_golden::check(
        "module M[...Xs] {} module N[type T = Integer] {} alias ReturnFamily[type T] = M module Take[module X] {} module Default[module X = M] { public alias Result = Take[X] } module Forward[...Xs] { public alias Result = Take[Xs...] } module Test { public alias A = Take[M]; public alias B = Take[M[]]; public alias C = Take[N]; public alias D = Forward[M].Result; public alias E = Default[].Result; public alias F = Take[ReturnFamily[Text]] }",
        &[
            &["Test", "A"],
            &["Test", "B"],
            &["Test", "C"],
            &["Test", "D"],
            &["Test", "E"],
            &["Test", "F"],
        ],
        "templates/inline_written_module_families_auto_apply_but_captured_families_do_not.resolved.garns.json",
    );
}

#[test]
fn mixed_source_selection_cycles_are_typed_and_leave_the_session_reusable() {
    let source = "module Base {} module Some[module T = Base] {} module M[type X, module F[module T]]; specialize[type X, module F[module T = M[X, Some]]] module M[X, F] { public alias R = Integer } module Test { public alias A = M[Integer, Some].R; public alias Good = Integer }";
    for reverse in [false, true] {
        support::program(source, move |s, scope| {
            for _ in 0..2 {
                if reverse {
                    scheduled(s, scope, "Good");
                }
                assert_eq!(answer(s, scope, "A").unwrap_err().code, "E_ALIAS_CYCLE");
                scheduled(s, scope, "Good");
            }
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        });
    }
}

#[test]
fn constructed_replay_and_nested_family_forwarding_preserve_causes() {
    graph_golden::check(
        "module Box[value N:Integer] {} alias Wrap[value N:Integer] = Box[N] module Pick[value N:Integer,module X] {public alias Result = Integer} specialize[value N:Integer] module Pick[N,Wrap[N]] {public alias Result = Text} module Base {} module Other {} module P[module X = Other] {} alias Inner[module F[module X = Base]] = F[] alias Outer[module G[module X = Base]] = Inner[G] module Test {public alias yes=Pick[1,Box[1]].Result;public alias no=Pick[2,Box[1]].Result;public alias forwarded=Outer[P];public alias supplied_default=P[]}",
        &[
            &["Test", "yes"],
            &["Test", "no"],
            &["Test", "forwarded"],
            &["Test", "supplied_default"],
        ],
        "templates/inline_constructed_replay_and_nested_family_forwarding_preserve_causes.resolved.garns.json",
    );
}
#[test]
fn alias_replay_does_not_hide_later_independent_comparison_failures() {
    graph_golden::check(
        "alias Chain[value N:Integer] = 0 < [1][N] < [1][2] alias Reversed[value N:Integer] = 0 < [1][2] < [1][N] module Pick[value N:Integer] {public alias Result=Integer} specialize[value N:Integer] module Pick[N] requires supports(Chain[N]) {public alias Result=Text} module Other[value N:Integer] {public alias Result=Integer} specialize[value N:Integer] module Other[N] requires supports(Reversed[N]) {public alias Result=Text} module Test {public alias soft_first=Pick[2].Result;public alias hard_first=Other[2].Result;public alias good=Integer}",
        &[
            &["Test", "soft_first"],
            &["Test", "hard_first"],
            &["Test", "good"],
        ],
        "templates/inline_alias_replay_does_not_hide_later_independent_comparison_failures.resolved.garns.json",
    );
}

#[test]
fn pending_scalar_identity_preserves_the_same_expression_in_distinct_bindings() {
    support::program(
        "module Test[value A:Integer,value B:Integer] {public alias E=A+1}",
        |s, scope| {
            use garns_resolver::templates::{Category, Domain, Term};
            let owner = s
                .core
                .lookup("Test", s.core.file_scopes().next().unwrap().1)
                .unwrap();
            let formals = s.core.symbol(owner).formals.clone();
            let a = s.store.intern(Term::Variable {
                symbol: formals[0],
                domain: Domain::only(Category::Value),
            });
            let b = s.store.intern(Term::Variable {
                symbol: formals[1],
                domain: Domain::only(Category::Value),
            });
            let empty = s.store.empty_environment();
            let left = s
                .store
                .owned_environment(empty, owner, vec![(formals[0], a)]);
            let right = s
                .store
                .owned_environment(empty, owner, vec![(formals[0], b)]);
            let symbol = s.core.names(scope).get("E").unwrap();
            let view = s.core.symbol(symbol);
            let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
            let local = view.members().unwrap();
            for _ in 0..2 {
                let l = s.resolve_scheduled(rhs, local, left).unwrap();
                let r = s.resolve_scheduled(rhs, local, right).unwrap();
                assert_ne!(l, r);
                assert!(
                    matches!(s.store.term(l),Term::PendingValue{environment,..} if *environment==left)
                );
                assert!(
                    matches!(s.store.term(r),Term::PendingValue{environment,..} if *environment==right)
                );
            }
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        },
    );
}

#[test]
fn independent_written_arguments_survive_a_soft_earlier_failure() {
    graph_golden::check(
        "module Missing {} module Need[module X,value N:Integer] {} module Pick[module M]{public alias Result=Integer} specialize[module M] module Pick[M] requires supports(Need[M.Absent,1+true]) {public alias Result=Text} module Test {public alias A=Pick[Missing].Result;public alias Good=Integer}",
        &[&["Test", "A"], &["Test", "Good"]],
        "templates/inline_independent_written_arguments_survive_a_soft_earlier_failure.resolved.garns.json",
    );
}

#[test]
fn failed_prefix_formation_precedes_tail_construction() {
    graph_golden::check(
        "module Rest[value H:Integer,...T] {public alias Result=Integer} module Pick[value N:Integer] {public alias Result=Integer} specialize[value N:Integer] module Pick[N] requires supports(Rest[[1][N],2].Result) {public alias Result=Text} module Hard[value N:Integer] {public alias Result=Integer} specialize[value N:Integer] module Hard[N] requires supports(Rest[[1][2],N].Result) {public alias Result=Text} module Test {public alias soft=Pick[2].Result;public alias good=Pick[0].Result;public alias hard=Hard[2].Result}",
        &[&["Test", "soft"], &["Test", "good"], &["Test", "hard"]],
        "templates/inline_failed_prefix_formation_precedes_tail_construction.resolved.garns.json",
    );
}

#[test]
fn member_support_and_member_values_have_distinct_cached_results() {
    graph_golden::check(
        "module Read[value N] {public alias Result=N} module Pick[value N] {public alias Result=Integer} specialize[value N] module Pick[N] requires supports(Read[N].Result) {public alias Result=Text} module Test {public alias zero=Read[0].Result; public alias no=Read[false].Result; public alias zero_exists=Pick[0].Result; public alias no_exists=Pick[false].Result}",
        &[
            &["Test", "zero"],
            &["Test", "no"],
            &["Test", "zero_exists"],
            &["Test", "no_exists"],
        ],
        "templates/member_values.resolved.garns.json",
    );
}

#[test]
fn member_support_preserves_missing_member_and_body_failure_boundaries() {
    graph_golden::check(
        "module Good {public alias Key=Integer} module Missing {} module Read[module M] {public alias Result=M.Key} module Hard[module M] {public alias Result=Missing.Key} module Empty[module M] {} module Pick[module M] {public alias Result=Text} specialize[module M] module Pick[M] requires supports(Read[M].Result) {public alias Result=Integer} module Broken[module M] {public alias Result=Text} specialize[module M] module Broken[M] requires supports(Hard[M].Result) {public alias Result=Integer} module Absent[module M] {public alias Result=Text} specialize[module M] module Absent[M] requires supports(Empty[M].Result) {public alias Result=Integer} module Test {public alias good=Pick[Good].Result; public alias missing=Pick[Missing].Result; public alias independent=Broken[Good].Result; public alias absent=Absent[Good].Result}",
        &[
            &["Test", "good"],
            &["Test", "missing"],
            &["Test", "independent"],
            &["Test", "absent"],
        ],
        "templates/inline_member_support_preserves_missing_member_and_body_failure_boundaries.resolved.garns.json",
    );
}

#[test]
fn shared_missing_member_reports_each_support_call_site() {
    let source = "module Good {}\nmodule Empty[module M] {}\nmodule A[type T=Integer] requires supports(Empty[Good].Absent) {}\nmodule B[type T=Integer] requires supports(Empty[Good].Absent) {}\nmodule Test {public alias first=A[]; public alias second=B[]}";
    for names in [["first", "second"], ["second", "first"]] {
        support::program(source, |s, scope| {
            for _ in 0..2 {
                for name in names {
                    let error = answer(s, scope, name).unwrap_err();
                    assert_eq!(error.code, "E_MEMBER");
                    assert_eq!(error.line, if name == "first" { 3 } else { 4 });
                }
            }
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        });
    }
}

#[test]
fn cold_alias_budget_and_same_session_recovery() {
    let source = "module Test { public alias A = B; public alias B = C; public alias C = D; public alias D = E; public alias E = F; public alias F = G; public alias G = Integer; public alias Good = Integer }";
    for (limit, column) in [(4, 112), (5, 132), (6, 152)] {
        support::program_with_depth(source, limit, move |s, scope| {
            for _ in 0..2 {
                let error = answer(s, scope, "A").unwrap_err();
                assert_eq!(
                    (error.code, error.line, error.column),
                    ("E_ALIAS_LIMIT", 1, column)
                );
                assert!(error.related.is_empty());
                assert_eq!(s.metrics().1.peak_depth, limit);
                let good = scheduled(s, scope, "Good");
                check_warm_read(s, scope, "Good", good);
            }
            s.store.max_depth = 7;
            let healthy = scheduled(s, scope, "Good");
            assert_eq!(scheduled(s, scope, "A"), healthy);
            s.store.max_depth = 5;
            check_warm_read(s, scope, "A", healthy);
            support::assert_scheduler_roots(s);
        });
    }
}

#[test]
fn cached_member_failures_keep_the_callers_pack_element() {
    let source = "module M[...Xs] {} module Take[module First,module Second] {}
module Forward[...Xs] {public alias Result=Take[Xs...]}
module Outer[type T,...Ys] {public alias R=Forward[Ys...].Result}
module Test {
 public alias A=Outer[Text,M[],M].R
 public alias B=Outer[Text,M[],M].R
 public alias Good=Outer[Text,M[],M[]].R
}";
    for order in [["A", "B"], ["B", "A"]] {
        support::program(source, move |s, scope| {
            support::assert_warm(s, |s| {
                for name in order {
                    let d = answer(s, scope, name).unwrap_err();
                    assert_eq!(
                        (d.code, d.line, d.column),
                        ("E_ARGUMENT_KIND", if name == "A" { 5 } else { 6 }, 32)
                    );
                    assert!(d.message.contains("M[]"));
                    assert_eq!(
                        d.related
                            .iter()
                            .map(|n| n.declaration.as_str())
                            .collect::<Vec<_>>(),
                        [
                            "Test",
                            name,
                            "Second",
                            "M",
                            "Ys",
                            "forwarded argument",
                            "Xs",
                            "forwarded argument"
                        ]
                    );
                }
                scheduled(s, scope, "Good");
            });
            support::assert_scheduler_roots(s);
        });
    }
}
