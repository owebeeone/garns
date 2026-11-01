//! M0 strict route audit over the documented target-metadata examples
//! (dev-docs/examples/target-metadata). The examples resolve to their
//! documented results, and every remaining legacy transition is pinned
//! exactly: an M-series step that migrates a route changes these maps on
//! purpose. `root` counts uncached legacy transitions made outside any
//! retained job; `in_task` counts escapes made while a retained job runs.
mod support;

use std::collections::BTreeMap;
use support::{program, resolve};

fn audit(map: &[(&'static str, u64)]) -> BTreeMap<&'static str, u64> {
    map.iter().copied().collect()
}

#[test]
fn target_options_example_routes_are_pinned() {
    let source = format!(
        "{}\nmodule Test {{ public alias A = Example.Data;
            public alias E = TargetData[\"sales\", \"app_\", \"_v2\", \"orders\", \"old_orders\", true] }}",
        include_str!("../../../dev-docs/examples/target-metadata/TargetOptions.garns")
    );
    program(&source, |s, scope| {
        assert_eq!(resolve(s, scope, "A").unwrap(), resolve(s, scope, "E").unwrap());
        assert_eq!(s.store.counters.retained_member_roots, 6);
        assert_eq!(
            s.route_audit.root,
            audit(&[
                ("alias", 77),
                ("concept", 2),
                ("condition", 75),
                ("member", 77),
                ("reference", 484),
                ("selection", 52),
                ("signature", 17),
            ])
        );
        assert_eq!(s.route_audit.in_task, audit(&[("use-reference", 12)]));
    });
}

#[test]
fn target_members_example_routes_are_pinned() {
    let source = format!(
        "{}\nmodule Test {{ public alias A = Example.SchemaName; public alias E = \"sales\";
            public alias B = Example.Migrating; public alias F = true; public alias G = GroupedExample.SchemaName }}",
        include_str!("../../../dev-docs/examples/target-metadata/TargetMembers.garns")
    );
    program(&source, |s, scope| {
        assert_eq!(resolve(s, scope, "A").unwrap(), resolve(s, scope, "E").unwrap());
        assert_eq!(resolve(s, scope, "B").unwrap(), resolve(s, scope, "F").unwrap());
        assert_eq!(resolve(s, scope, "G").unwrap(), resolve(s, scope, "E").unwrap());
        assert_eq!(s.store.counters.retained_member_roots, 9);
        assert_eq!(
            s.route_audit.root,
            audit(&[
                ("alias", 144),
                ("concept", 53),
                ("condition", 167),
                ("member", 142),
                ("reference", 688),
                ("selection", 182),
                ("signature", 162),
                ("use-alias", 8),
                ("use-reference", 54),
            ])
        );
        assert_eq!(s.route_audit.in_task, audit(&[("use-reference", 18)]));
    });
}
