{
    &[
        // TargetNamingTests.test_component_and_nonmodule_parameter_rejected
        Case {
            id: 1361,
            files: &[
                ("/virtual/target-naming.garns", r#"
module prefix {} module postfix {}
module Tag[public value Name:Text,public module Position=prefix] {}
module Schema[public value Name:Text,public module Position=prefix] {}
module Name[public value Name:Text] {}
module Data {} create prefix as policy export create Data as x target_scope policy"#),
            ],
            route: Reject,
            codes: &["E_TARGET_MODULE"],
        },
        Case {
            id: 1362,
            files: &[
                ("/virtual/target-naming.garns", r#"
module prefix {} module postfix {}
module Tag[public value Name:Text,public module Position=prefix] {}
module Schema[public value Name:Text,public module Position=prefix] {}
module Name[public value Name:Text] {}
module Data[type T] {create prefix as x target_scope T} export create Data[Integer] as selected"#),
            ],
            route: Reject,
            codes: &["E_TARGET_MODULE", "E_TARGET_MODULE"],
        },
        Case {
            id: 1363,
            files: &[
                ("/virtual/target-naming.garns", r#"
module prefix {} module postfix {}
module Tag[public value Name:Text,public module Position=prefix] {}
module Schema[public value Name:Text,public module Position=prefix] {}
module Name[public value Name:Text] {}
module Data {record Row {Id:Integer} resource Rows of Row target_name Integer {identity(Id) supplied}} export create Data as selected"#),
            ],
            route: Reject,
            codes: &["E_TARGET_MODULE"],
        },
        // TargetNamingTests.test_creator_binding_and_no_metadata_allocation_both_routes
        Case {
            id: 1364,
            files: &[
                ("/virtual/target-naming.garns", "\nmodule prefix {} module postfix {}\nmodule Tag[public value Name:Text,public module Position=prefix] {}\nmodule Schema[public value Name:Text,public module Position=prefix] {}\nmodule Name[public value Name:Text] {}\n\n        module Data {}\n        module Outer[value Label:Text] {\n            public create Data as child target_scope Tag[Label+\"_child\"]\n        }\n        export create Outer[\"crm\"] as selected target_scope Schema[\"outer\"]\n        "),
            ],
            route: Open,
            codes: &[],
        },
        // TargetNamingTests.test_defaults_custom_modules_aliases_and_specializations
        Case {
            id: 1365,
            files: &[
                ("/virtual/target-naming.garns", "\nmodule prefix {} module postfix {}\nmodule Tag[public value Name:Text,public module Position=prefix] {}\nmodule Schema[public value Name:Text,public module Position=prefix] {}\nmodule Name[public value Name:Text] {}\n\n        module Custom[value N:Text] {}\n        specialize module Custom[\"crm\"] {}\n        alias Selected = Custom[\"c\"+\"rm\"]\n        module Data {}\n        export create Data as a target_scope Tag[\"crm\"]\n        export create Data as b target_scope Tag[\"crm\",prefix]\n        export create Data as c target_scope Selected\n        "),
            ],
            route: Complete,
            codes: &[],
        },
        // TargetNamingTests.test_forwarded_module_parameter_both_routes
        Case {
            id: 1366,
            files: &[
                ("/virtual/target-naming.garns", "\nmodule prefix {} module postfix {}\nmodule Tag[public value Name:Text,public module Position=prefix] {}\nmodule Schema[public value Name:Text,public module Position=prefix] {}\nmodule Name[public value Name:Text] {}\n\n        module Data {}\n        module Outer[module Scope] {public create Data as child target_scope Scope}\n        export create Outer[Tag[\"crm\"]] as selected\n        "),
            ],
            route: Open,
            codes: &[],
        },
        // TargetNamingTests.test_invalid_attachments_are_resolution_errors
        Case {
            id: 1367,
            files: &[
                ("/virtual/target-naming.garns", r#"
module prefix {} module postfix {}
module Tag[public value Name:Text,public module Position=prefix] {}
module Schema[public value Name:Text,public module Position=prefix] {}
module Name[public value Name:Text] {}
module Data {} export create Data as x target_scope Integer"#),
            ],
            route: Reject,
            codes: &["E_TARGET_MODULE"],
        },
        Case {
            id: 1368,
            files: &[
                ("/virtual/target-naming.garns", r#"
module prefix {} module postfix {}
module Tag[public value Name:Text,public module Position=prefix] {}
module Schema[public value Name:Text,public module Position=prefix] {}
module Name[public value Name:Text] {}
module Data {} export create Data as x target_scope Missing"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 1369,
            files: &[
                ("/virtual/target-naming.garns", r#"
module prefix {} module postfix {}
module Tag[public value Name:Text,public module Position=prefix] {}
module Schema[public value Name:Text,public module Position=prefix] {}
module Name[public value Name:Text] {}
module Data {} export create Data as x target_scope Tag[1]"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 1370,
            files: &[
                ("/virtual/target-naming.garns", r#"
module prefix {} module postfix {}
module Tag[public value Name:Text,public module Position=prefix] {}
module Schema[public value Name:Text,public module Position=prefix] {}
module Name[public value Name:Text] {}
module Data {} export create Data as x target_scope Tag"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        Case {
            id: 1371,
            files: &[
                ("/virtual/target-naming.garns", r#"
module prefix {} module postfix {}
module Tag[public value Name:Text,public module Position=prefix] {}
module Schema[public value Name:Text,public module Position=prefix] {}
module Name[public value Name:Text] {}
module Data {} export create Data as x target_scope prefix[1]"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
    ]
}
