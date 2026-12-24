"""Shared observable requirements for native checks and legacy reference tests."""
import unittest

import test_frontend as fixtures


class NativeChecks:
    resolve = fixtures.FrontendTests.resolve
    valid = routes = fixtures.FrontendTests.accepted

    def create(self, source):
        _, report = self.resolve(source)
        for diagnostic in report['diagnostics']:
            self.assertNotIn(diagnostic['code'], ('E_INTERNAL', 'E_NATIVE_REPORT_UNSUPPORTED'))
            self.assertGreater(diagnostic['line'], 0)
            self.assertGreater(diagnostic['column'], 0)
        return report

    def codes(self, source):
        return {d['code'] for d in self.create(source)['diagnostics']}

    def errors(self, report):
        return [d['message'] for d in report['diagnostics']]

    def rejected_by_both(self, source):
        self.assertTrue(self.codes(source), source)


class GenericDeclarationCases:
    def test_type_and_record_specializations_in_both_routes(self):
        for declaration, specialization in (
            ('type Item[type T] = T', 'specialize type Item[Text] = Integer'),
            ('record Item[type T] {value:T}', 'specialize record Item[Text] {value:Integer}'),
            ('intent Item[type T] : T', 'specialize intent Item[Text] : Integer'),
            ('value Item[type T] = T', 'specialize value Item[Text] = Integer'),
        ):
            with self.subTest(declaration=declaration):
                self.routes('module M {public '+declaration+' '+specialization+
                            ' public record Row {item:Item[Text]}} export create M as x')

    def test_parameterized_alias_primary_full_and_partial(self):
        for specialization in ('', 'specialize alias Items[Text] = Text;',
                               'specialize[type T] alias Items[list[T]] = T;'):
            with self.subTest(specialization=specialization):
                self.routes('module M {public alias Items[type T] = list[T]; '+specialization+
                            ' public record Row {item:Items[Text]}} export create M as x')

    def test_module_alias_does_not_allocate_until_created(self):
        self.routes('module Storage[type T] {public type Item=T} alias Chosen[type T] = Storage[T]; export create Chosen[Text] as x')

    def test_callable_alias_preserves_callee_kind(self):
        self.routes('module Logic {public predicate Positive(v:Integer)=v>0} alias Check = Logic.Positive; module Consumer[policy P] {} export create Consumer[Check] as x')

    def test_unused_dependent_default_is_not_evaluated(self):
        self.routes('module M {public alias Choose[type T,type U] = U; specialize[type T,type U=T.Missing] alias Choose[T,list[U]] = U; public record Row {item:Choose[Text,list[Integer]]}} export create M as x')

    def test_selected_non_alias_body_failure_is_hard(self):
        self.rejected_by_both('module M {module Box[type T] {public type Result=T.Missing} public alias Choose[type T,type U] = U; specialize[type T] alias Choose[T,Box[T].Result] = T; public record Row {item:Choose[Integer,Text]}} export create M as x')
        self.rejected_by_both('module M {public type Bad[type T] = T.Missing public alias Choose[type T,value N:Integer] = N; specialize[type T,value N:Bad[T]] alias Choose[T,N] = N; module Consumer[value N:Integer] {} create Consumer[Choose[Text,1]] as actual} export create M as x')

    def test_ambiguous_nested_selection_is_hard(self):
        self.rejected_by_both('module M {module Only[type A,type B]; specialize[type T] module Only[T,Text] {public type Result=Text} specialize[type U] module Only[Text,U] {public type Result=Text} public alias Read[type T] = Only[T,Text].Result; public alias Choose[type T,type U] = U; specialize[type T] alias Choose[T,Read[T]] = T; public record Row {item:Choose[Text,Text]}} export create M as x')

    def test_recursive_alias_is_a_hard_error(self):
        self.rejected_by_both('module M {public alias Loop[type T] = Loop[T]; public record Row {item:Loop[Text]}} export create M as x')

    def test_bad_explicit_value_does_not_reject_candidates(self):
        self.rejected_by_both('module M[value N:Integer] {} specialize module M[1] {} export create M["bad"] as x')

    def test_specialization_kind_mismatches_are_hard(self):
        sources = (
            'module M {public alias A[type T] = T; specialize type A[Text] = Integer public record Row {item:A[Text]}} export create M as x',
            'module M {public record A[type T] {} specialize type A[Text] = Integer public record Row {item:A[Text]}} export create M as x',
            'module A[type T] {} specialize record A[Text] {} export create A[Text] as x',
            'module A[type T] {} specialize world A[Text] {} export create A[Text] as x',
        )
        for source in sources:
            with self.subTest(source=source):
                self.rejected_by_both(source)

    def test_literal_only_failure_in_dependent_expression_is_hard(self):
        for declarations in (
            'alias Choose[value V:Integer] = V; specialize[value V:Integer] alias Choose[V] = V+(1+"x"); ',
            'specialize[value V:Integer] alias Choose[V] = V+(1+"x"); alias Choose[value V:Integer] = V; ',
        ):
            with self.subTest(declarations=declarations):
                self.rejected_by_both(declarations+'module M[value V:Integer] {} export create M[Choose[1]] as x')

    def test_constant_alias_failure_forwarded_through_dependent_target_is_hard(self):
        self.rejected_by_both('alias Bad[type T] = 1+"x"; alias Forward[type U] = Bad[U]; alias Choose[type T] = T; specialize[type T] alias Choose[list[T]] = Forward[T]; module M {public record Row {item:Choose[list[Text]]}} export create M as x')

    def test_needed_candidate_defaults_use_formal_type(self):
        prefix = 'alias Choose[type T] = T; specialize[type T,value W:list[Integer] =[]] '
        suffix = 'alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Text]]}} export create M as x'
        self.routes(prefix+suffix)
        self.rejected_by_both(prefix.replace('list[Integer] =[]', 'Integer="x"')+suffix)
        self.routes('alias Choose[type T] = T; specialize[type T,value W:T="x"] alias Choose[list[T]] = T; module M {public record Row {item:Choose[list[Integer]]}} export create M as x')

    def test_specialized_alias_cycles_are_typed_errors(self):
        self.rejected_by_both('alias Loop[type T] = T; specialize[type T] alias Loop[list[T]] = Loop[list[T]]; module M {public record Row {item:Loop[list[Text]]}} export create M as x')
        self.rejected_by_both('alias A[type T] = T; alias B[type T] = T; specialize[type T] alias A[list[T]] = B[list[T]]; specialize[type T] alias B[list[T]] = A[list[T]]; module M {public record Row {item:A[list[Text]]}} export create M as x')
        self.routes('alias A[type T] = T; alias B[type T] = A[T]; module M {public record Row {item:B[Text]}} export create M as x')
        self.rejected_by_both('alias Grow[type T] = Grow[list[T]]; module M {public record Row {item:Grow[Text]}} export create M as x')

    def test_list_reference_validation_preserves_contextual_empty_inference(self):
        prefix = 'alias Choose[type T] = T; specialize[type T,value W:T=[[],[]]] alias Choose[list[T]] = T; '
        self.routes(prefix+'module M {public record Row {item:Choose[list[Integer]]}} export create M as x')
        self.routes(prefix+'module M {public record Row {item:Choose[list[list[list[Integer]]]]}} export create M as x')


