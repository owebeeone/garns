"""Concept satisfaction and eligibility through standalone candidate binding."""
from pathlib import Path
import unittest
from test_shared_contracts import CandidateConceptCases
from garns import parse_document
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components
from garns.frontend.instantiation_context import Severity


class CandidateConceptTests(CandidateConceptCases, unittest.TestCase):
    def create(self, source):
        path = Path('candidate-concepts.garns').resolve()
        collection = collect_modules({path: parse_document(source, str(path))})
        self.assertTrue(collection.passed, collection.diagnostics)
        return create_components(collection)

    def errors(self, result):
        return [d.message for d in result.diagnostics if d.severity is Severity.ERROR]

    def test_identical_patterns_filter_before_ordering(self):
        result = self.create('module M[value N:Integer] {} specialize[value N:Integer] module M[N] requires evaluate(N > 0) {} specialize[value N:Integer] module M[N] requires evaluate(N < 0) {} create M[1] as x')
        self.assertEqual(self.errors(result), [])
        result = self.create('module M[value N:Integer] {} specialize[value N:Integer] module M[N] requires evaluate(N > 0) {} specialize[value N:Integer] module M[N] requires evaluate(N >= 0) {} create M[1] as x')
        self.assertTrue(any('ambiguous' in message for message in self.errors(result)))

    def test_concept_cycle_is_hard(self):
        result = self.create('concept C[type T] = evaluate(C[T]) module M[type T] requires evaluate(C[T]) {} create M[Text] as x')
        self.assertTrue(any('circular' in message for message in self.errors(result)))

    def test_needed_nondependent_concept_typo_is_hard(self):
        result = self.create('concept Broken[type T] = supports(Unknown.Member) module M[type T] {} specialize[type T] module M[T] requires evaluate(Broken[T]) {} create M[Text] as x')
        self.assertTrue(any('unknown name: Unknown' in message for message in self.errors(result)),
                        self.errors(result))
        self.assertFalse(result.candidate_rejections)

    def test_dependent_member_wrong_boolean_type_rejects_specialization(self):
        result = self.create('module Provider {public alias enabled = (1);} module Consumer[module M] {record Fallback {id:Integer}} specialize[module M] module Consumer[M] requires evaluate(M.enabled) {} create Consumer[Provider] as x')
        self.assertEqual(self.errors(result), [])
        self.assertTrue(result.candidate_rejections)
        self.assertIn('Fallback', [item.name for item in result.objects])

    def test_supports_division_checks_validity_without_constant_computation(self):
        from unittest.mock import patch
        from garns.frontend.creation_binding import CreationBinder
        with patch.object(CreationBinder, 'resolve_constant',
                          side_effect=AssertionError('supports must not compute operand')):
            result = self.create('module F[type T] requires supports(1 / 0) {} create F[Text] as x')
        self.assertEqual(self.errors(result), [])
        result = self.create('module F[type T] requires evaluate(1 / 0) {} create F[Text] as x')
        self.assertTrue(any('unsupported constant operator /' in message for message in self.errors(result)),
                        self.errors(result))

    def test_supports_dependent_mixed_kind_uses_active_probe_tokens(self):
        result = self.create('module P {public alias enabled = (1);} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.enabled + "x") {} create F[P] as x')
        self.assertEqual(self.errors(result), [])
        self.assertTrue(result.candidate_rejections)
        self.assertIn('Fallback', [item.name for item in result.objects])

    def test_supports_independent_malformed_operands_are_hard(self):
        for operand in ('1 + "x"', 'not 1', '1 and 2', '1 < "x"'):
            with self.subTest(operand=operand):
                result = self.create('module F[type T] {} specialize[type T] module F[T] requires supports('+operand+') {} create F[Text] as x')
                self.assertTrue(self.errors(result))
                self.assertFalse(result.candidate_rejections)

    def test_missing_dependent_lookup_does_not_hide_independent_siblings(self):
        for operand in ('M.Missing + Unknown', 'Unknown + M.Missing',
                        '[M.Missing, Unknown]', '[Unknown, M.Missing]',
                        'M.Missing and (1 + "x")', '(1 + "x") and M.Missing'):
            with self.subTest(operand=operand):
                source = ('module P {} module F[module M] {} specialize[module M] module F[M] requires supports('+operand+') {} create F[P] as x')
                self.assert_hard_in_both_routes(source)
                result = self.create(source)
                self.assertTrue(self.errors(result))
                self.assertFalse(result.candidate_rejections)
                if 'Unknown' in operand:
                    self.assertTrue(any('Unknown' in message for message in self.errors(result)),
                                    self.errors(result))

    def test_missing_dependent_lookup_alone_retains_primary_fallback(self):
        result = self.create('module P {} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.Missing) {} create F[P] as x')
        self.assertEqual(self.errors(result), [])
        self.assertTrue(result.candidate_rejections)
        self.assertIn('Fallback', [item.name for item in result.objects])

    def assert_hard_in_both_routes(self, source):
        from garns.frontend.resolver import Resolver
        path = Path('candidate-concepts-both.garns').resolve()
        document = parse_document(source, str(path))
        candidate = create_components(collect_modules({path: document}))
        self.assertTrue(self.errors(candidate))
        self.assertFalse(candidate.candidate_rejections)
        promoted = Resolver({path: document}).run()
        self.assertTrue(promoted['diagnostics'])

    def test_independent_operand_admission_remains_hard_in_both_orders(self):
        for operand in ('M.enabled / true', 'true / M.enabled',
                        'M.enabled and 1', '1 and M.enabled'):
            with self.subTest(operand=operand):
                self.assert_hard_in_both_routes('module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports('+operand+') {} create F[P] as x')

    def test_independent_list_conflicts_remain_hard_for_all_permutations(self):
        from itertools import permutations
        for elements in permutations(('M.enabled', '1', '"x"')):
            with self.subTest(elements=elements):
                self.assert_hard_in_both_routes('module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports(['+', '.join(elements)+']) {} create F[P] as x')
