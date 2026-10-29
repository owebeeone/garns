"""Concept satisfaction and eligibility through standalone candidate binding."""
from pathlib import Path
import unittest
from garns import make_parser, parse_text, tree_document
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import Severity


class CandidateConceptTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def create(self, source):
        path = Path('candidate-concepts.garns').resolve()
        collection = collect_modules({path: tree_document(parse_text(source, self.parser), source, str(path))})
        self.assertTrue(collection.passed, collection.diagnostics)
        return create_components(collection)

    def errors(self, result):
        return [d.message for d in result.diagnostics if d.severity is Severity.ERROR]

    def test_named_and_direct_guards(self):
        for condition in ('evaluate(N > 0)', 'evaluate(Positive<N>)'):
            for number, succeeds in ((1, True), (0, False)):
                with self.subTest(condition=condition, number=number):
                    result = self.create('concept Positive<value N:Integer> = evaluate(N > 0) '
                        'module M<value N:Integer> requires '+condition+' {} create M<'+str(number)+'> as x')
                    self.assertEqual(not self.errors(result), succeeds, self.errors(result))

    def test_primary_local_does_not_restrict_specialization(self):
        result = self.create('module M<value N:Integer> requires all evaluate(N >= 0) '
            'requires evaluate(N > 0) {} specialize module M<0> {} create M<0> as x')
        self.assertEqual(self.errors(result), [])
        result = self.create('module M<value N:Integer> requires all evaluate(N >= 0) {} '
            'specialize module M<-1> {} create M<-1> as x')
        self.assertTrue(self.errors(result))

    def test_selected_false_concept_does_not_retry_primary(self):
        result = self.create('concept C<type T> = evaluate(true) '
            'specialize concept C<Text> = evaluate(false) '
            'module M<type T> requires evaluate(C<T>) {} create M<Text> as x')
        self.assertTrue(self.errors(result))

    def test_identical_patterns_filter_before_ordering(self):
        result = self.create('module M<value N:Integer> {} '
            'specialize<value N:Integer> module M<N> requires evaluate(N > 0) {} '
            'specialize<value N:Integer> module M<N> requires evaluate(N < 0) {} create M<1> as x')
        self.assertEqual(self.errors(result), [])
        result = self.create('module M<value N:Integer> {} '
            'specialize<value N:Integer> module M<N> requires evaluate(N > 0) {} '
            'specialize<value N:Integer> module M<N> requires evaluate(N >= 0) {} create M<1> as x')
        self.assertTrue(any('ambiguous' in message for message in self.errors(result)))

    def test_dependent_supports_short_circuits(self):
        result = self.create('module Provider {} concept HasKey<module M> = supports(M.Key) '
            'module Consumer<module M> requires evaluate(HasKey<M>) {} create Consumer<Provider> as x')
        self.assertTrue(any('requirement is false' in message for message in self.errors(result)),
                        self.errors(result))
        self.assertFalse(any('unsupported' in message for message in self.errors(result)))

    def test_concept_cycle_is_hard(self):
        result = self.create('concept C<type T> = evaluate(C<T>) '
            'module M<type T> requires evaluate(C<T>) {} create M<Text> as x')
        self.assertTrue(any('circular' in message for message in self.errors(result)))

    def test_member_alias_support_does_not_test_its_truth(self):
        for truth in ('false', 'true'):
            for mode in ('supports', 'evaluate'):
                with self.subTest(truth=truth, mode=mode):
                    result = self.create('module Provider {public alias enabled = ('+truth+');} '
                        'module Consumer<module M> requires '+mode+'(M.enabled) {} '
                        'create Consumer<Provider> as x')
                    self.assertEqual(not self.errors(result), mode == 'supports' or truth == 'true',
                                     self.errors(result))

    def test_primary_without_specializations_obeys_guard(self):
        for truth in ('true', 'false'):
            result = self.create('module M<type T> requires evaluate('+truth+') {} create M<Text> as x')
            self.assertEqual(not self.errors(result), truth == 'true', self.errors(result))

    def test_recursive_concept_terminates_at_full_specialization(self):
        result = self.create('concept Countdown<value N:Integer> = evaluate(Countdown<N - 1>) '
            'specialize concept Countdown<0> = evaluate(true) '
            'module M<value N:Integer> requires evaluate(Countdown<N>) {} create M<3> as x')
        self.assertEqual(self.errors(result), [])

    def test_concept_default_and_captured_forwarding(self):
        result = self.create('concept Positive<value N:Integer = 1> = evaluate(N > 0) '
            'module Outer<value N:Integer> {public concept Captured<value Extra:Integer = 0> '
            '= evaluate(Positive<N + Extra>) public module Inner<value Extra:Integer = 0> '
            'requires evaluate(Captured<Extra>) {} create Inner as inner} create Outer<2> as outer')
        self.assertEqual(self.errors(result), [])
        result = self.create('concept Positive<value N:Integer = 1> = evaluate(N > 0) '
            'module M<type T> requires evaluate(Positive) {} create M<Text> as x')
        self.assertEqual(self.errors(result), [])

    def test_needed_nondependent_concept_typo_is_hard(self):
        result = self.create('concept Broken<type T> = supports(Unknown.Member) '
            'module M<type T> {} specialize<type T> module M<T> '
            'requires evaluate(Broken<T>) {} create M<Text> as x')
        self.assertTrue(any('unknown name: Unknown' in message for message in self.errors(result)),
                        self.errors(result))
        self.assertFalse(result.candidate_rejections)

    def test_dependent_member_wrong_boolean_type_rejects_specialization(self):
        result = self.create('module Provider {public alias enabled = (1);} '
            'module Consumer<module M> {record Fallback {id:Integer}} '
            'specialize<module M> module Consumer<M> requires evaluate(M.enabled) {} '
            'create Consumer<Provider> as x')
        self.assertEqual(self.errors(result), [])
        self.assertTrue(result.candidate_rejections)
        self.assertIn('Fallback', [item.name for item in result.objects])

    def test_supports_division_checks_validity_without_constant_computation(self):
        from unittest.mock import patch
        from garns.frontend.creation_binding import CreationBinder
        with patch.object(CreationBinder, 'resolve_constant',
                          side_effect=AssertionError('supports must not compute operand')):
            result = self.create('module F<type T> requires supports(1 / 0) {} create F<Text> as x')
        self.assertEqual(self.errors(result), [])
        result = self.create('module F<type T> requires evaluate(1 / 0) {} create F<Text> as x')
        self.assertTrue(any('unsupported constant operator /' in message for message in self.errors(result)),
                        self.errors(result))

    def test_supports_member_division_does_not_compute_operation(self):
        result = self.create('module P {public alias enabled = (1);} '
            'module F<module M> requires supports(M.enabled / 0) {} create F<P> as x')
        self.assertEqual(self.errors(result), [])

    def test_supports_dependent_mixed_kind_uses_active_probe_tokens(self):
        result = self.create('module P {public alias enabled = (1);} '
            'module F<module M> {record Fallback {id:Integer}} '
            'specialize<module M> module F<M> requires supports(M.enabled + "x") {} '
            'create F<P> as x')
        self.assertEqual(self.errors(result), [])
        self.assertTrue(result.candidate_rejections)
        self.assertIn('Fallback', [item.name for item in result.objects])

    def test_supports_independent_malformed_operands_are_hard(self):
        for operand in ('1 + "x"', 'not 1', '1 and 2', '1 < "x"'):
            with self.subTest(operand=operand):
                result = self.create('module F<type T> {} specialize<type T> module F<T> '
                    'requires supports('+operand+') {} create F<Text> as x')
                self.assertTrue(self.errors(result))
                self.assertFalse(result.candidate_rejections)

    def test_missing_dependent_lookup_does_not_hide_independent_siblings(self):
        for operand in ('M.Missing + Unknown', 'Unknown + M.Missing',
                        '[M.Missing, Unknown]', '[Unknown, M.Missing]',
                        'M.Missing and (1 + "x")', '(1 + "x") and M.Missing'):
            with self.subTest(operand=operand):
                source = ('module P {} module F<module M> {} '
                    'specialize<module M> module F<M> requires supports('+operand+') {} '
                    'create F<P> as x')
                self.assert_hard_in_both_routes(source)
                result = self.create(source)
                self.assertTrue(self.errors(result))
                self.assertFalse(result.candidate_rejections)
                if 'Unknown' in operand:
                    self.assertTrue(any('Unknown' in message for message in self.errors(result)),
                                    self.errors(result))

    def test_missing_dependent_lookup_alone_retains_primary_fallback(self):
        result = self.create('module P {} module F<module M> {record Fallback {id:Integer}} '
            'specialize<module M> module F<M> requires supports(M.Missing) {} create F<P> as x')
        self.assertEqual(self.errors(result), [])
        self.assertTrue(result.candidate_rejections)
        self.assertIn('Fallback', [item.name for item in result.objects])

    def assert_hard_in_both_routes(self, source):
        from garns.frontend.resolver import Resolver
        path = Path('candidate-concepts-both.garns').resolve()
        document = tree_document(parse_text(source, self.parser), source, str(path))
        candidate = create_components(collect_modules({path: document}))
        self.assertTrue(self.errors(candidate))
        self.assertFalse(candidate.candidate_rejections)
        promoted = Resolver({path: document}).run()
        self.assertTrue(promoted['diagnostics'])

    def test_independent_operand_admission_remains_hard_in_both_orders(self):
        for operand in ('M.enabled / true', 'true / M.enabled',
                        'M.enabled and 1', '1 and M.enabled'):
            with self.subTest(operand=operand):
                self.assert_hard_in_both_routes('module P {public alias enabled = ("s");} '
                    'module F<module M> {} specialize<module M> module F<M> '
                    'requires supports('+operand+') {} create F<P> as x')

    def test_independent_list_conflicts_remain_hard_for_all_permutations(self):
        from itertools import permutations
        for elements in permutations(('M.enabled', '1', '"x"')):
            with self.subTest(elements=elements):
                self.assert_hard_in_both_routes('module P {public alias enabled = ("s");} '
                    'module F<module M> {} specialize<module M> module F<M> '
                    'requires supports(['+', '.join(elements)+']) {} create F<P> as x')