class NativeGenericDeclarationTests(GenericDeclarationCases, NativeChecks, unittest.TestCase):
    pass


class ConceptsCases:
    def test_false_local_requirement_and_family_requirement(self):
        prefix = 'module F[value N:Integer] requires evaluate(N > 0) {} '
        self.assertIn('E_TEMPLATE_REQUIREMENT', self.codes(prefix+'export create F[0] as x'))
        self.valid(prefix+'specialize module F[0] {} export create F[0] as x')
        self.assertIn('E_TEMPLATE_REQUIREMENT', self.codes(
            'module F[value N:Integer] requires all evaluate(N > 0) {} specialize module F[0] {} export create F[0] as x'))
        self.valid('module F[value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {} specialize module F[0] {} export create F[0] as x')

    def test_primary_only_family_and_duplicate_clauses(self):
        for source in (
            'module F[value N:Integer] {} specialize module F[1] requires all evaluate(true) {}',
            'module F[value N:Integer] requires evaluate(true) requires evaluate(false) {}'):
            with self.subTest(source=source):
                self.assertIn('E_TEMPLATE_REQUIREMENT', self.codes(source))

    def test_supports_missing_dependent_member_and_short_circuit(self):
        prefix = ('concept Has[module M] = supports(M.Key) module Yes {public type Key=Integer} module No {} module F[module M] requires evaluate(Has[M]) {} ')
        self.valid(prefix+'export create F[Yes] as x')
        self.assertIn('E_TEMPLATE_REQUIREMENT', self.codes(prefix+'export create F[No] as x'))
        codes = self.codes('concept Has[module M] = supports(M.missing) and evaluate(M.missing) module No {} module F[module M] requires evaluate(Has[M]) {} export create F[No] as x')
        self.assertEqual(codes, {'E_TEMPLATE_REQUIREMENT'})

    def test_supports_false_value_differs_from_evaluate_false(self):
        prefix = 'module A[public value enabled:Boolean] {} concept C[module M] = '
        suffix = ' module F[module M] requires evaluate(C[M]) {} export create F[A[false]] as x'
        self.valid(prefix+'supports(M.enabled)'+suffix)
        self.assertEqual(self.codes(prefix+'evaluate(M.enabled)'+suffix), {'E_TEMPLATE_REQUIREMENT'})

    def test_supports_typechecks_calls_without_evaluating_runtime_body(self):
        prefix = ('module A {public predicate Check(x:Integer)=true} concept C[module M] = supports(M.Check(')
        suffix = ')) module F[module M] requires evaluate(C[M]) {} export create F[A] as x'
        self.valid(prefix+'1'+suffix)
        self.assertEqual(self.codes(prefix+'"x"'+suffix), {'E_TEMPLATE_REQUIREMENT'})
        self.assertEqual(self.codes(prefix+''+suffix), {'E_TEMPLATE_REQUIREMENT'})
        self.assertIn('E_CONSTANT_UNSUPPORTED', self.codes(
            'module A {public predicate Check(x:Integer)=true} concept C[module M] = evaluate(M.Check(1)) module F[module M] requires evaluate(C[M]) {} export create F[A] as x'))

    def test_concept_specialization_false_does_not_retry_primary(self):
        source = ('concept C[value N:Integer] = evaluate(true) specialize concept C[1] = evaluate(false) module F[value N:Integer] requires evaluate(C[N]) {} export create F[1] as x')
        self.assertEqual(self.codes(source), {'E_TEMPLATE_REQUIREMENT'})
        self.valid(source.replace('evaluate(false)', 'evaluate(true)'))

    def test_guarded_partial_duplicates_are_alpha_and_position_independent(self):
        for left, right in (
                ('specialize[value N:Integer] module F[N] requires evaluate(N > 0) {}',
                 'specialize[value Count:Integer] module F[Count] requires evaluate(Count > 0) {}'),
                ('specialize[type T] module F[list[T]] requires supports(T.Key) {}',
                 'specialize[type U] module F[list[U]] requires supports(U.Key) {}')):
            primary = 'module F[value N:Integer] {}' if 'value N' in left else 'module F[type T] {}'
            actual = '0' if 'value N' in left else 'Integer'
            source = primary+'\n'+left+'\n\n'+right+'\nexport create F['+actual+'] as x'
            with self.subTest(source=source):
                self.assertEqual(self.codes(source), {'E_DUPLICATE_SPECIALIZATION'})
        self.assertEqual(self.codes('module F[type T,type U] {} specialize[type T,type U] module F[list[T],list[U]] requires supports(T.Key) {} specialize[type Y,type X] module F[list[X],list[Y]] requires supports(X.Key) {} export create F[Integer,Text] as x'), {'E_DUPLICATE_SPECIALIZATION'})
        self.valid('module F[type T] {} specialize[type T] module F[list[T]] requires supports(T.T) {} specialize[type U] module F[list[U]] requires supports(U.U) {} export create F[Integer] as x')

    def test_cycles_and_closed_errors_are_hard(self):
        self.assertIn('E_CONCEPT_CYCLE', self.codes('concept Loop = evaluate(Loop)'))
        self.assertIn('E_NAME', self.codes('concept Bad = supports(Missing)'))
        self.assertIn('E_CONSTANT_INVALID_VALUE', self.codes('concept Bad = true'))
        self.assertIn('E_CONSTANT_OPERAND_TYPE', self.codes('concept Bad = evaluate(1)'))


