"""Noncomputing validity contracts using actual positioned parser expressions."""
from dataclasses import FrozenInstanceError
from itertools import permutations
import unittest
from unittest.mock import patch

from garns.cst import scalar, static_names
from garns.parser import make_parser, parse_text, tree_document
from garns.frontend.conditions import condition_body
from garns.frontend.expression_probe import ExpressionType, probe_expression
from garns.values import ValueKind, EvaluationError, EvaluationErrorCode


class ExpressionProbeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def syntax(self, expression):
        source = 'concept C = evaluate(' + expression + ')'
        decl = tree_document(parse_text(source, self.parser), source, 'synthetic.garns')['root']['children'][0]
        return next(child for child in scalar(condition_body(decl))['children'] if 'node' in child)

    def probe(self, expression, resolve=None):
        return probe_expression(self.syntax(expression), resolve or (lambda node: NotImplemented))

    def test_integer_operations_are_checked_without_computation(self):
        with patch('garns.values.evaluator.evaluate', side_effect=AssertionError('constant computation')):
            for expression in ['1 / 0', '1 % 0', '-1 * 2 + 3 - 4', '9' * 5000]:
                with self.subTest(expression=expression[:40]):
                    self.assertEqual(self.probe(expression), ExpressionType(ValueKind.INTEGER))
            self.assertEqual(self.probe('"a" + "b"').kind, ValueKind.STRING)

    def test_literals_and_boolean_comparison_composition(self):
        for expression in ['not false', 'true and false', 'false or true', '(1 < 2) and ("a" != "b")']:
            with self.subTest(expression=expression):
                self.assertEqual(self.probe(expression).kind, ValueKind.BOOLEAN)
        self.assertEqual(self.probe('[1, 2]').kind, ('list', ValueKind.INTEGER))
        self.assertEqual(self.probe('[[true], [false]]').kind, ('list', ('list', ValueKind.BOOLEAN)))
        self.assertEqual(self.probe('[]').kind, ('list', None))

    def test_closed_invalid_operands_remain_independent_and_positioned(self):
        for expression in ['1 + "x"', 'not 1', '1 and 2', '1 < "x"', 'true + false', '"a" / "b"', '[1, "a"]']:
            with self.subTest(expression=expression), self.assertRaises(EvaluationError) as raised:
                self.probe(expression)
            self.assertEqual(raised.exception.code, EvaluationErrorCode.OPERAND_TYPE)
            self.assertEqual(raised.exception.dependent, frozenset())
            self.assertGreater(raised.exception.origin['start'], 0)

    def test_reference_adapter_preserves_causal_tokens_and_pending_types(self):
        token = object()
        resolve = lambda node: ExpressionType(ValueKind.INTEGER, frozenset({token}))
        result = self.probe('member / 0', resolve)
        self.assertEqual(result, ExpressionType(ValueKind.INTEGER, frozenset({token})))
        with self.assertRaises(EvaluationError) as raised:
            self.probe('member + "x"', resolve)
        self.assertEqual(raised.exception.dependent, frozenset({token}))
        result = self.probe('unknown + 1', lambda node: ExpressionType(None, frozenset({token}), True))
        self.assertEqual(result, ExpressionType(ValueKind.INTEGER, frozenset({token}), True))

    def test_only_failing_operation_contributes_causal_evidence(self):
        token = object()
        resolve = lambda node: ExpressionType(ValueKind.BOOLEAN, frozenset({token}))
        with self.assertRaises(EvaluationError) as raised:
            self.probe('member and (1 + "x")', resolve)
        self.assertEqual(raised.exception.dependent, frozenset())
        with self.assertRaises(EvaluationError) as raised:
            self.probe('[member + 1, 1 + "x"]', resolve)
        self.assertEqual(raised.exception.dependent, frozenset())

    def test_pending_child_does_not_hide_closed_operand_or_unsupported_operator(self):
        token = object()
        def pending(node):
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound', dependent=frozenset({token}))
        for expression in ['1 and missing', '"text" / missing']:
            with self.subTest(expression=expression), self.assertRaises(EvaluationError) as raised:
                self.probe(expression, pending)
            self.assertEqual(raised.exception.code, EvaluationErrorCode.OPERAND_TYPE)
            self.assertEqual(raised.exception.dependent, frozenset())
        with self.assertRaises(EvaluationError) as raised:
            self.probe('1 in missing', pending)
        self.assertEqual(raised.exception.code, EvaluationErrorCode.UNSUPPORTED)

    def test_all_operands_are_typechecked_without_boolean_execution(self):
        seen = []
        def resolve(node):
            seen.append(node)
            return ExpressionType(ValueKind.BOOLEAN)
        self.assertEqual(self.probe('false and member', resolve).kind, ValueKind.BOOLEAN)
        self.assertEqual(len(seen), 1)
        with self.assertRaises(EvaluationError):
            self.probe('true or (1 + "x")')

    def test_adapter_owned_entities_calls_and_errors(self):
        identity = object()
        for expression in ['M.enabled', 'Store::<Text>', 'factory(unknown)']:
            seen = []
            with self.subTest(expression=expression):
                def resolve(node):
                    seen.append(node)
                    return ExpressionType(identity)
                self.assertIs(self.probe(expression, resolve).kind, identity)
                self.assertEqual(len(seen), 1)
        token = object()
        def pending(node):
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound', dependent=frozenset({token}))
        with self.assertRaises(EvaluationError) as raised:
            self.probe('member', pending)
        self.assertEqual(raised.exception.dependent, frozenset({token}))
        self.assertIsNotNone(raised.exception.origin)

    def test_parent_admission_prefers_independent_errors_in_every_order(self):
        token = object()
        resolve = lambda node: ExpressionType(ValueKind.STRING, frozenset({token}))
        expressions = ['member / true', 'true / member', 'member and 1', '1 and member',
                       'member < true < 1', '1 < true < member']
        for expression in expressions:
            for wrapped in [expression, '(' + expression + ')', '[' + expression + ']']:
                with self.subTest(expression=wrapped), self.assertRaises(EvaluationError) as raised:
                    self.probe(wrapped, resolve)
                self.assertEqual(raised.exception.code, EvaluationErrorCode.OPERAND_TYPE)
                self.assertEqual(raised.exception.dependent, frozenset())

    def test_list_conflict_uses_actual_independent_pair_in_all_permutations(self):
        token = object()
        for member_kind in [ValueKind.INTEGER, ValueKind.STRING]:
            resolve = lambda node: ExpressionType(member_kind, frozenset({token}))
            for elements in permutations(['member', '1', '"x"']):
                expression = '[' + ','.join(elements) + ']'
                for wrapped in [expression, '[' + expression + ']', '(' + expression + ')']:
                    with self.subTest(expression=wrapped, member_kind=member_kind), self.assertRaises(EvaluationError) as raised:
                        self.probe(wrapped, resolve)
                    self.assertEqual(raised.exception.dependent, frozenset())
        resolve = lambda node: ExpressionType(ValueKind.INTEGER, frozenset({token}))
        for elements in permutations(['[member,1]', '["x"]']):
            with self.subTest(elements=elements), self.assertRaises(EvaluationError) as raised:
                self.probe('[' + ','.join(elements) + ']', resolve)
            self.assertEqual(raised.exception.dependent, frozenset())
        for expression in ['[member, "x"]', '["x", member]', '[[member], ["x"]]']:
            with self.subTest(expression=expression), self.assertRaises(EvaluationError) as raised:
                self.probe(expression, resolve)
            self.assertEqual(raised.exception.dependent, frozenset({token}))
        self.assertEqual(self.probe('[member,1,2]', resolve).kind, ('list', ValueKind.INTEGER))

    def test_callback_dependent_errors_preserve_independent_sibling_checks(self):
        token = object()
        seen = []
        def resolve(node):
            name = static_names(node)[0]
            seen.append(name)
            if name == 'missing':
                raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'dependent missing', dependent=frozenset({token}))
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'independent unknown', dependent=frozenset())
        for expression in ['missing + Unknown', 'Unknown + missing',
                           '[missing,Unknown]', '[Unknown,missing]',
                           'missing and (1 + "x")', '(1 + "x") and missing']:
            with self.subTest(expression=expression), self.assertRaises(EvaluationError) as raised:
                self.probe(expression, resolve)
            self.assertEqual(raised.exception.dependent, frozenset())
        self.assertIn('Unknown', seen)
        with self.assertRaises(EvaluationError) as raised:
            self.probe('missing', resolve)
        self.assertEqual(raised.exception.dependent, frozenset({token}))

    def test_pending_nested_list_kinds_refine_in_both_orders(self):
        token = object()
        for literal, expected in [('1', ValueKind.INTEGER), ('"x"', ValueKind.STRING)]:
            for elements in permutations(['[member]', '[' + literal + ']']):
                expression = '[' + ','.join(elements) + ']'
                for evidence in [frozenset(), frozenset({token})]:
                    with self.subTest(expression=expression, evidence=evidence):
                        result = self.probe(expression, lambda node: ExpressionType(None, evidence, True))
                        self.assertEqual(result.kind, ('list', ('list', expected)))
                        self.assertTrue(result.pending)
                concrete = self.probe(expression, lambda node: ExpressionType(expected, frozenset({token})))
                self.assertEqual(concrete.kind, ('list', ('list', expected)))
                self.assertFalse(concrete.pending)
                other = ValueKind.STRING if expected == ValueKind.INTEGER else ValueKind.INTEGER
                with self.assertRaises(EvaluationError) as raised:
                    self.probe(expression, lambda node: ExpressionType(other, frozenset({token})))
                self.assertEqual(raised.exception.dependent, frozenset({token}))
        result = self.probe('[[[member]], [[1]]]', lambda node: ExpressionType(None, frozenset(), True))
        self.assertEqual(result.kind, ('list', ('list', ('list', ValueKind.INTEGER))))
        self.assertTrue(result.pending)

    def test_partial_nested_shapes_cannot_hide_independent_known_conflicts(self):
        token = object()
        for elements in permutations(['[member]', '[1]', '["x"]']):
            expression = '[' + ','.join(elements) + ']'
            for evidence in [frozenset(), frozenset({token})]:
                with self.subTest(expression=expression, evidence=evidence), self.assertRaises(EvaluationError) as raised:
                    self.probe(expression, lambda node: ExpressionType(None, evidence, True))
                self.assertEqual(raised.exception.dependent, frozenset())
        result = self.probe('[[member], []]', lambda node: ExpressionType(ValueKind.INTEGER, frozenset({token})))
        self.assertEqual(result.kind, ('list', ('list', ValueKind.INTEGER)))
        self.assertEqual(result.dependent, frozenset({token}))

    def test_unknown_validity_syntax_and_malformed_adapter_are_explicit(self):
        for expression in ['every x in [1] {true}', '1 in [1]']:
            with self.subTest(expression=expression), self.assertRaises(EvaluationError) as raised:
                self.probe(expression)
            self.assertEqual(raised.exception.code, EvaluationErrorCode.UNSUPPORTED)
        with self.assertRaises(EvaluationError) as raised:
            self.probe('member', lambda node: True)
        self.assertEqual(raised.exception.code, EvaluationErrorCode.INVALID_VALUE)
        with self.assertRaises(FrozenInstanceError):
            ExpressionType(ValueKind.INTEGER).pending = True


if __name__ == '__main__':
    unittest.main()
