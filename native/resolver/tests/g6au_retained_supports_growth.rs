//! Support guards with a shared child. Conformance runs these growth
//! generators at 256 and 1024.
mod support;

use support::{program, resolve};

fn check(count: usize, one_root: bool) {
    let defaults = (0..count)
        .map(|index| {
            let previous = if index == 0 {
                "X".to_owned()
            } else {
                format!("D{}", index - 1)
            };
            format!("value D{index}:Integer = {previous} + 1")
        })
        .collect::<Vec<_>>()
        .join(", ");
    let mut source = format!(
        "module Child[value N:Integer];
         specialize[value X:Integer, {defaults}] module Child[X] requires evaluate(X > 0) {{}}
         module Parent[value N:Integer] {{public alias Result = Integer}}\n"
    );
    if one_root {
        // Token-distinct guards avoid duplicate registration. All compute Child[0]
        // from the supplied K, reject softly, and leave no viable ranking work.
        for index in 0..count {
            source.push_str(&format!("specialize[value K:Integer] module Parent[K] requires supports(Child[K + {index} - {index}]) {{}}\n"));
        }
        source.push_str("module Test {public alias Cold = Parent[0].Result; public alias Warm = Parent[0].Result; public alias Expected = Integer}");
    } else {
        source.push_str("specialize[value K:Integer] module Parent[K] requires supports(Child[0]) {}\nmodule Test {public alias ChildFirst = Child[0]\n");
        for index in 0..count {
            source.push_str(&format!("public alias Cold{index} = Parent[{index}].Result\npublic alias Warm{index} = Parent[{index}].Result\n"));
        }
        source.push('}');
    }
    program(&source, |session, scope| {
        if one_root {
            let expected = resolve(session, scope, "Expected").unwrap();
            assert_eq!(resolve(session, scope, "Cold").unwrap(), expected);
        } else {
            assert_eq!(
                resolve(session, scope, "ChildFirst").unwrap_err().code,
                "E_NO_SPECIALIZATION"
            );
            for index in 0..count {
                assert_eq!(
                    resolve(session, scope, &format!("Cold{index}"))
                        .unwrap_err()
                        .code,
                    "E_NO_SPECIALIZATION"
                );
            }
        }
        let (store, runtime, _) = session.metrics();
        assert_eq!(store.work.ordering_pairs, 0);
        assert_eq!(runtime.stall_passes, 0);
        assert_eq!(runtime.stall_graph_visits, 0);
        if one_root {
            resolve(session, scope, "Warm").unwrap();
            resolve(session, scope, "Cold").unwrap();
        } else {
            for index in (0..count).rev() {
                assert_eq!(
                    resolve(session, scope, &format!("Warm{index}"))
                        .unwrap_err()
                        .code,
                    "E_NO_SPECIALIZATION"
                );
            }
        }
    });
}

/// P3-004/P3-005/P3-007. Registry keys `supports/work:one_root` and `supports/work:consumers`.
#[test]
fn shared_child_work_scales_for_one_root_and_sequential_precompleted_consumers() {
    for one_root in [true, false] {
        for count in [256, 1024] {
            check(count, one_root);
        }
    }
}

fn positive(count: usize) {
    let mut source = String::from("module Child[value X:Integer] {}\n");
    for index in 1..=count {
        source.push_str(&format!(
            "specialize[value X:Integer] module Child[X] requires evaluate(X > {index}) {{}}\n"
        ));
    }
    source.push_str("module Parent[value N:Integer] {public alias Result = Integer}\nspecialize[value K:Integer] module Parent[K] requires supports(Child[0]) {public alias Result = Text}\nmodule Test {public alias Expected = Text\n");
    for index in 0..count {
        source.push_str(&format!("public alias Cold{index} = Parent[{index}].Result\npublic alias Warm{index} = Parent[{index}].Result\n"));
    }
    source.push('}');
    program(&source, |session, scope| {
        let initial = session.metrics().0.work;
        let expected = resolve(session, scope, "Expected").unwrap();
        for index in 0..count {
            assert_eq!(
                resolve(session, scope, &format!("Cold{index}")).unwrap(),
                expected
            );
        }
        let cold = session.metrics().0.work;
        assert_eq!(cold.ordering_pairs, initial.ordering_pairs);
        assert!(cold.node_visits > initial.node_visits);
        for index in (0..count).rev() {
            assert_eq!(
                resolve(session, scope, &format!("Warm{index}")).unwrap(),
                expected
            );
        }
    });
}

/// P3-004/P3-005. Registry key `supports/positive`.
#[test]
fn successful_child_interface_proof_is_aggregated_once_for_many_parents() {
    for count in [256, 1024] {
        positive(count);
    }
}
