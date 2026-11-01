//! M0/M1b strict route audit over the documented target-metadata examples
//! (dev-docs/examples/target-metadata). Each example resolves to its
//! documented results on both routes. Every remaining legacy transition is
//! pinned exactly, twice: with the M1/M1b member route disabled (the
//! instrumentation baseline, after X-18's added entry points) and enabled.
//! The difference between the two maps is the migration reduction; entries
//! that appear only `in_task` are legacy work now made inside a graph, still
//! visible as migration debt. `root` counts uncached legacy transitions
//! outside any retained job; `in_task` counts escapes inside a running one.
mod support;

use std::collections::BTreeMap;
use support::{program, resolve};

type Audit = &'static [(&'static str, u64)];

fn map(entries: Audit) -> BTreeMap<&'static str, u64> {
    entries.iter().copied().collect()
}

fn audit(
    source: &str,
    checks: &[(&str, &str)],
    enabled: bool,
    roots: u64,
    root: Audit,
    in_task: Audit,
    helpers: Audit,
) {
    program(source, |s, scope| {
        s.retained_member_route = enabled;
        for &(alias, expected) in checks {
            assert_eq!(resolve(s, scope, alias).unwrap(), resolve(s, scope, expected).unwrap(), "{alias}");
        }
        assert_eq!(s.store.counters.retained_member_roots, roots, "member roots");
        assert_eq!(s.store.counters.retained_runs, s.store.counters.retained_runs.max(roots));
        assert_eq!(s.route_audit.root, map(root), "root transitions (enabled={enabled})");
        assert_eq!(s.route_audit.in_task, map(in_task), "in-graph transitions (enabled={enabled})");
        assert_eq!(s.route_audit.helpers, map(helpers), "bounded helpers (enabled={enabled})");
    });
}

fn options() -> String {
    format!(
        "{}\nmodule Test {{ public alias A = Example.Data;
            public alias E = TargetData[\"sales\", \"app_\", \"_v2\", \"orders\", \"old_orders\", true] }}",
        include_str!("../../../dev-docs/examples/target-metadata/TargetOptions.garns")
    )
}

fn members() -> String {
    format!(
        "{}\nmodule Test {{ public alias A = Example.SchemaName; public alias E = \"sales\";
            public alias B = Example.Migrating; public alias F = true; public alias G = GroupedExample.SchemaName }}",
        include_str!("../../../dev-docs/examples/target-metadata/TargetMembers.garns")
    )
}

/// TargetOptions: every `ReadOption[...]` read is one member graph whose root
/// selection, `Head.Key` guards and `Head.Value` bodies run inside it. M3:
/// value-formal constraints come from graph slot nodes and callee signatures
/// from graph signature nodes (a bounded builtin lookup for admitted
/// constraints), so no in-graph `reference` or `signature` transition remains;
/// admission is a bounded helper. The remaining root work is the
/// TargetOptions/TargetData shell, the concepts KnownOptions/UniqueOptions
/// (member calls in concept bodies are not yet admitted) and the NoDuplicate*
/// checks; the in-graph escape is scalar leaves (`use-reference`, E4). M4:
/// value arguments and required value defaults are graph value requests, so
/// the 102 in-graph `use-argument` transitions are gone (no new class and the
/// same `use-reference` count: migration, not reclassification). A graph value
/// argument takes its slot from the graph signature node instead of the
/// binder re-resolving the same builtin constraint in the bound environment,
/// so 51 redundant `builtin-constraint` helper lookups disappear (283 -> 232);
/// a constraint naming an earlier formal keeps the binder's slot path. The
/// disabled maps also changed in M3:
/// the bounded builtin lookup serves the legacy route too (fewer `reference`).
/// M4b: signatures record value defaults without evaluating them, so each
/// example loses exactly one root `constant` transition (the signature-time
/// evaluation of a default the binder also formed) in both maps; no other
/// count changes.
#[test]
fn target_options_example_routes_are_pinned() {
    let checks = [("A", "E")];
    audit(&options(), &checks, false, 0, &[
        ("alias", 83), ("application", 86), ("concept", 2), ("condition", 75), ("constant", 216),
        ("member", 83), ("reference", 388), ("registration", 1), ("selection", 52), ("signature", 17),
    ], &[("use-reference", 12)], &[("admission", 462), ("builtin-constraint", 283)]);
    audit(&options(), &checks, true, 18, &[
        ("alias", 2), ("application", 35), ("concept", 2), ("condition", 3), ("constant", 69),
        ("member", 2), ("reference", 55), ("registration", 1), ("selection", 10), ("signature", 17),
    ], &[("use-reference", 321)], &[("admission", 462), ("builtin-constraint", 232)]);
}

/// TargetMembers: concepts probe resolvable members (`supports`/concept member
/// reads on module parameters and bundles), which M1b/M3 do not migrate; only
/// plain constant member reads join graphs. Recorded as later work.
#[test]
fn target_members_example_routes_are_pinned() {
    let checks = [("A", "E"), ("B", "F"), ("G", "E")];
    audit(&members(), &checks, false, 0, &[
        ("alias", 153), ("application", 288), ("concept", 53), ("condition", 167), ("constant", 236),
        ("member", 151), ("reference", 683), ("registration", 1), ("selection", 182), ("signature", 162),
        ("use-alias", 8), ("use-reference", 54),
    ], &[("use-reference", 18)], &[("admission", 1172), ("builtin-constraint", 58)]);
    audit(&members(), &checks, true, 17, &[
        ("alias", 136), ("application", 288), ("concept", 53), ("condition", 167), ("constant", 227),
        ("member", 134), ("reference", 666), ("registration", 1), ("selection", 180), ("signature", 162),
        ("use-alias", 8), ("use-reference", 54),
    ], &[("use-reference", 34)], &[("admission", 1172), ("builtin-constraint", 58)]);
}
