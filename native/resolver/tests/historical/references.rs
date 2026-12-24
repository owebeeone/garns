{
    &[
        // ReferenceTests.test_aliases_do_not_hide_unused_independent_instance
        Case {
            id: 1124,
            files: &[
                ("/virtual/main.garns", "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied} } world App {public create Data as one public create Data as two alias one as same public query read() {select {same.Rows}}} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_bound_template_arguments_preserve_instance_isolation
        Case {
            id: 1125,
            files: &[
                ("/virtual/main.garns", "module Data[type T] {public record R {id:T} public resource Rows of R {identity(id) supplied}} world App {create Data[Text] as one create Data[Text] as two alias one as same query read() {select {same.Rows}}} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_change_callback_and_task_enqueue_count_as_executable_wiring
        Case {
            id: 1126,
            files: &[
                ("/virtual/main.garns", "module Data {requires pure function notify(value:Text):Boolean requires task deliver(value:Text) public record R {id:Text on change {notify(row.id)}} public operation send() {effects {enqueue deliver {value=\"x\"}}}} world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // ReferenceTests.test_default_callback_counts_context_slot_but_not_other_slot
        Case {
            id: 1127,
            files: &[
                ("/virtual/main.garns", "module Data {primitive Timestamp {} signature Clock {function now():Timestamp} requires context usedClock:Clock requires context unusedClock:Clock public record R {created:Timestamp default usedClock.now()}} world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_dependency_assertion_is_not_executable_access
        Case {
            id: 1128,
            files: &[
                ("/virtual/main.garns", "module Data {record R {id:Text} public source Used of R {key(id)} public source Unused of R {key(id)} query read() {depends {Used;Unused} select {Used}}} world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_invalid_callable_signature_blocks_coverage_without_internal_error
        Case {
            id: 1129,
            files: &[
                ("/virtual/main.garns", r#"module Data {requires pure function invalid(value:Missing):Missing} world App {create Data as data} create App as app build mainBuild {world app}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_NAME", "E_NAME"],
        },
        // ReferenceTests.test_method_without_type_parameter_still_belongs_to_its_signature_instance
        Case {
            id: 1130,
            files: &[
                ("/virtual/main.garns", "module Data[type T] {signature Contract {function ping():Boolean function accept(value:T):T} requires context worker:Contract} world App {create Data[Text] as one create Data[Integer] as two operation run() {returns {one.worker.ping()}}} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_mutation_through_identity_parameter_counts
        Case {
            id: 1131,
            files: &[
                ("/virtual/main.garns", "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied} public operation removeRow(row:identity[Rows]) {effects {remove row}} } world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // ReferenceTests.test_query_access_marks_relation_and_row_type_as_used
        Case {
            id: 1132,
            files: &[
                ("/virtual/main.garns", "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied} public query read() {select {Rows}} } world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // ReferenceTests.test_selected_specialization_and_inherited_body_are_inventoried
        Case {
            id: 1133,
            files: &[
                ("/virtual/main.garns", "module Choice[type T] {} specialize module Choice[Text] {public record R {id:Text} public resource Rows of R {identity(id) supplied}} module Child inherits Choice[Text] as choice {} world App {create Child as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_shared_relation_access_is_scoped_to_consumer_target
        Case {
            id: 1134,
            files: &[
                ("/virtual/main.garns", "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied} } create Data as sharedData world Other {public shared inherit sharedData query read() {select {Rows}}} create Other as other deployment mainDeployment {world other} world App {public shared inherit sharedData} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_templated_signature_reports_concrete_types_and_exact_used_instance
        Case {
            id: 1135,
            files: &[
                ("/virtual/main.garns", "module Data[type T] {signature Contract {function accept(value:T):T} requires context worker:Contract} world App {create Data[Text] as one create Data[Integer] as two operation run() {returns {one.worker.accept(\"text\")}}} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_two_targets_sharing_world_have_one_occurrence
        Case {
            id: 1136,
            files: &[
                ("/virtual/main.garns", "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied} } world App {create Data as data} deployment mainDeployment {world app} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_unselected_templates_and_specializations_are_excluded
        Case {
            id: 1137,
            files: &[
                ("/virtual/main.garns", "module Unused[type T] {record R {id:T} resource Rows of R {identity(id) supplied}} module Choice[type T] {} specialize module Choice[Text] {record Hidden {id:Text} resource HiddenRows of Hidden {identity(id) supplied}} world App {create Choice[Integer] as selected} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // ReferenceTests.test_unused_helpers_do_not_satisfy_required_function
        Case {
            id: 1138,
            files: &[
                ("/virtual/main.garns", "module Data {requires pure function check(value:Text):Boolean public predicate valid(value:Text)=check(value) } world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        Case {
            id: 1139,
            files: &[
                ("/virtual/main.garns", "module Data {requires pure function check(value:Text):Boolean public predicate valid(value:Text)=check(value) public operation run() {returns {valid(\"x\")}}} world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // ReferenceTests.test_unused_instances_group_by_declaration_without_losing_occurrences
        Case {
            id: 1140,
            files: &[
                ("/virtual/main.garns", "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied} } world App {create Data as one create Data as two} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_unused_named_types_warn_without_failing_coverage
        Case {
            id: 1141,
            files: &[
                ("/virtual/main.garns", "module Data {primitive Unused {} record UnusedRow {name:Text}} world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // ReferenceTests.test_unused_relation_and_fk_only_do_not_count_as_access
        Case {
            id: 1142,
            files: &[
                ("/virtual/main.garns", "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied} public record Child {identity parent:Rows} } world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_using_one_context_method_does_not_satisfy_its_other_methods
        Case {
            id: 1143,
            files: &[
                ("/virtual/main.garns", "module Data {signature Context {function used():Text function unused():Text} requires context provider:Context operation run() {returns {provider.used()}}} world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // ReferenceTests.test_validator_attached_to_referenced_type_counts_as_callback
        Case {
            id: 1144,
            files: &[
                ("/virtual/main.garns", "module Data {requires pure function valid(value:Text):Boolean intent Email:Text requires valid($) public record R {email:Email}} world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // ReferenceTests.test_view_dependency_requires_an_executable_read
        Case {
            id: 1145,
            files: &[
                ("/virtual/main.garns", "module Data {public record R {id:Text} public source Rows of R {key(id)} public view V of R {key(id) select {from Rows as r show id=r.id}} } world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        Case {
            id: 1146,
            files: &[
                ("/virtual/main.garns", "module Data {public record R {id:Text} public source Rows of R {key(id)} public view V of R {key(id) select {from Rows as r show id=r.id}} public query read() {select {V}}} world App {create Data as data} create App as app build mainBuild {world app} "),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
    ]
}
