"""Constant evaluation over real positioned GARNS expression syntax."""
import unittest
from garns.parser import make_parser, parse_text, tree_document
from garns.values import (EvaluationError, EvaluationErrorCode, IntegerValue,
                          ListValue, StringValue, ValueKind)
from garns.values.evaluator import evaluate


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