class NativeConceptsTests(ConceptsCases, NativeChecks, unittest.TestCase):
    pass


class ConceptBoundariesCases:
    def test_b5_independent_bad_definitions_and_alias_constants_stay_hard(self):
        for condition in ('supports(1+"x")', 'supports(Bad)', 'evaluate(Bad == 1)'):
            source = ('alias Bad=1+"x"; module F[type T] {} specialize[type T] module F[T] requires '+condition+' {} export create F[Integer] as x')
            with self.subTest(condition=condition):
                self.assertIn('E_CONSTANT_OPERAND_TYPE', self.codes(source))
        self.assertIn('E_NAME', self.codes('module F[type T] {} specialize[type T] module F[T] requires supports(Missing) {} export create F[Integer] as x'))

    def test_b7_nested_ambiguity_and_selected_body_are_hard(self):
        ambiguous = ('module Inner[type T]; specialize module Inner[Integer] requires evaluate(true) {} specialize module Inner[Integer] requires evaluate(1 < 2) {} module Outer[type T] {} specialize[type T] module Outer[T] requires supports(Inner[T]) {} export create Outer[Integer] as x')
        self.assertIn('E_SPECIALIZATION_AMBIGUOUS', self.codes(ambiguous))
        for target in ('Broken', 'Alias'):
            source = ('module Broken[type T] {public type Item=T.Missing} alias Alias[type T] = Broken[T]; module Outer[type T] {} specialize[type T] module Outer[T] requires supports('+target+'[T]) {} export create Outer[Integer] as x')
            with self.subTest(target=target):
                self.assertIn('E_MEMBER', self.codes(source))

    def test_d2_d3_concept_primary_full_and_partial_share_selection(self):
        prefix = ('concept C[type T] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(false) module F[type T] requires evaluate(C[T]) {} ')
        self.valid(prefix+'export create F[Integer] as x')
        for actual in ('Text', 'list[Integer]'):
            with self.subTest(actual=actual):
                self.assertEqual(self.codes(prefix+'export create F['+actual+'] as x'), {'E_TEMPLATE_REQUIREMENT'})

    def test_d4_captured_defaults_and_concept_composition(self):
        self.valid('module A[type T=Integer] {} module B[module M=A] requires supports(M) {} export create B as x')
        self.valid('concept Positive[value N:Integer] = evaluate(N > 0) concept Default[value N:Integer=2] = evaluate(Positive[N]) module Outer[value N:Integer] {public concept Inner[value V:Integer=N] = evaluate(V == N) and evaluate(Default)} module F[module M] requires evaluate(M.Inner) {} export create F[Outer[3]] as x')

    def test_d5_finite_recursive_concept_specialization_terminates(self):
        self.valid('concept Count[value N:Integer] = evaluate(Count[N-1]) specialize concept Count[0] = evaluate(true) module F[value N:Integer] requires evaluate(Count[N]) {} export create F[4] as x')


