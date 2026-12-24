{
    &[
        // CandidateCarryoverTests.test_carried_programs_keep_their_promoted_outcome
        Case {
            id: 41,
            files: &[
                ("/virtual/test.garns", r#"concept C[type T] = evaluate(C[T]) module M[type T] requires evaluate(C[T]) {} create M[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONCEPT_CYCLE"],
        },
        Case {
            id: 42,
            files: &[
                ("/virtual/test.garns", r#"concept Positive[value N:Integer = 1] = evaluate(N > 0) module M[type T] requires evaluate(Positive) {} create M[Text] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 43,
            files: &[
                ("/virtual/test.garns", r#"concept Positive[value N:Integer = 1] = evaluate(N > 0) module Outer[value N:Integer] {public concept Captured[value Extra:Integer = 0] = evaluate(Positive[N + Extra]) public module Inner[value Extra:Integer = 0] requires evaluate(Captured[Extra]) {} create Inner as inner} create Outer[2] as outer"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 44,
            files: &[
                ("/virtual/test.garns", r#"module Provider {public alias enabled = (1);} module Consumer[module M] {record Fallback {id:Integer}} specialize[module M] module Consumer[M] requires evaluate(M.enabled) {} create Consumer[Provider] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 45,
            files: &[
                ("/virtual/test.garns", r#"module Provider {} concept HasKey[module M] = supports(M.Key) module Consumer[module M] requires evaluate(HasKey[M]) {} create Consumer[Provider] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 46,
            files: &[
                ("/virtual/test.garns", r#"module M[value N:Integer] {} specialize[value N:Integer] module M[N] requires evaluate(N > 0) {} specialize[value N:Integer] module M[N] requires evaluate(N < 0) {} create M[1] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 47,
            files: &[
                ("/virtual/test.garns", r#"module M[value N:Integer] {} specialize[value N:Integer] module M[N] requires evaluate(N > 0) {} specialize[value N:Integer] module M[N] requires evaluate(N >= 0) {} create M[1] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        Case {
            id: 48,
            files: &[
                ("/virtual/test.garns", r#"module Provider {public alias enabled = (false);} module Consumer[module M] requires evaluate(M.enabled) {} create Consumer[Provider] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 49,
            files: &[
                ("/virtual/test.garns", r#"module Provider {public alias enabled = (false);} module Consumer[module M] requires supports(M.enabled) {} create Consumer[Provider] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 50,
            files: &[
                ("/virtual/test.garns", r#"module Provider {public alias enabled = (true);} module Consumer[module M] requires evaluate(M.enabled) {} create Consumer[Provider] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 51,
            files: &[
                ("/virtual/test.garns", r#"module Provider {public alias enabled = (true);} module Consumer[module M] requires supports(M.enabled) {} create Consumer[Provider] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 52,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.Missing) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 53,
            files: &[
                ("/virtual/test.garns", r#"concept Positive[value N:Integer] = evaluate(N > 0) module M[value N:Integer] requires evaluate(N > 0) {} create M[0] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 54,
            files: &[
                ("/virtual/test.garns", r#"concept Positive[value N:Integer] = evaluate(N > 0) module M[value N:Integer] requires evaluate(N > 0) {} create M[1] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 55,
            files: &[
                ("/virtual/test.garns", r#"concept Positive[value N:Integer] = evaluate(N > 0) module M[value N:Integer] requires evaluate(Positive[N]) {} create M[0] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 56,
            files: &[
                ("/virtual/test.garns", r#"concept Positive[value N:Integer] = evaluate(N > 0) module M[value N:Integer] requires evaluate(Positive[N]) {} create M[1] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 57,
            files: &[
                ("/virtual/test.garns", r#"concept Broken[type T] = supports(Unknown.Member) module M[type T] {} specialize[type T] module M[T] requires evaluate(Broken[T]) {} create M[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 58,
            files: &[
                ("/virtual/test.garns", r#"module M[value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {} specialize module M[0] {} create M[0] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 59,
            files: &[
                ("/virtual/test.garns", r#"module M[value N:Integer] requires all evaluate(N >= 0) {} specialize module M[-1] {} create M[-1] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 60,
            files: &[
                ("/virtual/test.garns", r#"module M[type T] requires evaluate(false) {} create M[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 61,
            files: &[
                ("/virtual/test.garns", r#"module M[type T] requires evaluate(true) {} create M[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 62,
            files: &[
                ("/virtual/test.garns", r#"concept Countdown[value N:Integer] = evaluate(Countdown[N - 1]) specialize concept Countdown[0] = evaluate(true) module M[value N:Integer] requires evaluate(Countdown[N]) {} create M[3] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 63,
            files: &[
                ("/virtual/test.garns", r#"concept C[type T] = evaluate(true) specialize concept C[Text] = evaluate(false) module M[type T] requires evaluate(C[T]) {} create M[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 64,
            files: &[
                ("/virtual/test.garns", r#"module P {public alias enabled = (1);} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.enabled + "x") {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 65,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] requires evaluate(1 / 0) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_UNSUPPORTED"],
        },
        Case {
            id: 66,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] requires supports(1 / 0) {} create F[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 67,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] {} specialize[type T] module F[T] requires supports(1 + "x") {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 68,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] {} specialize[type T] module F[T] requires supports(1 < "x") {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 69,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] {} specialize[type T] module F[T] requires supports(1 and 2) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 70,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] {} specialize[type T] module F[T] requires supports(not 1) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 71,
            files: &[
                ("/virtual/test.garns", r#"module P {public alias enabled = (1);} module F[module M] requires supports(M.enabled / 0) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 72,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] requires evaluate(true) or supports(Unknown) {} create F[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 73,
            files: &[
                ("/virtual/test.garns", r#"module P {private type Key=Integer} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.Key) and evaluate(true) {record Selected {id:Integer}} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 74,
            files: &[
                ("/virtual/test.garns", r#"module P {public type Key=Integer} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.Key) and evaluate(true) {record Selected {id:Integer}} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 75,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.Key) and evaluate(true) {record Selected {id:Integer}} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 76,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.Missing) and evaluate(M.Missing) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 77,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T,type U=Unknown] {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[M.Missing]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 78,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T,type U] {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[M.Missing,Text,Unknown]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY", "E_NAME"],
        },
        Case {
            id: 79,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T,type U] {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[M.Missing,Unknown]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 80,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T,type U] {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[Text,M.Missing,Unknown]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY", "E_NAME"],
        },
        Case {
            id: 81,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T,type U] {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[Unknown,M.Missing]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 82,
            files: &[
                ("/virtual/test.garns", r#"module P {public module Store[type T] {}} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.Store) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 83,
            files: &[
                ("/virtual/test.garns", r#"module P {public module Store[type T] {}} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.Store[Text,Text]) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 84,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T] {} alias Via[type T] = Target[T]; module F[module M] {} specialize[module M] module F[M] requires supports(Target[M,M]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY", "E_ARGUMENT_KIND"],
        },
        Case {
            id: 85,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T] {} alias Via[type T] = Target[T]; module F[module M] {} specialize[module M] module F[M] requires supports(Via[M,M]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY", "E_ARGUMENT_KIND"],
        },
        Case {
            id: 86,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T] {} alias Via[type T] = Target[T]; module F[module M] {} specialize[module M] module F[M] requires supports(list[M,M]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY", "E_ARGUMENT_KIND"],
        },
        Case {
            id: 87,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M] {} specialize[module M] module F[M] requires supports(list[M.Missing,Unknown]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY", "E_NAME"],
        },
        Case {
            id: 88,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M] {} specialize[module M] module F[M] requires supports(object[1,M]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND", "E_ARGUMENT_KIND"],
        },
        Case {
            id: 89,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M] {} specialize[module M] module F[M] requires supports(object[M,1]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND", "E_ARGUMENT_KIND"],
        },
        Case {
            id: 90,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.check(1+"x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 91,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer)=Unknown} alias Forward[module M] = M.check; module F[module M] requires supports((Forward[M])("x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME", "E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 92,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer)=Unknown} alias Forward[module M] = M.check; module F[module M] requires supports((Forward[M])(1)) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 93,
            files: &[
                ("/virtual/test.garns", r#"module F[value N:Integer] {} specialize module F[1+1] requires evaluate(true) {} specialize module F[2] requires evaluate(false) {} create F[2] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 94,
            files: &[
                ("/virtual/test.garns", r#"concept C[value N:Integer] = evaluate(C[N+1]) module F[value N:Integer] requires evaluate(C[N]) {} create F[0] as x"#),
            ],
            route: Reject,
            codes: &["E_CONCEPT_LIMIT"],
        },
        Case {
            id: 95,
            files: &[
                ("/virtual/test.garns", r#"alias Same=Text; module F[type T] {} specialize module F[Same] requires evaluate(true) {} specialize module F[Text] requires evaluate(true) {} module Unrelated {} create Unrelated as x"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_SPECIALIZATION"],
        },
        Case {
            id: 96,
            files: &[
                ("/virtual/test.garns", r#"module F[value N:Integer] {} specialize module F[1+1] requires evaluate(true) {} specialize module F[2] requires evaluate(true) {} module Unrelated {} create Unrelated as x"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_SPECIALIZATION"],
        },
        Case {
            id: 97,
            files: &[
                ("/virtual/test.garns", r#"concept C[type T=Integer] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type U] concept C[list[U]] = evaluate(C[U]) module F[type T] requires evaluate(C[T]) {} create F[Integer] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 98,
            files: &[
                ("/virtual/test.garns", r#"concept C[type T=Integer] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type U] concept C[list[U]] = evaluate(C[U]) module F[type T] requires evaluate(C[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 99,
            files: &[
                ("/virtual/test.garns", r#"concept C[type T=Integer] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type U] concept C[list[U]] = evaluate(C[U]) module F[type T] requires evaluate(C[T]) {} create F[list[Integer]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 100,
            files: &[
                ("/virtual/test.garns", r#"concept C[type T=Integer] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type U] concept C[list[U]] = evaluate(C[U]) module F[type T] requires evaluate(C[T]) {} create F[list[Text]] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 101,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T] {} alias Via[type T] = Target[T]; module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(Target[M]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        Case {
            id: 102,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T] {} alias Via[type T] = Target[T]; module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(list[M]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        // CandidateCarryoverTests.test_carried_programs_keep_their_promoted_outcome • 3.2
        Case {
            id: 103,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T]; alias Via[type T] = Target[T]; module F[type T] {record Fallback {id:Integer}} specialize[type T] module F[T] requires supports(Target[T]) {} create F[Text] as x"#),
            ],
            route: Reviewed { pending: 2, strict_exit: 1 },
            codes: &["E_NO_SPECIALIZATION"],
        },
        // CandidateCarryoverTests.test_carried_programs_keep_their_promoted_outcome • 3.3
        Case {
            id: 104,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T]; alias Via[type T] = Target[T]; module F[type T] {record Fallback {id:Integer}} specialize[type T] module F[T] requires supports(Via[T]) {} create F[Text] as x"#),
            ],
            route: Reviewed { pending: 2, strict_exit: 1 },
            codes: &["E_NO_SPECIALIZATION"],
        },
        // CandidateCarryoverTests.test_carried_programs_keep_their_promoted_outcome
        Case {
            id: 105,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer)=Unknown} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.check("x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 106,
            files: &[
                ("/virtual/test.garns", r#"alias Bad=(1+"x"); concept Check[type T] = evaluate(Bad) alias Wrapped[type T] = Check[T];  module F[type T] {} specialize[type T] module F[T] requires evaluate(Bad) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 107,
            files: &[
                ("/virtual/test.garns", r#"alias Bad=(1+"x"); concept Check[type T] = evaluate(Bad) alias Wrapped[type T] = Check[T];  module F[type T] {} specialize[type T] module F[T] requires evaluate(Check[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 108,
            files: &[
                ("/virtual/test.garns", r#"alias Bad=(1+"x"); concept Check[type T] = evaluate(Bad) alias Wrapped[type T] = Check[T];  module F[type T] {} specialize[type T] module F[T] requires evaluate(Wrapped[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 109,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T] {record Bad {id:Unknown}} concept Check[type T] = supports(Target[T]) alias Wrapped[type T] = Check[T];  module F[type T] {} specialize[type T] module F[T] requires evaluate(Check[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 110,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T] {record Bad {id:Unknown}} concept Check[type T] = supports(Target[T]) alias Wrapped[type T] = Check[T];  module F[type T] {} specialize[type T] module F[T] requires evaluate(Wrapped[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 111,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T] {record Bad {id:Unknown}} concept Check[type T] = supports(Target[T]) alias Wrapped[type T] = Check[T];  module F[type T] {} specialize[type T] module F[T] requires supports(Target[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 112,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T] {} specialize module Target[Text] requires evaluate(true) {} specialize module Target[Text] requires evaluate(1>0) {} concept Check[type T] = supports(Target[T]) alias Wrapped[type T] = Check[T];  module F[type T] {} specialize[type T] module F[T] requires evaluate(Check[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        Case {
            id: 113,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T] {} specialize module Target[Text] requires evaluate(true) {} specialize module Target[Text] requires evaluate(1>0) {} concept Check[type T] = supports(Target[T]) alias Wrapped[type T] = Check[T];  module F[type T] {} specialize[type T] module F[T] requires evaluate(Wrapped[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        Case {
            id: 114,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T] {} specialize module Target[Text] requires evaluate(true) {} specialize module Target[Text] requires evaluate(1>0) {} concept Check[type T] = supports(Target[T]) alias Wrapped[type T] = Check[T];  module F[type T] {} specialize[type T] module F[T] requires supports(Target[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        Case {
            id: 115,
            files: &[
                ("/virtual/test.garns", r#"concept F[type T] = evaluate(true) specialize[type T] concept F[list[T]] requires evaluate(true) = evaluate(true) specialize[type U] concept F[list[U]] requires evaluate(true) = evaluate(false) module Unrelated {} create Unrelated as x"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_SPECIALIZATION"],
        },
        Case {
            id: 116,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] {} specialize module F[Text] requires evaluate(true) {} specialize module F[Text] requires evaluate(true) {} module Unrelated {} create Unrelated as x"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_SPECIALIZATION"],
        },
        Case {
            id: 117,
            files: &[
                ("/virtual/test.garns", r#"concept First[type T] = evaluate(Second[T]) concept Second[type T] = evaluate(First[T]) module F[type T] {} specialize[type T] module F[T] requires evaluate(First[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONCEPT_CYCLE"],
        },
        Case {
            id: 118,
            files: &[
                ("/virtual/test.garns", r#"module M {public alias Item requires evaluate(false) =Integer; public alias Selected=Item;} create M as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 119,
            files: &[
                ("/virtual/test.garns", r#"module M {public alias Item requires evaluate(true) =Integer; public alias Selected=Item;} create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 120,
            files: &[
                ("/virtual/test.garns", r#"module M {public concept Item requires evaluate(false) =evaluate(true) public alias Selected=Item;} create M as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 121,
            files: &[
                ("/virtual/test.garns", r#"module M {public concept Item requires evaluate(true) =evaluate(true) public alias Selected=Item;} create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 122,
            files: &[
                ("/virtual/test.garns", r#"module M {public intent Item requires evaluate(false) :Integer public alias Selected=Item;} create M as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 123,
            files: &[
                ("/virtual/test.garns", r#"module M {public intent Item requires evaluate(true) :Integer public alias Selected=Item;} create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 124,
            files: &[
                ("/virtual/test.garns", r#"module M {public record Item requires evaluate(false) {id:Integer} public alias Selected=Item;} create M as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 125,
            files: &[
                ("/virtual/test.garns", r#"module M {public record Item requires evaluate(true) {id:Integer} public alias Selected=Item;} create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 126,
            files: &[
                ("/virtual/test.garns", r#"module M {public trait Item requires evaluate(false) {id:Integer} public alias Selected=Item;} create M as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 127,
            files: &[
                ("/virtual/test.garns", r#"module M {public trait Item requires evaluate(true) {id:Integer} public alias Selected=Item;} create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 128,
            files: &[
                ("/virtual/test.garns", r#"module M {public type Item requires evaluate(false) =Integer public alias Selected=Item;} create M as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 129,
            files: &[
                ("/virtual/test.garns", r#"module M {public type Item requires evaluate(true) =Integer public alias Selected=Item;} create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 130,
            files: &[
                ("/virtual/test.garns", r#"module M {public value Item requires evaluate(false) =Integer public alias Selected=Item;} create M as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 131,
            files: &[
                ("/virtual/test.garns", r#"module M {public value Item requires evaluate(true) =Integer public alias Selected=Item;} create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 132,
            files: &[
                ("/virtual/test.garns", r#"module Provider {public type Key=Integer} module Missing {} module Outer[module M] {public module Inner requires supports(M.Key) {}}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 133,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T] {} specialize[type T] module Target[T] requires evaluate(false) {} module F[type T] requires supports(Target[T]) {} create F[Text] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 134,
            files: &[
                ("/virtual/test.garns", r#"module Box[value N:Integer] {} module Outer[value N:Integer] {public concept Positive = evaluate(N>0) public alias result=Positive; public alias A=Box[1+1]; public alias B=Box[2];} create Outer[1] as positive create Outer[-1] as negative"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 135,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Target[type T,value V:T] {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[M.Missing,1+"x"]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 136,
            files: &[
                ("/virtual/test.garns", r#"module Provider[public type Item] {} module Choose[type T] {} alias Later=future; specialize module Choose[Later.Item] requires evaluate(true) {} create Choose[Text] as chosen create Provider[Text] as future"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 137,
            files: &[
                ("/virtual/test.garns", r#"alias Same=(1+1); module F[value N:Integer] requires evaluate(false) {} specialize module F[Same] requires evaluate(true) {} module Unrelated {} create Unrelated as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 138,
            files: &[
                ("/virtual/test.garns", r#"module Root {public module Target[type T] {public type Item=T} public module F[type T] {} specialize[type T] module F[T] requires supports(Target[T]) and evaluate(false) {} public alias Later=Target[Text]; create F[Text] as f} create Root as root"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 139,
            files: &[
                ("/virtual/test.garns", r#"concept C[value N:Integer] = evaluate(N>0) module M {public alias A=C[2];
 public alias B=C[1+1];} create M as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 140,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T] {record Bad {field:Unknown}} module F[type T] {} specialize[type T] module F[T] requires supports(Target[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 141,
            files: &[
                ("/virtual/test.garns", r#"module Target[type T] {} specialize module Target[Text] requires evaluate(true) {} specialize module Target[Text] requires evaluate(1 > 0) {} module F[type T] {} specialize[type T] module F[T] requires supports(Target[T]) {} create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        Case {
            id: 142,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Provider[module R] {public predicate check(x:R.Missing)=true} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.check(1)) {} create F[Provider[P]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 143,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Provider[module R] {public predicate check(x:R.Missing,y:Unknown)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.check("x",1)) {} create F[Provider[P]] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 144,
            files: &[
                ("/virtual/test.garns", r#"module P {} module Provider[module R] {requires pure function check(x:R.Missing):Unknown} module F[module M] {} specialize[module M] module F[M] requires supports(M.check("x",1)) {} create F[Provider[P]] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 145,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M] {record Fallback {id:Integer}} specialize[module X,type A=X.Missing,type B=Text] module F[X] {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 146,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M] {record Fallback {id:Integer}} specialize[module X,type A=X.Missing,type B=Unknown] module F[X] {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 147,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M,type A,type B] {record Fallback {id:Integer}} specialize[module X] module F[X,Unknown,X.Missing] {} create F[P,Text,Text] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 148,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M,type A,type B] {record Fallback {id:Integer}} specialize[module X] module F[X,X.Missing,Text] {} create F[P,Text,Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 149,
            files: &[
                ("/virtual/test.garns", r#"module P {} module F[module M,type A,type B] {record Fallback {id:Integer}} specialize[module X] module F[X,X.Missing,Unknown] {} create F[P,Text,Text] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 150,
            files: &[
                ("/virtual/test.garns", r#"module P {requires pure function f(x:Integer):Boolean requires value flag:Boolean public signature S {function f(x:Integer):Boolean}} module F[module M] requires supports(M.S.f(1)) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 151,
            files: &[
                ("/virtual/test.garns", r#"module P {requires pure function f(x:Integer):Boolean requires value flag:Boolean public signature S {function f(x:Integer):Boolean}} module F[module M] requires supports(M.f(1) and M.flag) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 152,
            files: &[
                ("/virtual/test.garns", r#"module P {requires pure function f(x:Integer):Boolean requires value flag:Boolean public signature S {function f(x:Integer):Boolean}} module F[module M] requires supports(M.f(1)) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 153,
            files: &[
                ("/virtual/test.garns", r#"module P {requires pure function f(x:Integer):Boolean requires value flag:Boolean public signature S {function f(x:Integer):Boolean}} module F[module M] requires supports(M.flag) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 154,
            files: &[
                ("/virtual/test.garns", r#"module P {requires pure function f(x:Integer):Boolean requires value flag:Boolean public signature S {function f(x:Integer):Boolean}} module F[module M] requires supports(not M.flag) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 155,
            files: &[
                ("/virtual/test.garns", r#"module P {requires pure function f(x:Integer):Boolean} module F[module M] requires evaluate(M.f(1)) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_UNSUPPORTED"],
        },
        Case {
            id: 156,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer,y:Text)=Unknown} module F[module M] requires supports(M.check("x",1)) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME", "E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 157,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer,y:Text)=Unknown} module F[module M] requires supports(M.check(1,"x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 158,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer,y:Text)=Unknown} module F[module M] requires supports(M.check(1,x=2)) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME", "E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 159,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer,y:Text)=Unknown} module F[module M] requires supports(M.check(x=1)) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME", "E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 160,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer,y:Text)=Unknown} module F[module M] requires supports(M.check(x=1,x=2)) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME", "E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 161,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer,y:Text)=Unknown} module F[module M] requires supports(M.check(x=1,z="x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME", "E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 162,
            files: &[
                ("/virtual/test.garns", r#"module P {public predicate check(x:Integer,y:Text)=Unknown} module F[module M] requires supports(M.check(y="x",x=1)) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 163,
            files: &[
                ("/virtual/test.garns", r#"module Root {public alias Bad=(1+"x"); public concept Broken[type T] = evaluate(Bad) public alias Via[type T] = Broken[T]; module F[type T] requires evaluate(true) or evaluate(Bad) {} create F[Text] as f} create Root as root"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 164,
            files: &[
                ("/virtual/test.garns", r#"module Root {public alias Bad=(1+"x"); public concept Broken[type T] = evaluate(Bad) public alias Via[type T] = Broken[T]; module F[type T] requires evaluate(true) or evaluate(Broken[T]) {} create F[Text] as f} create Root as root"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 165,
            files: &[
                ("/virtual/test.garns", r#"module Root {public alias Bad=(1+"x"); public concept Broken[type T] = evaluate(Bad) public alias Via[type T] = Broken[T]; module F[type T] requires evaluate(true) or evaluate(Via[T]) {} create F[Text] as f} create Root as root"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 166,
            files: &[
                ("/virtual/test.garns", r#"module Provider {} module Choose[component C,type R];
specialize[component X] module Choose[X,X.First] {}
specialize[component X] module Choose[X,X.Second] {}
create Provider as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Reject,
            codes: &["E_NO_SPECIALIZATION"],
        },
        Case {
            id: 167,
            files: &[
                ("/virtual/test.garns", r#"module Provider {} module Choose[component C,type R]; specialize[component X] module Choose[X,X.Item] {} module Parent[component P] {create Choose[P,Text] as child} create Provider as provider create Parent[provider] as first create Parent[provider] as second"#),
            ],
            route: Reject,
            codes: &["E_NO_SPECIALIZATION"],
        },
        Case {
            id: 168,
            files: &[
                ("/virtual/test.garns", r#"module Provider {} module Choose[component C,type R] {} specialize[component X] module Choose[X,X.Item] {} create Provider as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 169,
            files: &[
                ("/virtual/test.garns", r#"module Provider {public type Item=Unknown} module Choose[component C,type R] {} specialize[component X] module Choose[X,X.Item] {} create Provider as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 170,
            files: &[
                ("/virtual/test.garns", r#"module Provider[public type Item] {} module Choose[module M,type R] {record Fallback {id:R}} specialize[module X] module Choose[X,X.Item] {record Selected {id:X.Item}} create Provider[Text] as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 171,
            files: &[
                ("/virtual/test.garns", r#"module Provider {public record Container {id:Text}} module Choose[component C,type R] {} specialize[component X] module Choose[X,X.Container.Absent] {} create Provider as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CandidateCarryoverTests.test_carried_programs_keep_their_promoted_outcome • 3.16
        Case {
            id: 172,
            files: &[
                ("/virtual/test.garns", r#"module Provider[public type Item] {} module Choose[component C,type R,type S] {} specialize[component X,type V] module Choose[X,X.Item,V] {record General {id:Text}} specialize[component Y] module Choose[Y,Y.Item,Integer] {record Specific {id:Text}} create Provider[Text] as provider create Choose[provider,Text,Integer] as chosen"#),
            ],
            route: Reviewed { pending: 0, strict_exit: 0 },
            codes: &[],
        },
        // CandidateCarryoverTests.test_carried_programs_keep_their_promoted_outcome
        Case {
            id: 173,
            files: &[
                ("/virtual/test.garns", r#"module Provider[public type Item] {} module Choose[component C,type R] {record Fallback {id:R}} specialize[component X] module Choose[X,X.Item] {record Selected {id:X.Item}} create Provider[Text] as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 174,
            files: &[
                ("/virtual/test.garns", r#"module Choose[type T,type R] {record Fallback {id:R}} specialize[type X] module Choose[X,X.Item] {} create Choose[Text,Integer] as chosen"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 175,
            files: &[
                ("/virtual/test.garns", r#"module Provider {public record Shape {Item:Text}} module Choose[type T,type R] {record Fallback {id:R}} specialize[type X] module Choose[X,X.Item] {} create Provider as provider create Choose[provider.Shape,Text] as chosen"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 176,
            files: &[
                ("/virtual/test.garns", r#"module Provider {} module Choose[component C,type R] {record Fallback {id:R}} specialize[component X] module Choose[X,X.Item] {record Selected {id:Text}} create Provider as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 177,
            files: &[
                ("/virtual/test.garns", r#"module Provider {} module Choose[component C,type R]; specialize[component X] module Choose[X,X.First] {} specialize[component X] module Choose[X,X.Second] {} create Provider as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Reject,
            codes: &["E_NO_SPECIALIZATION"],
        },
        Case {
            id: 178,
            files: &[
                ("/virtual/test.garns", r#"module Provider {} module Choose[component C,type R] {} specialize[component X] module Choose[X,Typo] {} create Provider as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 179,
            files: &[
                ("/virtual/test.garns", r#"module Outer {public type Spare=Text create Choose[Boolean,Text] as chosen} module Choose[type T,type U] {} specialize[type X] module Choose[X,root.Spare] {} specialize module Choose[Integer,Text] {} create Outer as root"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 180,
            files: &[
                ("/virtual/test.garns", r#"module Outer {public type Spare=Text create Choose[Integer,Text] as chosen} module Choose[type T,type U] {} specialize[type X] module Choose[X,root.Spare] {} specialize module Choose[Integer,Text] {} create Outer as root"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 181,
            files: &[
                ("/virtual/test.garns", r#"module Provider[type Item] {} module Choose[component C,type R] {} specialize[component X] module Choose[X,X.Item] {} create Provider[Text] as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 182,
            files: &[
                ("/virtual/test.garns", r#"module Provider[public type Item] {} module Choose[type T] {} specialize module Choose[future.Item] {} create Choose[Text] as chosen create Provider[Text] as future"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 183,
            files: &[
                ("/virtual/test.garns", r#"module Provider[public type Item] {} module Consumer {record Row {id:provider.Item}} create Provider[Text] as provider create Consumer as consumer"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 184,
            files: &[
                ("/virtual/test.garns", r#"module Provider[type Item] {} module Consumer {record Row {id:provider.Item}} create Provider[Text] as provider create Consumer as consumer"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        // CandidateCarryoverTests.test_carried_programs_keep_their_promoted_outcome • 3.20
        Case {
            id: 185,
            files: &[
                ("/virtual/test.garns", r#"module Provider[public type Item] {} specialize[type U] module Provider[list[U]] {} module Consumer {record Row {id:provider.Item}} create Provider[list[Text]] as provider create Consumer as consumer"#),
            ],
            route: Reviewed { pending: 0, strict_exit: 0 },
            codes: &[],
        },
        // CandidateCarryoverTests.test_carried_programs_keep_their_promoted_outcome
        Case {
            id: 186,
            files: &[
                ("/virtual/test.garns", r#"module Provider[public type Item] {} module Choose[component C,type R] {record Fallback {id:R}} specialize[component X] module Choose[X,X.Item] {record Broken {id:Unknown}} create Provider[Text] as provider create Choose[provider,Text] as chosen"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 187,
            files: &[
                ("/virtual/test.garns", r#"module Choose[type T] {} specialize[type X] module Choose[X.Item] {} create Choose[Text] as chosen"#),
            ],
            route: Reject,
            codes: &["E_UNBOUND_SPECIALIZATION_PARAMETER"],
        },
        Case {
            id: 188,
            files: &[
                ("/virtual/test.garns", r#"module Provider {} module Consumer {record Row {id:provider.Absent}} create Provider as provider create Consumer as consumer"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        Case {
            id: 189,
            files: &[
                ("/virtual/test.garns", r#"module Choose[type T] {} specialize[type X] module Choose[optional[X]] {} create Choose[Text] as chosen"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 190,
            files: &[
                ("/virtual/test.garns", r#"module Provider {public type Item=Text} module Choose[component C,type R,type S] {} specialize[component X,type V] module Choose[X,X.Item,V] {} specialize[component X] module Choose[X,Text,Integer] {} create Provider as provider create Choose[provider,Text,Integer] as chosen"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        Case {
            id: 191,
            files: &[
                ("/virtual/test.garns", r#"module A {}
module A {}
module B {}"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE"],
        },
        Case {
            id: 192,
            files: &[
                ("/virtual/test.garns", r#"module Bad[type T,type T] {} module Good {}"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE"],
        },
        Case {
            id: 193,
            files: &[
                ("/virtual/test.garns", r#"import "other.garns" as Other export Other module M {record Row {id:Text rule:id==id rule:id==id} operation Echo(value:Text) {returns {value}}}"#),
            ],
            route: Reject,
            codes: &["E_IMPORT_MISSING", "E_NAME"],
        },
        Case {
            id: 194,
            files: &[
                ("/virtual/test.garns", r#"world Root[type T] {public type Id=T} export create Root[Text] as selected build Code {world selected} deployment Hosting {world selected}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 195,
            files: &[
                ("/virtual/test.garns", r#"export module Outer[public type T] {
 module Inner {record Row {id:T} create Later as child}
 module Later {}
}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 196,
            files: &[
                ("/virtual/test.garns", r#"specialize module Box[Text] {public type Result=Text} module Box[type T] {public type Result=T} specialize[type U] module Box[list[U]] {public type Result=U}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 197,
            files: &[
                ("/virtual/test.garns", r#"module M[public type T, module Maker[type U], component C] { public replaceable type Id=T private final type Hidden=T}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 198,
            files: &[
                ("/virtual/test.garns", r#"module A {type X=Y type Y=X record Row {id:X}} create A as root"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_CYCLE"],
        },
        Case {
            id: 199,
            files: &[
                ("/virtual/test.garns", r#"module A {} module B[component C] {} create B[a] as b create A as a"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 200,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {} specialize module A[Text] {} specialize module A[Text] {} create A[Text] as app"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_SPECIALIZATION"],
        },
        Case {
            id: 201,
            files: &[
                ("/virtual/test.garns", r#"module A[component C] {} create A[b] as a create A[a] as b"#),
            ],
            route: Reject,
            codes: &["E_INSTANCE_CYCLE"],
        },
        Case {
            id: 202,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {record Row {id:T}} module B[module Definition] {create Definition as copy} create A[Text] as original create B[original] as consumer"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 203,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {record Row {id:T}} create A[Text] as root"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 204,
            files: &[
                ("/virtual/test.garns", r#"module A[type T, type U=T] {record Row {id:U}} create A[Text] as app"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 205,
            files: &[
                ("/virtual/test.garns", r#"module Box[type T] {record Plain {id:T}} specialize[type U] module Box[list[U]] {record Many {id:U}} specialize module Box[Text] {record Exact {id:Text}} create Box[Text] as one create Box[list[Integer]] as many"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 206,
            files: &[
                ("/virtual/test.garns", r#"module A {record Row {id:Missing}} create A as bad"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 207,
            files: &[
                ("/virtual/test.garns", r#"module A {} create A[Text] as bad"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        Case {
            id: 208,
            files: &[
                ("/virtual/test.garns", r#"module A {} create Missing as bad"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 209,
            files: &[
                ("/virtual/test.garns", r#"module A[component C] {} create A[Text] as bad"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        Case {
            id: 210,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {} create A as bad"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        Case {
            id: 211,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {} module B {create A as never_used} create B as root"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        Case {
            id: 212,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {record Row {id:T}} module B[module Maker[type T]] {create Maker[Text] as left create Maker[Text] as right} create B[A] as app"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 213,
            files: &[
                ("/virtual/test.garns", r#"module A {} module B {record Row {id:A}} create B as root"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        Case {
            id: 214,
            files: &[
                ("/virtual/test.garns", r#"module A {} module B {record Row {id:list[A]}} create B as root"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        Case {
            id: 215,
            files: &[
                ("/virtual/test.garns", r#"module B[type T] {type X=T module C {module A {record Row {id:X}} create A as a} create C as c} create B[Text] as text create B[Integer] as integer"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 216,
            files: &[
                ("/virtual/test.garns", r#"module A {create A as child} create A as app"#),
            ],
            route: Reject,
            codes: &["E_INSTANCE_CYCLE"],
        },
        Case {
            id: 217,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {create A[list[T]] as child} create A[Text] as app"#),
            ],
            route: Reject,
            codes: &["E_LIMIT"],
        },
        Case {
            id: 218,
            files: &[
                ("/virtual/test.garns", r#"module A {public record Row {id:Text} record Link {row:Row}} create A as a create A as b"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 219,
            files: &[
                ("/virtual/test.garns", r#"module A[type T,type U] {record Plain {id:T}} specialize[type V] module A[V,V] {record Same {id:V}} create A[Text,Integer] as different create A[Text,Text] as same"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 220,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {record Plain {id:T}} specialize[type U] module A[list[U]] {record Many {id:U}} specialize module A[list[Text]] {record Exact {id:Text}} create A[list[Text]] as app"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 221,
            files: &[
                ("/virtual/test.garns", r#"module A {private record Row {id:Text}} module B {record Link {target:a.Row}} create A as a create B as b"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        Case {
            id: 222,
            files: &[
                ("/virtual/test.garns", r#"module A {public record Row {id:Text} record Link {target:b.Row}} module B {public record Row {id:Text} record Link {target:a.Row}} create A as a create B as b"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 223,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {create A[Text] as child} specialize module A[Text] {record End {id:Text}} create A[Integer] as app"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 224,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {record Row {id:T}} module B[type T] {create A[T] as left create A[T] as right} export create B[Text] as east export create B[Text] as west"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 225,
            files: &[
                ("/virtual/test.garns", r#"module A[type T] {record Row {id:optional[T]}} create A[Text] as root"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 226,
            files: &[
                ("/virtual/test.garns", r#"module A[component C] {} module B[module Maker[type T]] {} create B[A] as bad"#),
            ],
            route: Reject,
            codes: &["E_FAMILY_SIGNATURE"],
        },
        Case {
            id: 227,
            files: &[
                ("/virtual/test.garns", r#"module Outer[type T] {module Inner {public type X=T} module Later {}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 228,
            files: &[
                ("/virtual/test.garns", r#"module F[value N:Integer] requires all evaluate(N>0){} specialize module F[0]{} export create F[0] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 229,
            files: &[
                ("/virtual/test.garns", r#"module F[value N:Integer] requires all evaluate(N>=0) requires evaluate(N>0){} specialize module F[0]{} export create F[0] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 230,
            files: &[
                ("/virtual/test.garns", r#"module Outer[value N:Integer]{public concept C[value Extra:Integer=0] =evaluate(N+Extra>0); public module Inner requires evaluate(C[0]){} create Inner as inner} export create Outer[1] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 231,
            files: &[
                ("/virtual/test.garns", r#"module Yes{public type Key=Integer} module No{} concept HasKey[module M] =supports(M.Key); alias Forward[module M] =HasKey[M]; module F[module M] requires evaluate(Forward[M]) {} export create F[No] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 232,
            files: &[
                ("/virtual/test.garns", r#"module Yes{public type Key=Integer} module No{} concept HasKey[module M] =supports(M.Key); alias Forward[module M] =HasKey[M]; module F[module M] requires evaluate(Forward[M]) {} export create F[Yes] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 233,
            files: &[
                ("/virtual/test.garns", r#"module Yes{public type Key=Integer} module No{} concept HasKey[module M] =supports(M.Key); alias Forward[module M] =HasKey[M]; module F[module M] requires evaluate(HasKey[M]) {} export create F[No] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 234,
            files: &[
                ("/virtual/test.garns", r#"module Yes{public type Key=Integer} module No{} concept HasKey[module M] =supports(M.Key); alias Forward[module M] =HasKey[M]; module F[module M] requires evaluate(HasKey[M]) {} export create F[Yes] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 235,
            files: &[
                ("/virtual/test.garns", r#"module Yes{public type Key=Integer} module No{} concept HasKey[module M] =supports(M.Key); alias Forward[module M] =HasKey[M]; module F[module M] requires supports(M.Key) {} export create F[No] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 236,
            files: &[
                ("/virtual/test.garns", r#"module Yes{public type Key=Integer} module No{} concept HasKey[module M] =supports(M.Key); alias Forward[module M] =HasKey[M]; module F[module M] requires supports(M.Key) {} export create F[Yes] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 237,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]{} specialize[type U] module F[list[U]] requires evaluate(true) {} specialize module F[list[Text]] requires evaluate(false) {} export create F[list[Text]] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 238,
            files: &[
                ("/virtual/test.garns", "\nmodule prefix {} module postfix {}\nmodule Tag[public value Name:Text,public module Position=prefix] {}\nmodule Schema[public value Name:Text,public module Position=prefix] {}\nmodule Name[public value Name:Text] {}\n\n        module Data[value Label:Text] {public record Row {Id:Integer}\n            public resource Rows of Row target_name Name[Label] {identity(Id) supplied}}\n        export create Data[\"Legacy\"] as selected\n        "),
            ],
            route: Complete,
            codes: &[],
        },
    ]
}
