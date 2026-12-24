{
    &[
        // RelationshipInstanceTests.test_cross_instance_inverse_values_cannot_be_assigned_to_each_other
        Case {
            id: 1147,
            files: &[
                ("/virtual/test.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}module Pair {
 public create ParentData as parents
 public query read(p:identity[parents.Parents]) {select {p.children}}
 public create ChildData[parents] as children
} create Pair as first create Pair as second
module Reads {public record Output {id:Text children:list[identity[second.children.Children]]}
 public view Wrong of Output {key(id) select {from first.parents.Parents as p
  show id=p.id,children=p.children}}}
"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_PROJECTION_TYPE"],
        },
        // RelationshipInstanceTests.test_cross_module_inverse_is_order_independent_and_instance_specific
        Case {
            id: 1148,
            files: &[
                ("/virtual/test.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}module Pair {
 public create ParentData as parents
 public query read(p:identity[parents.Parents]) {select {p.children}}
 public create ChildData[parents] as children
} create Pair as first create Pair as second"#),
            ],
            route: Complete,
            codes: &[],
        },
        // RelationshipInstanceTests.test_definition_parameter_does_not_pretend_to_preserve_selected_scalar_identity
        Case {
            id: 1149,
            files: &[
                ("/virtual/test.garns", r#"module Scalars {public intent UserId:Text public intent IssueId:Text}
module Rows[public module S:Scalars.Surface] {
 public record Issue {id:S.IssueId}
 public resource Issues of Issue {identity(id) supplied}
 public record Assignment {issue:identity[Issues] assignee:S.UserId}
 public resource Assignments of Assignment {identity(issue,assignee) natural}
}
module Bundle {
 public create Scalars as S
 public alias S as Same
 public create Rows[Same] as Work
}
module Actions[component D:Bundle.Surface] {
 requires context actor:D.S.UserId
 query Assigned() {from D.Work.Assignments as assignment
  join D.Work.Issues as issue on issue.id == assignment.issue.id
  where assignment.assignee == actor show selectedIssue=issue.id}
}
create Bundle as east create Bundle as west
create Actions[east] as eastActions create Actions[west] as westActions
"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        // RelationshipInstanceTests.test_direct_component_aliases_do_not_create_extra_relationships
        Case {
            id: 1150,
            files: &[
                ("/virtual/test.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}module Pair {
 public create ParentData as parents
 public query read(p:identity[parents.Parents]) {select {p.children}}
 public create ChildData[parents] as children public alias children as SameChildren public alias parents as SameParents
} create Pair as first create Pair as second"#),
            ],
            route: Complete,
            codes: &[],
        },
        // RelationshipInstanceTests.test_distinct_relationships_with_same_inverse_name_are_ambiguous
        Case {
            id: 1151,
            files: &[
                ("/virtual/test.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}
create ParentData as parents
create ChildData[parents] as left create ChildData[parents] as right
module Reads {query q(p:identity[parents.Parents]) {select {p.children}}}
"#),
            ],
            route: Reject,
            codes: &["E_INVERSE_AMBIGUOUS"],
        },
        // RelationshipInstanceTests.test_imported_components_and_reexport_aliases_do_not_duplicate_inverse
        Case {
            id: 1152,
            files: &[
                ("/virtual/data.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}export create ParentData as parents export create ChildData[parents] as children"#),
                ("/virtual/middle.garns", r#"import "data.garns" as data select {export children as again}"#),
                ("/virtual/test.garns", r#"import "data.garns" as data select {parents,children} import "middle.garns" as middle select {again} module Reads {query q(p:identity[parents.Parents]) {select {p.children}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // RelationshipInstanceTests.test_inherited_module_and_optional_relationship_keep_selected_owner
        Case {
            id: 1153,
            files: &[
                ("/virtual/test.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:optional identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}module Derived[component P:ParentData.Surface] inherits ChildData[P] as childData {}module Pair {
 public create ParentData as parents
 public query read(p:identity[parents.Parents]) {select {p.children}}
 public create Derived[parents] as children
} create Pair as first create Pair as second"#),
            ],
            route: Open,
            codes: &[],
        },
        // RelationshipInstanceTests.test_inverse_missing_on_other_parent_instance
        Case {
            id: 1154,
            files: &[
                ("/virtual/test.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}
create ParentData as one create ParentData as two
create ChildData[one] as children
module Reads {query q(p:identity[two.Parents]) {select {p.children}}}
"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // RelationshipInstanceTests.test_inverse_through_generic_component_contract
        Case {
            id: 1155,
            files: &[
                ("/virtual/test.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}module Pair {
 public create ParentData as parents
 public query read(p:identity[parents.Parents]) {select {p.children}}
 public create ChildData[parents] as children
} create Pair as first create Pair as second
module Consumer[component D:Pair.Surface] {
 query read(p:identity[D.parents.Parents]) {select {p.children}}
}
create Consumer[first] as firstReader create Consumer[second] as secondReader
"#),
            ],
            route: Complete,
            codes: &[],
        },
        // RelationshipInstanceTests.test_joined_query_accepts_component_aliases_without_erasing_nominal_identity
        Case {
            id: 1156,
            files: &[
                ("/virtual/test.garns", r#"module Scalars {public intent UserId:Text public intent IssueId:Text}
module Rows[public component S:Scalars.Surface] {
 public record Issue {id:S.IssueId}
 public resource Issues of Issue {identity(id) supplied}
 public record Assignment {issue:identity[Issues] assignee:S.UserId}
 public resource Assignments of Assignment {identity(issue,assignee) natural}
}
module Bundle {
 public create Scalars as S
 public alias S as Same
 public create Rows[Same] as Work
}
module Actions[component D:Bundle.Surface] {
 requires context actor:D.S.UserId
 query Assigned() {from D.Work.Assignments as assignment
  join D.Work.Issues as issue on issue.id == assignment.issue.id
  where assignment.assignee == actor show selectedIssue=issue.id}
}
create Bundle as east create Bundle as west
create Actions[east] as eastActions create Actions[west] as westActions
"#),
            ],
            route: Open,
            codes: &[],
        },
        // RelationshipInstanceTests.test_joined_query_rejects_actor_from_different_component_or_nominal_type
        Case {
            id: 1157,
            files: &[
                ("/virtual/test.garns", r#"module Scalars {public intent UserId:Text public intent IssueId:Text}
module Rows[public component S:Scalars.Surface] {
 public record Issue {id:S.IssueId}
 public resource Issues of Issue {identity(id) supplied}
 public record Assignment {issue:identity[Issues] assignee:S.UserId}
 public resource Assignments of Assignment {identity(issue,assignee) natural}
}
module Bundle {
 public create Scalars as S
 public alias S as Same
 public create Rows[Same] as Work
}
module Actions[component D:Bundle.Surface] {
 requires context actor:west.S.UserId
 query Assigned() {from D.Work.Assignments as assignment
  join D.Work.Issues as issue on issue.id == assignment.issue.id
  where assignment.assignee == actor show selectedIssue=issue.id}
}
create Bundle as east create Bundle as west
create Actions[east] as eastActions create Actions[west] as westActions
"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        Case {
            id: 1158,
            files: &[
                ("/virtual/test.garns", r#"module Scalars {public intent UserId:Text public intent IssueId:Text}
module Rows[public component S:Scalars.Surface] {
 public record Issue {id:S.IssueId}
 public resource Issues of Issue {identity(id) supplied}
 public record Assignment {issue:identity[Issues] assignee:S.UserId}
 public resource Assignments of Assignment {identity(issue,assignee) natural}
}
module Bundle {
 public create Scalars as S
 public alias S as Same
 public create Rows[Same] as Work
}
module Actions[component D:Bundle.Surface] {
 requires context actor:D.S.IssueId
 query Assigned() {from D.Work.Assignments as assignment
  join D.Work.Issues as issue on issue.id == assignment.issue.id
  where assignment.assignee == actor show selectedIssue=issue.id}
}
create Bundle as east create Bundle as west
create Actions[east] as eastActions create Actions[west] as westActions
"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        // RelationshipInstanceTests.test_private_component_and_other_world_are_not_discovered
        Case {
            id: 1159,
            files: &[
                ("/virtual/test.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}create ParentData as parents module Hidden {private create ChildData[parents] as children} create Hidden as hidden module Reads {query q(p:identity[parents.Parents]) {select {p.children}}}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        Case {
            id: 1160,
            files: &[
                ("/virtual/test.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}create ParentData as parents world Hidden {public create ChildData[parents] as children} create Hidden as hidden module Reads {query q(p:identity[parents.Parents]) {select {p.children}}}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // RelationshipInstanceTests.test_unselected_definition_and_unexported_component_do_not_supply_inverses
        Case {
            id: 1161,
            files: &[
                ("/virtual/test.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}create ParentData as parents module Reads {query q(p:identity[parents.Parents]) {select {p.children}}}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        Case {
            id: 1162,
            files: &[
                ("/virtual/data.garns", r#"module ParentData {
 public record Parent {id:Text}
 public resource Parents of Parent {identity(id) supplied}
}module ChildData[public component P:ParentData.Surface] {
 public record Child {id:Text parent:identity[P.Parents] inverse children deletion cascade}
 public resource Children of Child {identity(id) supplied}
}export create ParentData as parents create ChildData[parents] as hidden"#),
                ("/virtual/test.garns", r#"import "data.garns" as data select {parents} module Reads {query q(p:identity[parents.Parents]) {select {p.children}}}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
    ]
}