class NativeConceptBoundariesTests(ConceptBoundariesCases, NativeChecks, unittest.TestCase):
    pass


class CandidateConceptCases:
    def test_named_and_direct_guards(self):
        for condition in ('evaluate(N > 0)', 'evaluate(Positive[N])'):
            for number, succeeds in ((1, True), (0, False)):
                with self.subTest(condition=condition, number=number):
                    result = self.create('concept Positive[value N:Integer] = evaluate(N > 0) module M[value N:Integer] requires '+condition+' {} create M['+str(number)+'] as x')
                    self.assertEqual(not self.errors(result), succeeds, self.errors(result))

    def test_primary_local_does_not_restrict_specialization(self):
        result = self.create('module M[value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {} specialize module M[0] {} create M[0] as x')
        self.assertEqual(self.errors(result), [])
        result = self.create('module M[value N:Integer] requires all evaluate(N >= 0) {} specialize module M[-1] {} create M[-1] as x')
        self.assertTrue(self.errors(result))

    def test_selected_false_concept_does_not_retry_primary(self):
        result = self.create('concept C[type T] = evaluate(true) specialize concept C[Text] = evaluate(false) module M[type T] requires evaluate(C[T]) {} create M[Text] as x')
        self.assertTrue(self.errors(result))

    def test_dependent_supports_short_circuits(self):
        result = self.create('module Provider {} concept HasKey[module M] = supports(M.Key) module Consumer[module M] requires evaluate(HasKey[M]) {} create Consumer[Provider] as x')
        self.assertTrue(any('requirement is false' in message for message in self.errors(result)),
                        self.errors(result))
        self.assertFalse(any('unsupported' in message for message in self.errors(result)))

    def test_member_alias_support_does_not_test_its_truth(self):
        for truth in ('false', 'true'):
            for mode in ('supports', 'evaluate'):
                with self.subTest(truth=truth, mode=mode):
                    result = self.create('module Provider {public alias enabled = ('+truth+');} module Consumer[module M] requires '+mode+'(M.enabled) {} create Consumer[Provider] as x')
                    self.assertEqual(not self.errors(result), mode == 'supports' or truth == 'true',
                                     self.errors(result))

    def test_primary_without_specializations_obeys_guard(self):
        for truth in ('true', 'false'):
            result = self.create('module M[type T] requires evaluate('+truth+') {} create M[Text] as x')
            self.assertEqual(not self.errors(result), truth == 'true', self.errors(result))

    def test_recursive_concept_terminates_at_full_specialization(self):
        result = self.create('concept Countdown[value N:Integer] = evaluate(Countdown[N - 1]) specialize concept Countdown[0] = evaluate(true) module M[value N:Integer] requires evaluate(Countdown[N]) {} create M[3] as x')
        self.assertEqual(self.errors(result), [])

    def test_concept_default_and_captured_forwarding(self):
        result = self.create('concept Positive[value N:Integer = 1] = evaluate(N > 0) module Outer[value N:Integer] {public concept Captured[value Extra:Integer = 0] = evaluate(Positive[N + Extra]) public module Inner[value Extra:Integer = 0] requires evaluate(Captured[Extra]) {} create Inner as inner} create Outer[2] as outer')
        self.assertEqual(self.errors(result), [])
        result = self.create('concept Positive[value N:Integer = 1] = evaluate(N > 0) module M[type T] requires evaluate(Positive) {} create M[Text] as x')
        self.assertEqual(self.errors(result), [])

    def test_supports_member_division_does_not_compute_operation(self):
        result = self.create('module P {public alias enabled = (1);} module F[module M] requires supports(M.enabled / 0) {} create F[P] as x')
        self.assertEqual(self.errors(result), [])


