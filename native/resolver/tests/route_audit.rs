//! Production resolver route audit over the documented target-metadata examples.
//! All nested semantic work must stay in the scheduler, including warm requests.
mod support;

use support::{program, resolve};

fn audit(source: &str, checks: &[(&str, &str)]) {
    program(source, |s, scope| {
        for &(alias, expected) in checks {
            assert_eq!(
                resolve(s, scope, alias).unwrap(),
                resolve(s, scope, expected).unwrap(),
                "{alias}"
            );
        }
        assert!(
            s.route_audit.root.is_empty(),
            "legacy root transitions: {:?}",
            s.route_audit.root
        );
        assert!(
            s.route_audit.in_task.is_empty(),
            "legacy nested transitions: {:?}",
            s.route_audit.in_task
        );
        assert!(s.route_audit.scheduler.get("entry").copied().unwrap_or(0) > 0);
        let cold = s.route_audit.scheduler.clone();
        let before = s.metrics().1;
        assert!(before.unique_tasks > 0 && before.polls > 0);
        for &(alias, expected) in checks.iter().rev() {
            assert_eq!(
                resolve(s, scope, alias).unwrap(),
                resolve(s, scope, expected).unwrap(),
                "{alias}"
            );
        }
        assert_eq!(
            s.route_audit.scheduler, cold,
            "warm roots must reuse their completed producers"
        );
        let after = s.metrics().1;
        assert_eq!(after.unique_tasks, before.unique_tasks);
        assert_eq!(after.polls, before.polls);
        assert!(s.route_audit.root.is_empty());
        assert!(s.route_audit.in_task.is_empty());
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

#[test]
fn target_options_example_stays_in_the_scheduler() {
    audit(&options(), &[("A", "E")]);
}

#[test]
fn target_members_example_stays_in_the_scheduler() {
    audit(&members(), &[("A", "E"), ("B", "F"), ("G", "E")]);
}
