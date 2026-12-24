{
    &[
        // GenericDeclarationTests.test_alias_specialization_dependent_target_failure_uses_primary
        Case {
            id: 919,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias Choose[type T] = T; specialize[type T] alias Choose[list[T]] = T.Missing; public record Row {item:Choose[list[Text]]}} export create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // GenericDeclarationTests.test_ambiguous_nested_selection_is_hard
        Case {
            id: 920,
            files: &[
                ("/virtual/generic-errors.garns", r#"module M {module Only[type A,type B]; specialize[type T] module Only[T,Text] {public type Result=Text} specialize[type U] module Only[Text,U] {public type Result=Text} public alias Read[type T] = Only[T,Text].Result; public alias Choose[type T,type U] = U; specialize[type T] alias Choose[T,Read[T]] = T; public record Row {item:Choose[Text,Text]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        // GenericDeclarationTests.test_bad_explicit_value_does_not_reject_candidates
        Case {
            id: 921,
            files: &[
                ("/virtual/generic-errors.garns", r#"module M[value N:Integer] {} specialize module M[1] {} export create M["bad"] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_callable_alias_preserves_callee_kind
        Case {
            id: 922,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Logic {public predicate Positive(v:Integer)=v>0} alias Check = Logic.Positive; module Consumer[policy P] {} export create Consumer[Check] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // GenericDeclarationTests.test_captured_and_parameterized_members_retain_selected_owner
        Case {
            id: 923,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[type T] {public record Row {id:T} public record Generic[type U] {id:U} public alias Same=Row; record Link {first:Row repeated:Row through:Same generic:Generic[T]}} export create M[Text] as one export create M[Text] as two"#),
            ],
            route: Complete,
            codes: &[],
        },
        // GenericDeclarationTests.test_chained_successful_lookup_preserves_causal_evidence
        Case {
            id: 924,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Source {public alias Inner=Text; public alias Chain=Inner;} alias Choose[module T] = T; specialize[module T] alias Choose[T] = T.Inner.Missing; module Consumer[module T] {} export create Consumer[Choose[Source]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 925,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Source {public alias Inner=Text; public alias Chain=Inner;} specialize[module T] alias Choose[T] = T.Inner.Missing; alias Choose[module T] = T; module Consumer[module T] {} export create Consumer[Choose[Source]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 926,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Source {public alias Inner=Text; public alias Chain=Inner;} alias Choose[module T] = T; specialize[module T] alias Choose[T] = T.Chain.Missing; module Consumer[module T] {} export create Consumer[Choose[Source]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 927,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Source {public alias Inner=Text; public alias Chain=Inner;} specialize[module T] alias Choose[T] = T.Chain.Missing; alias Choose[module T] = T; module Consumer[module T] {} export create Consumer[Choose[Source]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 928,
            files: &[
                ("/virtual/generic-errors.garns", r#"module Source {public alias Inner=Text;} alias Choose[module T] = T; specialize[module T] alias Choose[T] = Source.Inner.Missing; module Consumer[module T] {} export create Consumer[Choose[Source]] as x"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // GenericDeclarationTests.test_component_alias_shares_existing_allocation
        Case {
            id: 929,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Storage {} export create Storage as original alias Existing = original; module Consumer[component C] {} export create Consumer[Existing] as consumer"#),
            ],
            route: Complete,
            codes: &[],
        },
        // GenericDeclarationTests.test_constant_alias_failure_forwarded_through_dependent_target_is_hard
        Case {
            id: 930,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias Bad[type T] = 1+"x"; alias Forward[type U] = Bad[U]; alias Choose[type T] = T; specialize[type T] alias Choose[list[T]] = Forward[T]; module M {public record Row {item:Choose[list[Text]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_dependent_pattern_failure_direct_and_through_alias
        Case {
            id: 931,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias Extract[type T] = T.Missing; public alias Choose[type T,type U] = T; specialize[type T] alias Choose[T,T.Missing] = T; public record Row {item:Choose[Text,Integer]}} export create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 932,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias Extract[type T] = T.Missing; public alias Choose[type T,type U] = T; specialize[type T] alias Choose[T,Extract[T]] = T; public record Row {item:Choose[Text,Integer]}} export create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // GenericDeclarationTests.test_dependent_value_pattern_failure_direct_and_through_alias • 55.1
        Case {
            id: 933,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Label[value V:Integer] = V+"_x"; alias Choose[value V:Integer,value W:Integer] = V; specialize[value V:Integer] alias Choose[V,V+"_x"] = V; module Consumer[value N:Integer] {} export create Consumer[Choose[1,2]] as x"#),
            ],
            route: Reviewed { pending: 1, strict_exit: 1 },
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_dependent_value_pattern_failure_direct_and_through_alias • 55.2
        Case {
            id: 934,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Label[value V:Integer] = V+"_x"; alias Choose[value V:Integer,value W:Integer] = V; specialize[value V:Integer] alias Choose[V,Label[V]] = V; module Consumer[value N:Integer] {} export create Consumer[Choose[1,2]] as x"#),
            ],
            route: Reviewed { pending: 1, strict_exit: 1 },
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_general_alias_publication_preserves_non_type_targets
        Case {
            id: 935,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public module F[type T] {} public alias Chosen=F[Text]; public alias Again=F[Text];} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 936,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public profile F[type T] {} public alias Chosen=F[Text]; public alias Again=F[Text];} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 937,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public recipe read F[type T] {} public alias Chosen=F[Text]; public alias Again=F[Text];} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 938,
            files: &[
                ("/virtual/generic-errors.garns", r#"module M {public module F[type T] {} public record Row {item:F[Text]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        Case {
            id: 939,
            files: &[
                ("/virtual/generic-errors.garns", r#"module M {public module F[type T] {} public type Wrong=F[Text]} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        // GenericDeclarationTests.test_independent_list_references_do_not_become_candidate_fallback
        Case {
            id: 940,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T] = T; specialize[type T,value W:T=[One,"x"]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 941,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value W:T=[One,"x"]] alias Choose[list[T]] = T; alias Choose[type T] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 942,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T] = T; specialize[type T,value W:T=[1,TextValue]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 943,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value W:T=[1,TextValue]] alias Choose[list[T]] = T; alias Choose[type T] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 944,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T] = T; specialize[type T,value W:T=[[],One,"x"]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 945,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value W:T=[[],One,"x"]] alias Choose[list[T]] = T; alias Choose[type T] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 946,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T] = T; specialize[type T,value W:T=[Unknown]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 947,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value W:T=[Unknown]] alias Choose[list[T]] = T; alias Choose[type T] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 948,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T] = T; specialize[type T,value W:T=[[],Unknown]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 949,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value W:T=[[],Unknown]] alias Choose[list[T]] = T; alias Choose[type T] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // GenericDeclarationTests.test_list_expected_type_dependence_is_retained
        Case {
            id: 950,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T] = T; specialize[type T,value W:T=[]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 951,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T] = T; specialize[type T,value W:T=[]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[list[Integer]]]}} export create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 952,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias Choose[type T] = T; specialize[type T,value W:Integer=[]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_INVALID_VALUE"],
        },
        Case {
            id: 953,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T] = T; specialize[type T,value W:T=[1]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 954,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T] = T; specialize[type T,value W:T=[1]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[list[Integer]]]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 955,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias Choose[type T] = T; specialize[type T,value W:Integer=[1]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_list_expected_type_dependence_is_retained • 57.4
        Case {
            id: 956,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[value V:Integer] = V; specialize[value V:Integer] alias Choose[V] = [V,"x"]; module M[value N:Integer] {} export create M[Choose[1]] as x"#),
            ],
            route: Reviewed { pending: 1, strict_exit: 1 },
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_list_expected_type_dependence_is_retained
        Case {
            id: 957,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias Choose[type T] = T; specialize[type T,value W:T=[1,"x"]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_list_reference_validation_preserves_contextual_empty_inference
        Case {
            id: 958,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T] = T; specialize[type T,value W:T=[[],[]]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 959,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T] = T; specialize[type T,value W:T=[[],[]]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[list[list[Integer]]]]}} export create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // GenericDeclarationTests.test_list_validation_checks_all_siblings_before_candidate_rejection
        Case {
            id: 960,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[V+"x",1+"x"]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 961,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[V+"x",1+"x"]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 962,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[1+"x",V+"x"]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 963,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[1+"x",V+"x"]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 964,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[V+"x",Unknown]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_NAME"],
        },
        Case {
            id: 965,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[V+"x",Unknown]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_NAME"],
        },
        Case {
            id: 966,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[Unknown,V+"x"]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 967,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[Unknown,V+"x"]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 968,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[V+"x",1/2]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_UNSUPPORTED"],
        },
        Case {
            id: 969,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[V+"x",1/2]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_UNSUPPORTED"],
        },
        Case {
            id: 970,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[1/2,V+"x"]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_UNSUPPORTED"],
        },
        Case {
            id: 971,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[1/2,V+"x"]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_UNSUPPORTED"],
        },
        Case {
            id: 972,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[V+"x",[One,TextValue]]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 973,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[V+"x",[One,TextValue]]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 974,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[[One,TextValue],V+"x"]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 975,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[[One,TextValue],V+"x"]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 976,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[(V+"x"),1+"x"]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 977,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[(V+"x"),1+"x"]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 978,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[1+"x",(V+"x")]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 979,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[1+"x",(V+"x")]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 980,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[(V+"x"),Unknown]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_NAME"],
        },
        Case {
            id: 981,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[(V+"x"),Unknown]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_NAME"],
        },
        Case {
            id: 982,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[Unknown,(V+"x")]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 983,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[Unknown,(V+"x")]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 984,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[(V+"x"),1/2]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_UNSUPPORTED"],
        },
        Case {
            id: 985,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[(V+"x"),1/2]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_UNSUPPORTED"],
        },
        Case {
            id: 986,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[1/2,(V+"x")]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_UNSUPPORTED"],
        },
        Case {
            id: 987,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[1/2,(V+"x")]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_UNSUPPORTED"],
        },
        Case {
            id: 988,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[(V+"x"),[One,TextValue]]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 989,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[(V+"x"),[One,TextValue]]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 990,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[[One,TextValue],(V+"x")]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 991,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; specialize[type T,value V:Integer,value W:T=[[One,TextValue],(V+"x")]] alias Choose[list[T],V] = T; alias Choose[type T,value V:Integer] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 992,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[V+"x",One,TextValue]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 993,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[V,One,TextValue]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 994,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[V+"x",1+"x"+V]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 995,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[[V+"x"],[One,TextValue]]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 996,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias One=1; alias TextValue="x"; alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[[],V+"x",One,TextValue]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_list_validation_checks_all_siblings_before_candidate_rejection • 59.1
        Case {
            id: 997,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[V+"x"]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reviewed { pending: 1, strict_exit: 1 },
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_list_validation_checks_all_siblings_before_candidate_rejection • 59.2
        Case {
            id: 998,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[V+"x",1]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reviewed { pending: 1, strict_exit: 1 },
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_list_validation_checks_all_siblings_before_candidate_rejection • 59.3
        Case {
            id: 999,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T=[[],V+"x"]] alias Choose[list[T],V] = T; module M {public record Row {item:Choose[list[Integer],1]}} export create M as x"#),
            ],
            route: Reviewed { pending: 1, strict_exit: 1 },
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_literal_only_failure_in_dependent_expression_is_hard
        Case {
            id: 1000,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias Choose[value V:Integer] = V; specialize[value V:Integer] alias Choose[V] = V+(1+"x"); module M[value V:Integer] {} export create M[Choose[1]] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 1001,
            files: &[
                ("/virtual/generic-errors.garns", r#"specialize[value V:Integer] alias Choose[V] = V+(1+"x"); alias Choose[value V:Integer] = V; module M[value V:Integer] {} export create M[Choose[1]] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_module_alias_does_not_allocate_until_created
        Case {
            id: 1002,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Storage[type T] {public type Item=T} alias Chosen[type T] = Storage[T]; export create Chosen[Text] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // GenericDeclarationTests.test_needed_candidate_defaults_use_formal_type
        Case {
            id: 1003,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T] = T; specialize[type T,value W:list[Integer] =[]] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Text]]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1004,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias Choose[type T] = T; specialize[type T,value W:Integer="x"] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Text]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 1005,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[type T] = T; specialize[type T,value W:T="x"] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // GenericDeclarationTests.test_needed_dependent_candidate_default_rejects_candidate
        Case {
            id: 1006,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias Choose[type T] = T; specialize[type T,type U=T.Missing] alias Choose[list[T]] = U; public record Row {item:Choose[list[Text]]}} export create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // GenericDeclarationTests.test_nested_selection_dependence_does_not_escape_its_candidate
        Case {
            id: 1007,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias Literal[value N:Integer] = N; specialize alias Literal[1] = "x"; alias Bad[value P:Integer] = P; alias Choose[value V:Integer] = V; specialize[value V:Integer] alias Choose[V] = Bad[Literal[1]]; module M[value N:Integer] {} export create M[Choose[1]] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 1008,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Literal[value N:Integer] = N; specialize alias Literal[1] = "x"; alias Bad[value P:Integer] = P; alias Choose[value V:Integer] = V; specialize[value V:Integer] alias Choose[V] = Bad[Literal[V]]; module M[value N:Integer] {} export create M[Choose[1]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1009,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias Literal[type T] = 1; specialize[type T] alias Literal[list[T]] = "x"; alias Bad[value P:Integer] = P; alias Choose[type T] = 1; specialize[type T] alias Choose[list[T]] = Bad[Literal[list[Integer]]]; module M[value N:Integer] {} export create M[Choose[list[Text]]] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_nested_selection_dependence_does_not_escape_its_candidate • 61.2
        Case {
            id: 1010,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Literal[type T] = 1; specialize[type T] alias Literal[list[T]] = "x"; alias Bad[value P:Integer] = P; alias Choose[type T] = 1; specialize[type T] alias Choose[list[T]] = Bad[Literal[list[T]]]; module M[value N:Integer] {} export create M[Choose[list[Text]]] as x"#),
            ],
            route: Reviewed { pending: 1, strict_exit: 1 },
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // GenericDeclarationTests.test_nested_selection_dependence_does_not_escape_its_candidate
        Case {
            id: 1011,
            files: &[
                ("/virtual/generic-errors.garns", r#"module Known[type T] {} alias Bad[type T] = Known[Text].Missing; alias Choose[type T] = T; specialize[type T] alias Choose[list[T]] = Bad[T]; module M {public record Row {item:Choose[list[Text]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // GenericDeclarationTests.test_no_viable_nested_selection_rejects_outer_candidate
        Case {
            id: 1012,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {module Only[type T]; specialize module Only[Text] {public type Result=Text} public alias Read[type T] = Only[T].Result; public alias Choose[type T,type U] = U; specialize[type T] alias Choose[T,Read[T]] = T; public record Row {item:Choose[Integer,Text]}} export create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // GenericDeclarationTests.test_no_viable_specialization_exposes_rejection_reason
        Case {
            id: 1013,
            files: &[
                ("/virtual/generic-errors.garns", r#"module M[type A,type B]; specialize[type T] module M[T,T.Missing] {} export create M[Text,Integer] as x export create M[Integer,Text] as y"#),
            ],
            route: Reject,
            codes: &["E_NO_SPECIALIZATION", "E_NO_SPECIALIZATION"],
        },
        // GenericDeclarationTests.test_parameterized_alias_primary_full_and_partial
        Case {
            id: 1014,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias Items[type T] = list[T];  public record Row {item:Items[Text]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1015,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias Items[type T] = list[T]; specialize alias Items[Text] = Text; public record Row {item:Items[Text]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1016,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias Items[type T] = list[T]; specialize[type T] alias Items[list[T]] = T; public record Row {item:Items[Text]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // GenericDeclarationTests.test_recursive_alias_is_a_hard_error
        Case {
            id: 1017,
            files: &[
                ("/virtual/generic-errors.garns", r#"module M {public alias Loop[type T] = Loop[T]; public record Row {item:Loop[Text]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_CYCLE"],
        },
        // GenericDeclarationTests.test_selected_non_alias_body_failure_is_hard
        Case {
            id: 1018,
            files: &[
                ("/virtual/generic-errors.garns", r#"module M {module Box[type T] {public type Result=T.Missing} public alias Choose[type T,type U] = U; specialize[type T] alias Choose[T,Box[T].Result] = T; public record Row {item:Choose[Integer,Text]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        Case {
            id: 1019,
            files: &[
                ("/virtual/generic-errors.garns", r#"module M {public type Bad[type T] = T.Missing public alias Choose[type T,value N:Integer] = N; specialize[type T,value N:Bad[T]] alias Choose[T,N] = N; module Consumer[value N:Integer] {} create Consumer[Choose[Text,1]] as actual} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // GenericDeclarationTests.test_specialization_kind_mismatches_are_hard
        Case {
            id: 1020,
            files: &[
                ("/virtual/generic-errors.garns", r#"module M {public alias A[type T] = T; specialize type A[Text] = Integer public record Row {item:A[Text]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_FAMILY"],
        },
        Case {
            id: 1021,
            files: &[
                ("/virtual/generic-errors.garns", r#"module M {public record A[type T] {} specialize type A[Text] = Integer public record Row {item:A[Text]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_FAMILY"],
        },
        Case {
            id: 1022,
            files: &[
                ("/virtual/generic-errors.garns", r#"module A[type T] {} specialize record A[Text] {} export create A[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_FAMILY"],
        },
        Case {
            id: 1023,
            files: &[
                ("/virtual/generic-errors.garns", r#"module A[type T] {} specialize world A[Text] {} export create A[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_FAMILY"],
        },
        // GenericDeclarationTests.test_specialized_alias_cycles_are_typed_errors
        Case {
            id: 1024,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias Loop[type T] = T; specialize[type T] alias Loop[list[T]] = Loop[list[T]]; module M {public record Row {item:Loop[list[Text]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_CYCLE"],
        },
        Case {
            id: 1025,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias A[type T] = T; alias B[type T] = T; specialize[type T] alias A[list[T]] = B[list[T]]; specialize[type T] alias B[list[T]] = A[list[T]]; module M {public record Row {item:A[list[Text]]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_CYCLE"],
        },
        Case {
            id: 1026,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias A[type T] = T; alias B[type T] = A[T]; module M {public record Row {item:B[Text]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1027,
            files: &[
                ("/virtual/generic-errors.garns", r#"alias Grow[type T] = Grow[list[T]]; module M {public record Row {item:Grow[Text]}} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_LIMIT"],
        },
        // GenericDeclarationTests.test_type_and_record_specializations_in_both_routes
        Case {
            id: 1028,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public type Item[type T] = T specialize type Item[Text] = Integer public record Row {item:Item[Text]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1029,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public record Item[type T] {value:T} specialize record Item[Text] {value:Integer} public record Row {item:Item[Text]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1030,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public intent Item[type T] : T specialize intent Item[Text] : Integer public record Row {item:Item[Text]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1031,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public value Item[type T] = T specialize value Item[Text] = Integer public record Row {item:Item[Text]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // GenericDeclarationTests.test_unused_dependent_default_is_not_evaluated
        Case {
            id: 1032,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias Choose[type T,type U] = U; specialize[type T,type U=T.Missing] alias Choose[T,list[U]] = U; public record Row {item:Choose[Text,list[Integer]]}} export create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // GenericDeclarationTests.test_value_alias_specialization_operand_failure_uses_primary • 62.1
        Case {
            id: 1033,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias Choose[value V:Integer] = V; specialize[value V:Integer] alias Choose[V] = V+"_x" module Consumer[value N:Integer] {} export create Consumer[Choose[1]] as x"#),
            ],
            route: Reviewed { pending: 1, strict_exit: 1 },
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
    ]
}
