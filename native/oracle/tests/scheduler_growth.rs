//! Work evidence starts at authored RHS and includes registration, storage,
//! semantic normalization, proof work and explicit output traversal.
mod support;
use garns_resolver::cst::after_token;
use garns_resolver::declarations::model::ScopeId;
use garns_resolver::templates::{Session, Term, TermId};
use std::collections::BTreeMap;

fn resolve(s: &mut Session<'_>, scope: ScopeId, name: &str) -> TermId {
    let view = s.core.symbol(s.core.names(scope).get(name).unwrap());
    let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
    s.resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
        .unwrap()
}
fn counts(s: &Session<'_>) -> BTreeMap<String, u64> {
    let mut counts: BTreeMap<_, _> = support::counters(s)
        .into_iter()
        .map(|(n, v)| (n.to_owned(), v))
        .collect();
    for (name, value) in [
        (
            "source_cache_entries",
            s.store.counters.source_cache_entries,
        ),
        (
            "source_syntax_entries",
            s.store.counters.source_syntax_entries,
        ),
        (
            "source_peak_dependency_keys",
            s.store.counters.source_peak_dependency_keys,
        ),
        ("core_lookups", s.core.counters().lookups.get()),
        ("core_provenance", s.core.counters().provenance.get()),
        ("core_files_linked", s.core.counters().files_linked.get()),
        ("core_ancestry", s.core.counters().ancestry.get()),
        ("core_bindings", s.core.counters().bindings.get()),
        ("core_pack_lookups", s.core.counters().pack_lookups.get()),
        (
            "core_specialization_nodes",
            s.core.counters().specialization_nodes.get(),
        ),
    ] {
        counts.insert(name.to_owned(), value);
    }
    for (prefix, work) in [
        ("value", s.store.pack_work()),
        ("semantic", s.store.semantic_pack_work()),
        ("causal", s.uses.pack_work()),
    ] {
        for (name, value) in [
            ("storage", work.stored_elements),
            ("hashing", work.hashed_elements),
            ("hash_ranges", work.hash_ranges),
            ("comparisons", work.comparisons),
            ("traversal", work.traversed_elements),
            ("arrays", work.arrays),
            ("slices", work.slices),
            ("node_visits", work.node_visits),
            ("concat_nodes", work.concat_nodes),
            ("structural_storage", work.structural_storage),
            ("power_steps", work.power_steps),
        ] {
            counts.insert(format!("{prefix}_{name}"), value);
        }
    }
    counts
}
fn report(s: &Session<'_>, term: TermId) -> u64 {
    let mut pending = vec![term];
    let mut nodes = 0;
    while let Some(term) = pending.pop() {
        nodes += 1;
        match s.store.term(s.store.unalias(term)) {
            Term::Application { arguments, .. } | Term::Pack(arguments) => {
                pending.extend(s.store.elements(*arguments))
            }
            _ => {}
        }
    }
    nodes
}
fn work(n: usize, shape: &str) -> BTreeMap<String, u64> {
    let types = (0..n).map(|_| "Text").collect::<Vec<_>>().join(",");
    let peel = "module Count[...Xs]; specialize module Count[] { public alias Result = Integer } specialize[type H, ...Tail] module Count[H, Tail...] { public alias Result = Count[Tail...].Result }";
    let prefix = "module Tuple[...Xs] {} module Forward[...Xs] { public alias Result = Tuple[Boolean, Xs..., Integer, Xs...] }";
    let numbers = (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    let constructor = "module Len[module X]; specialize module Len[Tuple[]] { public alias Result = 0 } specialize[value H:Integer, ...T] module Len[Tuple[H, T...]] { public alias Result = Len[Tuple[T...]].Result + 1 }";
    let mut source = format!(
        "{peel} {prefix} {constructor} module Test {{ public alias Seed = Count[{types}]; public alias Forwarded = Forward[{types}].Result; public alias Constructed = Len[Tuple[{numbers}]].Result; public alias A = Seed.Result;"
    );
    if shape == "fanout" {
        for i in 0..n {
            source.push_str(&format!("public alias A{i} = Seed.Result;"));
        }
    }
    source.push('}');
    let mut result = BTreeMap::new();
    support::program(&source, |s, scope| {
        let mut reporting = 0;
        for pass in 0..2 {
            if shape == "constructor" {
                let value = resolve(s, scope, "Constructed");
                assert_eq!(
                    s.constant_value(value),
                    Some(&garns_values::Constant::integer(n))
                );
                reporting += report(s, value);
            } else if shape == "forward" {
                let value = resolve(s, scope, "Forwarded");
                assert_eq!(report(s, value), (2 * n + 4) as u64);
                reporting += report(s, value);
            } else if shape == "fanout" {
                let mut names: Vec<_> = (0..n).map(|i| format!("A{i}")).collect();
                if pass == 1 {
                    names.reverse();
                }
                for name in names {
                    let value = resolve(s, scope, &name);
                    assert!(
                        matches!(s.store.term(s.store.unalias(value)), Term::Nominal { symbol, .. } if s.core.symbol(*symbol).name == "Integer")
                    );
                    reporting += report(s, value);
                }
            } else {
                let value = resolve(s, scope, "A");
                assert!(
                    matches!(s.store.term(s.store.unalias(value)), Term::Nominal { symbol, .. } if s.core.symbol(*symbol).name == "Integer")
                );
                reporting += report(s, value);
            }
        }
        assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
        assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        result = counts(s);
        result.insert("reporting_output_nodes".to_owned(), reporting);
    });
    result
}
#[test]
fn scheduler_peeling_forwarding_and_shared_fanout_growth() {
    for shape in ["peel", "forward", "fanout", "constructor"] {
        let small = work(64, shape);
        let large = work(256, shape);
        let mut failures = Vec::new();
        for (name, a) in small {
            let b = large[&name];
            if a != 0 || b != 0 {
                eprintln!("{shape} {name}: {a} -> {b}");
            }
            if b * 10 > a.max(1) * 45 {
                failures.push(format!("{name}: {a} -> {b}"));
            }
        }
        assert!(failures.is_empty(), "{shape}: {failures:?}");
    }
}
fn mixed_cycle_work(n: usize) -> BTreeMap<String, u64> {
    let mut source = "module Base {} module Some[module T = Base] {} ".to_owned();
    for i in 0..n {
        source.push_str(&format!("module M{i}[type X, module F[module T]]; "));
    }
    for i in 0..n {
        source.push_str(&format!("specialize[type X, module F[module T = M{}[X, Some]]] module M{i}[X, F] {{ public alias R = Integer }} ", (i + 1) % n));
    }
    source.push_str(
        "module Test { public alias A = M0[Integer, Some].R; public alias Good = Integer }",
    );
    let mut result = BTreeMap::new();
    support::program_with_depth(&source, 65536, |s, scope| {
        let view = s.core.symbol(s.core.names(scope).get("A").unwrap());
        let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
        let error = s
            .resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
            .unwrap_err();
        assert_eq!(error.code, "E_ALIAS_CYCLE");
        resolve(s, scope, "Good");
        assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
        assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        result = counts(s);
    });
    result
}

#[test]
fn mixed_cycles_share_one_linear_source_aware_retirement_pass() {
    let small = mixed_cycle_work(64);
    let large = mixed_cycle_work(256);
    let mut failures = Vec::new();
    for (name, a) in small {
        let b = large[&name];
        if a != 0 || b != 0 {
            eprintln!("mixed {name}: {a} -> {b}");
        }
        if b * 10 > a.max(1) * 45 {
            failures.push(format!("{name}: {a} -> {b}"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

fn causal_source(n: usize, shape: &str) -> (String, Vec<String>) {
    let numbers = (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    if shape == "x15_fixed" {
        return (
            format!(
                "module Rec[value K:Integer,...Xs]; specialize[value K:Integer] module Rec[K] {{public alias Result=Integer}} specialize[value K:Integer,value H:Integer,...T] module Rec[K,H,T...] requires supports(Aux[K,0,T...]) {{public alias Result=Integer}} module Aux[value K:Integer,...Xs]; specialize[value K:Integer,value Z:Integer,...T] module Aux[K,Z,T...] requires supports(Rec[K,T...]) {{public alias Result=Integer}} module Test {{public alias A=Rec[7,{numbers}].Result}}"
            ),
            vec!["A".into()],
        );
    }
    if shape == "x15" {
        return (
            format!(
                "module Rec[...Xs]; specialize module Rec[] {{public alias Result=Integer}} specialize[value H:Integer,...T] module Rec[H,T...] requires supports(Aux[0,T...]) {{public alias Result=Integer}} module Aux[...Xs]; specialize[value Z:Integer,...T] module Aux[Z,T...] requires supports(Rec[T...]) {{public alias Result=Integer}} module Test {{public alias A=Rec[{numbers}].Result}}"
            ),
            vec!["A".into()],
        );
    }
    let mut source = format!(
        "module Tuple[...Xs] {{}} module Chk[module X]; specialize module Chk[Tuple[{numbers}]] {{public alias Result=Integer}} "
    );
    let mut aliases = String::new();
    let mut names = Vec::new();
    for i in 0..n {
        source.push_str(&format!("module F{i}[module M] {{public alias Result=Text}} specialize[module M] module F{i}[M] requires supports(Chk[M]) {{public alias Result=Integer}} "));
        if shape.starts_with("x14_projected") {
            source.push_str(&format!("module G{i}[module M] {{public alias Result=Text}} specialize[module M] module G{i}[M] requires supports(F{i}[M].Result) {{public alias Result=Integer}} "));
            aliases.push_str(&format!("public alias A{i}=G{i}[TT].Result;"));
        } else {
            source.push_str(&format!("module G{i}[value K] {{public alias Result=Text}} specialize[value K] module G{i}[K] requires supports(F{i}[Test.TT].Result) {{public alias Result=Integer}} "));
            aliases.push_str(&format!("public alias A{i}=G{i}[0].Result;"));
        }
        names.push(format!("A{i}"));
    }
    let actual = if shape.ends_with("failure") {
        (1..=n)
            .map(|i| {
                if i == n {
                    (i + 1).to_string()
                } else {
                    i.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(",")
    } else {
        numbers
    };
    source.push_str(&format!(
        "module Test {{public alias TT=Tuple[{actual}];{aliases}}}"
    ));
    (source, names)
}
fn causal_work(n: usize, shape: &str) -> BTreeMap<String, u64> {
    let (source, mut names) = causal_source(n, shape);
    let mut result = BTreeMap::new();
    support::program_with_depth(&source, 65536, |s, scope| {
        if n == 4 {
            s.verify_deferred_composition = true;
        }
        for _ in 0..2 {
            for name in &names {
                let value = resolve(s, scope, name);
                assert!(
                    matches!(s.store.term(s.store.unalias(value)),Term::Nominal{symbol,..} if s.core.symbol(*symbol).name=="Integer")
                );
            }
            names.reverse();
        }
        assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
        assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        result = counts(s);
    });
    result
}
#[test]
fn causal_variadic_growth() {
    for shape in [
        "x14",
        "x14_failure",
        "x14_projected",
        "x14_projected_failure",
        "x15",
        "x15_fixed",
    ] {
        let small = causal_work(64, shape);
        let large = causal_work(256, shape);
        let mut failures = Vec::new();
        for (name, a) in small {
            let b = large[&name];
            if a != 0 || b != 0 {
                eprintln!("{shape} {name}: {a} -> {b}");
            }
            if b * 10 > a.max(1) * 45 {
                failures.push(format!("{name}: {a} -> {b}"));
            }
        }
        assert!(failures.is_empty(), "{shape}: {failures:?}");
    }
}

#[test]
fn small_prefix_tail_composition_matches_the_exact_definition() {
    causal_work(4, "x15");
    causal_work(4, "x15_fixed");
    causal_work(4, "x14_projected");
}

#[test]
fn proof_reports_do_not_depend_on_eager_verification_history() {
    fn normalized(report: &serde_json::Value) -> Vec<Vec<String>> {
        // Snapshot-local node numbers and join association are representations;
        // compare the exact authored witnesses at every published root.
        let mut nodes: Vec<std::collections::BTreeSet<String>> = Vec::new();
        for node in report["recipes"].as_array().unwrap() {
            let atoms = match node["kind"].as_str().unwrap() {
                "closed" => Default::default(),
                "input" => [format!("{}:{}", node["path"], node["facet"])]
                    .into_iter()
                    .collect(),
                "join" => {
                    let mut atoms = nodes[node["left"].as_u64().unwrap() as usize].clone();
                    atoms.extend(
                        nodes[node["right"].as_u64().unwrap() as usize]
                            .iter()
                            .cloned(),
                    );
                    atoms
                }
                kind => panic!("unprepared report node: {kind}"),
            };
            nodes.push(atoms);
        }
        let mut roots: Vec<Vec<String>> = report["roots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| {
                nodes[id.as_u64().unwrap() as usize]
                    .iter()
                    .cloned()
                    .collect()
            })
            .collect();
        roots.sort();
        roots
    }
    let (source, _) = causal_source(8, "x15_fixed");
    let mut reports = Vec::new();
    for verify in [false, true] {
        support::program_with_depth(&source, 65536, |s, scope| {
            s.verify_deferred_composition = verify;
            resolve(s, scope, "A");
            let semantic_tasks = s.store.counters.retained_tasks;
            let report = s.report_retained_proofs().unwrap();
            assert!(!report.to_string().contains("\"kind\":\"deferred\""));
            assert_eq!(s.store.counters.retained_tasks, semantic_tasks);
            assert_eq!(s.report_retained_proofs().unwrap(), report);
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
            reports.push(normalized(&report));
        });
    }
    assert_eq!(reports[0], reports[1]);
}

fn reporting_work(n: usize) -> BTreeMap<String, u64> {
    reporting_shape_work(n, "x15")
}

fn reporting_shape_work(n: usize, shape: &str) -> BTreeMap<String, u64> {
    let (source, _) = causal_source(n, shape);
    let mut result = BTreeMap::new();
    support::program_with_depth(&source, 65536, |s, scope| {
        resolve(s, scope, "A");
        let before = counts(s);
        let report = s.report_retained_proofs().unwrap();
        assert!(!report.to_string().contains("\"kind\":\"deferred\""));
        let after = counts(s);
        assert_eq!(before["retained_tasks"], after["retained_tasks"]);
        assert_eq!(before["retained_admissions"], after["retained_admissions"]);
        let materialized = s.store.counters.composition_materializations;
        let again = s.report_retained_proofs().unwrap();
        assert_eq!(report, again);
        assert_eq!(materialized, s.store.counters.composition_materializations);
        result = after
            .into_iter()
            .map(|(name, value)| {
                let delta = value - before[&name];
                (name, delta)
            })
            .collect();
        assert!(s.route_audit.root.is_empty());
        assert!(s.route_audit.in_task.is_empty());
    });
    result
}

#[test]
fn fixed_parameters_do_not_force_eager_tail_reporting() {
    let small = reporting_shape_work(64, "x15_fixed");
    let large = reporting_shape_work(256, "x15_fixed");
    let mut failures = Vec::new();
    for (name, a) in small {
        let b = large[&name];
        if matches!(
            name.as_str(),
            "composition_materialized_atoms"
                | "composition_map_steps"
                | "composition_map_entries"
                | "composition_map_hits"
                | "reporting_nodes"
        ) {
            eprintln!("fixed-report {name}: {a} -> {b}");
        }
        let limit = if matches!(
            name.as_str(),
            "composition_map_entries" | "composition_map_hits"
        ) {
            60
        } else {
            45
        };
        if b * 10 > a.max(1) * limit {
            failures.push(format!("{name}: {a} -> {b}"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
#[test]
fn proof_reporting_is_exact_and_history_independent() {
    let work = reporting_work(8);
    assert!(work["reporting_nodes"] > 0);
    assert!(work["composition_materializations"] > 0);
}
#[test]
fn exact_proof_reporting_growth_gate() {
    let small = reporting_work(64);
    let middle = reporting_work(128);
    let large = reporting_work(256);
    let mut failures = Vec::new();
    for (name, a) in small {
        let b = large[&name];
        if a != 0 || b != 0 {
            eprintln!("reporting {name}: {a} -> {} -> {b}", middle[&name]);
        }
        // Cache entry storage and hits have their own measured structural bound.
        // Every hit and segment comparison is also charged in map_steps, which
        // retains the 4.5x work bound. This is not global X-17 closure.
        let limit = if matches!(
            name.as_str(),
            "composition_map_entries" | "composition_map_hits"
        ) {
            60
        } else {
            45
        };
        if b * 10 > a.max(1) * limit {
            failures.push(format!("{name}: {a} -> {b}"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

fn causal_failure_work(n: usize) -> BTreeMap<String, u64> {
    let (source, _) = causal_source(n, "x15");
    let source = source.replace(
        "specialize module Rec[] {public alias Result=Integer}",
        "specialize module Rec[] requires evaluate(false) {public alias Result=Integer}",
    );
    let mut result = BTreeMap::new();
    support::program_with_depth(&source, 65536, |s, scope| {
        for _ in 0..2 {
            let symbol = s.core.names(scope).get("A").unwrap();
            let view = s.core.symbol(symbol);
            let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
            let error = s
                .resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
                .unwrap_err();
            assert_eq!(error.code, "E_NO_SPECIALIZATION");
        }
        assert!(s.route_audit.root.is_empty());
        assert!(s.route_audit.in_task.is_empty());
        result = counts(s);
    });
    result
}
#[test]
fn shared_prefix_tail_failures_keep_linear_semantic_work() {
    let small = causal_failure_work(64);
    let large = causal_failure_work(256);
    let mut failures = Vec::new();
    for (name, a) in small {
        let b = large[&name];
        if a != 0 || b != 0 {
            eprintln!("x15_failure {name}: {a} -> {b}");
        }
        if b * 10 > a.max(1) * 45 {
            failures.push(format!("{name}: {a} -> {b}"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

fn recursive_family_forwarding_work(n: usize) -> BTreeMap<String, u64> {
    let input = std::iter::repeat_n("Text", n).collect::<Vec<_>>().join(",");
    let source = format!(
        "alias Call[module F[...Args],...Xs]=F[Xs...]
         module Count[...Xs];
         specialize module Count[] {{public alias Result=Integer}}
         specialize[type H,...T] module Count[H,T...] {{public alias Result=Call[Count,T...].Result}}
         module Test {{public alias A=Count[{input}].Result;public alias Expected=Integer}}"
    );
    let mut result = BTreeMap::new();
    support::program_with_depth(&source, 65536, |s, scope| {
        let actual = resolve(s, scope, "A");
        let expected = resolve(s, scope, "Expected");
        assert_eq!(s.store.unalias(actual), s.store.unalias(expected));
        let cold = counts(s);
        assert_eq!(resolve(s, scope, "A"), actual);
        let warm = counts(s);
        for name in [
            "expansion_elements",
            "selection_records",
            "retained_scalar_operators",
            "pack_elements",
            "value_storage",
            "semantic_storage",
            "causal_storage",
        ] {
            assert_eq!(cold[name], warm[name], "warm repeat performed {name}");
        }
        assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
        assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        result = warm;
    });
    result
}

#[test]
fn recursive_formed_family_forwarding_shares_captured_tails() {
    let small = recursive_family_forwarding_work(64);
    let large = recursive_family_forwarding_work(256);
    let mut failures = Vec::new();
    for (name, a) in small {
        let b = large[&name];
        if a != 0 || b != 0 {
            eprintln!("family-forward {name}: {a} -> {b}");
        }
        let limit = if matches!(
            name.as_str(),
            "composition_map_entries" | "composition_map_hits"
        ) {
            60
        } else {
            45
        };
        if b * 10 > a.max(1) * limit {
            failures.push(format!("{name}: {a} -> {b}"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
