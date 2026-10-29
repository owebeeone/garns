"""Typed Boolean values and shared constant traversal regression coverage."""
import unittest
from dataclasses import FrozenInstanceError

from garns.cst import static_names
from garns.parser import make_parser, parse_text, tree_document
from garns.values import (BooleanValue, EvaluationError, EvaluationErrorCode,
                          IntegerValue, ListValue, StringValue, ValueKind)
from garns.values.evaluator import evaluate, expression_dependence
from garns.values.types import constant_type_identity


class BooleanTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def expression(self, text):
        source = 'module M {public predicate P() = ' + text + '}'
        root = tree_document(parse_text(source, self.parser), source, 'boolean.garns')['root']
        def find(node):
            if node.get('node') == 'predicate_decl':
                return [n for n in node['children'] if 'node' in n][-1]
            for child in node.get('children', ()):
                found = find(child)
                if found:
                    return found
        return find(root)

    def value(self, text, **kwargs):
        return evaluate(self.expression(text), lambda path: None, **kwargs)

    def test_immutable_strict_payload_and_kind_identity(self):
        for payload in (0, 1, 'true', None):
            with self.subTest(payload=payload), self.assertRaises(EvaluationError):
                BooleanValue(payload)
        for flag in (True, False):
            value = BooleanValue(flag)
            with self.assertRaises(FrozenInstanceError):
                value.value = not flag
            self.assertEqual(value, BooleanValue(flag))
            self.assertEqual(hash(value), hash(BooleanValue(flag)))
            self.assertNotEqual(value, IntegerValue(int(flag)))
            self.assertNotEqual(value.canonical_key, IntegerValue(int(flag)).canonical_key)
            self.assertEqual(len({value, IntegerValue(int(flag))}), 2)

    def test_boolean_types_and_recursive_lists(self):
        describe = lambda shape: shape
        self.assertIs(constant_type_identity(('Boolean', ()), describe), ValueKind.BOOLEAN)
        typed = ('list', (('list', (('Boolean', ()),)),))
        self.assertEqual(constant_type_identity(typed, describe), ('list', ('list', ValueKind.BOOLEAN)))
        self.assertEqual(self.value('[]', expected_type=('list', ValueKind.BOOLEAN)),
                         ListValue(ValueKind.BOOLEAN, ()))
        self.assertEqual(self.value('[[true], [false]]').element_type, ('list', ValueKind.BOOLEAN))
        for text in ('[true,1]', '[false,"x"]', 'true+1', '-true'):
            with self.subTest(text=text), self.assertRaises(EvaluationError):
                self.value(text)

    def test_literals_comparisons_and_logic(self):
        cases = {'true': True, 'false': False, 'not false': True,
                 '1 < 2': True, '2 <= 2': True, '3 > 2': True,
                 '3 >= 4': False, '1 == 1': True, '1 != 1': False,
                 '"a" < "b"': True, '"e\\u0301" == "\u00e9"': True,
                 '1 < 2 and not 3 < 2': True,
                 '(false or true) and true': True, '1 < 2 < 3': True}
        for text, flag in cases.items():
            with self.subTest(text=text):
                self.assertEqual(self.value(text), BooleanValue(flag))

    def test_no_truthiness_or_comparison_coercion(self):
        for text in ('not 1', 'true and 1', 'false or "x"', '1 == "1"',
                     'true == 1', '[1] == [1]', '1 in [1]'):
            with self.subTest(text=text), self.assertRaises(EvaluationError) as failure:
                self.value(text)
            self.assertIn(failure.exception.code, (EvaluationErrorCode.OPERAND_TYPE, EvaluationErrorCode.UNSUPPORTED))
            self.assertIsNotNone(failure.exception.origin)

    def test_short_circuit_skips_lookup_and_unsupported_calls(self):
        def forbidden(path):
            self.fail('short-circuited reference was resolved')
        for text, flag in (('false and missing', False), ('true or missing', True),
                           ('false and trim("x")', False), ('true or trim("x")', True)):
            self.assertEqual(evaluate(self.expression(text), forbidden), BooleanValue(flag))
        with self.assertRaises(EvaluationError) as failure:
            self.value('true and trim("x")')
        self.assertIs(failure.exception.code, EvaluationErrorCode.UNSUPPORTED)

    def test_expected_type_evidence_and_pending_independent_error(self):
        cause = frozenset({'candidate'})
        with self.assertRaises(EvaluationError) as failure:
            self.value('true', expected_type=ValueKind.INTEGER, expected_dependent=cause)
        self.assertEqual(failure.exception.dependent, cause)
        def pending(path):
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'pending', dependent=cause)
        for text in ('pending and (1+"x" == 0)', 'pending or trim("x")'):
            with self.subTest(text=text), self.assertRaises(EvaluationError) as failure:
                evaluate(self.expression(text), pending, can_defer=lambda tokens: tokens == cause)
            self.assertIn(failure.exception.code, (EvaluationErrorCode.OPERAND_TYPE, EvaluationErrorCode.UNSUPPORTED))
            self.assertNotEqual(failure.exception.dependent, cause)
        with self.assertRaises(EvaluationError) as failure:
            evaluate(self.expression('pending and true'), pending, can_defer=lambda tokens: tokens == cause)
        self.assertIs(failure.exception.code, EvaluationErrorCode.DEPENDENT)

    def test_comparison_error_causality_excludes_unrelated_reference(self):
        references = {('v',): frozenset({'candidate'})}
        node = self.expression('(1 == "x") and v')
        with self.assertRaises(EvaluationError) as failure:
            evaluate(node, lambda path: BooleanValue(True),
                     dependence=lambda child: expression_dependence(child, references))
        self.assertEqual(failure.exception.dependent, frozenset())

    def test_extension_is_retained_by_recursive_evaluation(self):
        visited = []
        def extension(node):
            if node.get('node') == 'path' and static_names(node) == ('flag',):
                visited.append(node)
                return BooleanValue(True)
            return NotImplemented
        self.assertEqual(self.value('not (flag and false)', extension=extension), BooleanValue(True))
        self.assertEqual(len(visited), 1)
        with self.assertRaises(EvaluationError) as failure:
            self.value('flag', extension=lambda node: IntegerValue(1), expected_type=ValueKind.BOOLEAN)
        self.assertIs(failure.exception.code, EvaluationErrorCode.OPERAND_TYPE)
        def broken(node):
            raise RuntimeError('host error')
        with self.assertRaisesRegex(RuntimeError, 'host error'):
            self.value('true', extension=broken)


if __name__ == '__main__':
    unittest.main()
