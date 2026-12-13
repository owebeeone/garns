//! Mandatory failures keep their own sites through composition.
use super::*;

fn ordinary(fault: Issue, dep: Dep) -> Condition<Issue> {
    Condition {
        fault,
        kind: ConditionKind::AnyOf(dep),
    }
}

#[test]
fn w3_both_orders_and_both_callers_of_a_shared_alias() {
    let db = &mut Db::default();
    let [a, b, c, xs] = roots(db, [A, B, C, X]).map(|p| db.path(Element(p, 0)));
    let input = formal(db, xs);
    let fixed = Use::default();
    for left in [a, c] {
        // member alias As or alias template Cs
        let faults = [MemberAt("Missing"), MemberAt("AlsoMissing")];
        let deps = [left, b].map(|path| db.atom(path, Member));
        let failures = [0, 1].map(|i| Cause::one(faults[i], deps[i]));
        for order in [[0, 1], [1, 0]] {
            let body = db.and(&failures[order[0]], &failures[order[1]]);
            assert_eq!(
                body.conditions(),
                order.map(|i| ordinary(faults[i], deps[i]))
            );
            // Project the same body at Pick and PickB. The first *fixed*
            // condition changes with the caller, independently of order.
            for (uses, hard) in [([input, fixed], 1), ([fixed, input], 0)] {
                let site = db.site([(left, uses[0]), (b, uses[1])]);
                let probe = db.project(site, &body);
                let expected = order.map(|i| ordinary(faults[i], uses[i][Member]));
                assert_eq!(probe.conditions(), expected);
                boundary(db, &probe, &[X], false, faults[hard]);
            }
        }
    }
}

enum ArgumentState {
    Formed,
    Pending,
    Failed(Cause),
}

#[test]
fn pending_and_formed_siblings_in_all_six_argument_orders() {
    // scheduler_review_regressions.rs:206–257. Use the start of each
    // failed member spelling as its synthetic site on the guard line.
    use ArgumentState::{Failed, Formed, Pending};
    const PREFIX: &str = "specialize[...Items] module Select[Items...] requires supports(Bag[";
    let db = &mut Db::default();
    let items = db.path(Root(X));
    let first = db.path(Element(items, 0));
    let owned = db.atom(first, Member);
    let orders = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];
    for last in [
        "Pair[Items, Empty.Missing]...",
        "Empty.Missing",
        "Items.AlsoMissing...",
    ] {
        let parts = ["Items.Missing...", "Ys...", last];
        let soft = last.starts_with("Items.");
        for order in orders {
            let line = format!("{PREFIX}{}])", order.map(|i| parts[i]).join(", "));
            let at = |name| MemberInGuard {
                line: 6,
                column: line.find(name).unwrap() + 1,
            };
            let left = at("Items.Missing");
            let right = at(if soft { last } else { "Empty.Missing" });
            let deps = if soft { owned } else { Dep::default() };
            for ys in [Pending, Formed] {
                // Holder and Holder[1]
                let args = [
                    Failed(Cause::one(left, owned)),
                    ys,
                    Failed(Cause::one(right, deps)),
                ];
                let failures = order.iter().filter_map(|&i| match &args[i] {
                    Pending | Formed => None,
                    Failed(failure) => Some(failure),
                });
                let probe = db.and_all(failures);
                let mut expected = [ordinary(left, owned), ordinary(right, deps)];
                if line.find(last) < line.find(parts[0]) {
                    expected.reverse();
                }
                assert_eq!(probe.conditions(), expected);
                let report = if soft { expected[0].fault } else { right };
                boundary(db, &probe, &[X], soft, report);
            }
        }
    }
}

#[test]
fn revision_3_mandatory_boolean_operand_and_single_operand_control() {
    // §2.6 scheduler_aliases.rs:144–182, and §2.7 program 3.
    // evaluate adds no boundary. Pick owns only N, so Outer.M is
    // ambient there. The hard candidate passes its entire failure on.
    let db = &mut Db::default();
    let [outer_m, n, use_m] = roots(db, [Y, N, M]);
    let member = db.atom(outer_m, Member);
    let runtime = Cause::one(ConstantRuntime, member);
    let other = MemberAt("Empty.Key");
    let fixed = Cause::one(other, Dep::default());
    let operands = [Operand::Failed(runtime.clone()), Operand::Failed(fixed)];
    let Operand::Failed(both) = db.decisive(Boolean::And, operands) else {
        panic!("both operands fail")
    };
    let second = ordinary(other, Dep::default());
    assert_eq!(
        both.conditions(),
        [ordinary(ConstantRuntime, member), second.clone()]
    );
    let pick_one = db.site([(n, Use::default())]);
    // The direct control Outer[TypeKey].Result has no outer boundary.
    let root = db.site([(outer_m, Use::default())]);
    let result = db.project(pick_one, &runtime);
    assert_eq!(
        db.project(root, &result),
        Cause::one(ConstantRuntime, Dep::default())
    );
    let actual = formal(db, use_m);
    let outer = db.site([(outer_m, actual)]);
    for (failure, soft, report) in [(&runtime, true, ConstantRuntime), (&both, false, other)] {
        boundary(db, failure, &[N], false, ConstantRuntime);
        let alias = db.project(pick_one, failure);
        assert_eq!(&alias, failure);
        let probe = db.project(outer, &alias);
        let mut expected = vec![ordinary(ConstantRuntime, actual[Member])];
        if !soft {
            expected.push(second.clone());
        }
        assert_eq!(probe.conditions(), expected);
        boundary(db, &probe, &[M], soft, report);
    }
}
