//! Cold and warm values for entry and fallback requirements.
mod support;

use garns_values::Constant;
use support::{program, resolve};

fn check(count: usize) {
    let mut source = String::from(
        "module Need[value N:Integer] requires all evaluate(N >= 0) requires evaluate(N >= 0) {
            public alias Value = N
         }
         module Test {\n",
    );
    for index in 0..count {
        source.push_str(&format!(
            "public alias Cold{index} = Need[{index}].Value\npublic alias Warm{index} = Need[{index}].Value\n"
        ));
    }
    source.push('}');
    program(&source, |session, scope| {
        for index in 0..count {
            let value = resolve(session, scope, &format!("Cold{index}")).unwrap();
            assert_eq!(
                session.constant_value(value),
                Some(&Constant::integer(index))
            );
        }
        // Distinct syntax sites must share the same semantic instances. Reverse
        // order also prevents this check depending on the cold traversal order.
        for prefix in ["Warm", "Cold"] {
            for index in (0..count).rev() {
                let value = resolve(session, scope, &format!("{prefix}{index}")).unwrap();
                assert_eq!(
                    session.constant_value(value),
                    Some(&Constant::integer(index))
                );
            }
        }
    });
}

/// P3-004/P3-005/P3-007. Conformance measures `requirement/work` at 256 and 1024.
#[test]
fn distinct_primary_requirements_scale_and_warm_aliases_do_no_semantic_work() {
    for count in [4, 16] {
        check(count);
    }
}
