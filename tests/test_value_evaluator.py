"""Constant evaluation over real positioned GARNS expression syntax."""
import unittest
from garns.parser import make_parser, parse_text, tree_document
from garns.values import (EvaluationError, EvaluationErrorCode, IntegerValue,
                          ListValue, StringValue, ValueKind)
from garns.values.evaluator import evaluate, expression_dependence
from garns.frontend.substitution_context import SubstitutionContext
from garns.frontend.creation_arguments import SubstitutionFailure, SubstitutionFailureKind


class EvaluatorTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def expression(self, text):
        source = 'module M {public predicate P() = ' + text + '}'
        root = tree_document(parse_text(source, self.parser), source, 'test.garns')['root']
        def find(node):
            if node.get('node') == 'predicate_decl':
                return [n for n in node['children'] if 'node' in n][-1]
            for child in node.get('children', ()):
                found = find(child)
                if found:
                    return found
        return find(root)

    def test_strings_and_parameter_lookup(self):
        self.assertEqual(evaluate(self.expression('"e" + "\\u0301"'), lambda p: None), StringValue('\u00e9'))
        self.assertEqual(evaluate(self.expression('name + "_x"'),
                                  lambda p: StringValue('crm') if p == ('name',) else None), StringValue('crm_x'))

    def test_exact_arithmetic(self):
        self.assertEqual(evaluate(self.expression('-(123456789012345678901234567890 + 2) * 3'), lambda p: None),
                         IntegerValue(-(123456789012345678901234567890 + 2) * 3))

    def test_integer_literal_exceeds_host_decimal_conversion_threshold(self):
        value = evaluate(self.expression('9'*4301), lambda path: None)
        self.assertEqual(value.value, 10**4301-1)

    def test_typed_empty_and_nested_lists(self):
        self.assertEqual(evaluate(self.expression('[]'), lambda p: None,
                                  expected_type=('list', ValueKind.INTEGER)), ListValue(ValueKind.INTEGER, ()))
        nested = evaluate(self.expression('[[1, 2], [3]]'), lambda p: None)
        self.assertEqual(nested.element_type, ('list', ValueKind.INTEGER))

    def test_failures_are_positioned_and_unsupported_operations_stay_explicit(self):
        for text in ('1 + "x"', '1 / 2', '[]', 'trim("x")', '[1]+[2]', '[1]+1'):
            with self.subTest(text=text), self.assertRaises(EvaluationError) as failure:
                evaluate(self.expression(text), lambda p: None)
            self.assertIsNotNone(failure.exception.origin)

    def test_pending_lookup_is_not_converted_to_a_value(self):
        def pending(path):
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound parameter')
        with self.assertRaises(EvaluationError) as failure:
            evaluate(self.expression('name + "_x"'), pending)
        self.assertEqual(failure.exception.code, EvaluationErrorCode.DEPENDENT)

    def test_pending_expected_type_still_checks_independent_payloads(self):
        def pending(path):
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound parameter')
        for text in ('1+"x"', '[pending,1+"x"]', 'trim("x")'):
            with self.subTest(text=text), self.assertRaises(EvaluationError) as failure:
                evaluate(self.expression(text), pending, expected_pending=True)
            self.assertIn(failure.exception.code, (EvaluationErrorCode.OPERAND_TYPE, EvaluationErrorCode.UNSUPPORTED))
        for text in ('[]', '[[],[]]', '[pending]', '"known"'):
            with self.subTest(text=text), self.assertRaises(EvaluationError) as failure:
                evaluate(self.expression(text), pending, expected_pending=True)
            self.assertEqual(failure.exception.code, EvaluationErrorCode.DEPENDENT)

    def test_candidate_validation_finishes_independent_siblings_in_every_context(self):
        context = SubstitutionContext()
        context.push_candidate()
        causes = {('v',): frozenset({context.current_token})}
        with context.interface(dependent=True):
            for expected in (None, ValueKind.INTEGER, ('list', ValueKind.INTEGER)):
                for text in ('[v+"x",1+"x"]', '[1+"x",v+"x"]',
                             '[v+"x",1,"x"]', '[v,1,"x"]',
                             '[v+"x",1+"x"+v]',
                             '[[v+"x"],[1,"x"]]', '[[],v+"x",1,"x"]'):
                    with self.subTest(expected=expected, text=text), self.assertRaises(EvaluationError) as failure:
                        evaluate(self.expression(text), lambda path: IntegerValue(1), expected_type=expected,
                                 expected_dependent=causes[('v',)],
                                 dependence=lambda part: expression_dependence(part, causes),
                                 can_defer=context.can_reject)
                    self.assertFalse(context.can_reject(failure.exception.dependent))

    def test_validation_defers_only_typed_candidate_lookup_failures(self):
        context = SubstitutionContext()
        context.push_candidate()
        token = frozenset({context.current_token})
        failures = []
        def lookup(path):
            failure = SubstitutionFailure(SubstitutionFailureKind.MISSING_MEMBER, 'missing dependent member', None)
            failures.append(failure)
            context.reject(failure, dependent=token)
        with context.interface(dependent=True):
            for text in ('[bad,1+"x"]', '[1+"x",bad]'):
                with self.subTest(text=text), self.assertRaises(EvaluationError) as failure:
                    evaluate(self.expression(text), lambda path: context.constant_lookup(lookup, path),
                             dependence=lambda part: frozenset(), can_defer=context.can_reject)
                self.assertTrue(failure.exception.code is EvaluationErrorCode.UNSUPPORTED or
                                not context.can_reject(failure.exception.dependent))
            with self.assertRaises(EvaluationError) as failure:
                evaluate(self.expression('[bad,1]'), lambda path: context.constant_lookup(lookup, path),
                         can_defer=context.can_reject)
            self.assertIs(failure.exception.__cause__, failures[-1])
            self.assertTrue(context.can_reject(failure.exception.dependent))
            def host_failure(path):
                raise RuntimeError('not a substitution failure')
            with self.assertRaisesRegex(RuntimeError, 'not a substitution failure'):
                evaluate(self.expression('[bad,1]'), lambda path: context.constant_lookup(host_failure, path),
                         can_defer=context.can_reject)

    def test_validation_keeps_pending_and_inactive_candidate_evidence_distinct(self):
        context = SubstitutionContext()
        context.push_candidate()
        outer = context.current_token
        context.push_candidate()
        inner = context.current_token
        context.pop_candidate()
        def lookup(path):
            if path == ('pending',):
                raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound parameter')
            return IntegerValue(1)
        causes = {('v',): frozenset({outer}), ('inner',): frozenset({inner})}
        with context.interface(dependent=True):
            for text in ('[pending,1+"x"]', '[v+"x",inner+"x"]', '[v+"x",1/2]'):
                with self.subTest(text=text), self.assertRaises(EvaluationError) as failure:
                    evaluate(self.expression(text), lookup,
                             dependence=lambda part: expression_dependence(part, causes),
                             can_defer=context.can_reject)
                self.assertTrue(failure.exception.code is EvaluationErrorCode.UNSUPPORTED or
                                not context.can_reject(failure.exception.dependent))
            with self.assertRaises(EvaluationError) as failure:
                evaluate(self.expression('[pending]'), lookup, can_defer=context.can_reject)
            self.assertEqual(failure.exception.code, EvaluationErrorCode.DEPENDENT)
        with context.body():
            self.assertFalse(context.can_reject(frozenset({outer})))