class NativeCandidateConceptTests(CandidateConceptCases, NativeChecks, unittest.TestCase):
    pass


class CandidateConceptBoundaryCases:
    def test_static_declared_function_call_and_runtime_member(self):
        for operand in ('M.f(1)', 'M.flag', 'not M.flag', 'M.f(1) and M.flag', 'M.S.f(1)'):
            result = self.create('module P {requires pure function f(x:Integer):Boolean requires value flag:Boolean public signature S {function f(x:Integer):Boolean}} module F[module M] requires supports('+operand+') {} create F[P] as x')
            self.assertEqual(self.errors(result), [])
        result = self.create('module P {requires pure function f(x:Integer):Boolean} module F[module M] requires evaluate(M.f(1)) {} create F[P] as x')
        self.assertTrue(self.errors(result))

    def test_concept_partial_selection_defaults_and_unchanged_false(self):
        for actual, succeeds in (('Integer', True), ('Text', False), ('list[Integer]', True), ('list[Text]', False)):
            result = self.create('concept C[type T=Integer] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type U] concept C[list[U]] = evaluate(C[U]) module F[type T] requires evaluate(C[T]) {} create F['+actual+'] as x')
            self.assertEqual(not self.errors(result), succeeds, self.errors(result))


class NativeCandidateConceptBoundaryTests(CandidateConceptBoundaryCases, NativeChecks, unittest.TestCase):
    pass
