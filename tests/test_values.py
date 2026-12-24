"""Canonical constant values, independent of parsing and database lowering."""
from dataclasses import FrozenInstanceError
import unittest
from garns.constant_types import (EvaluationError, IntegerValue, ListValue,
                          StringValue, ValueKind)


class ValueTests(unittest.TestCase):
    def test_normalization_and_boundary_concatenation(self):
        composed = StringValue('\u00e9')
        decomposed = StringValue('e\u0301')
        self.assertEqual(composed, decomposed)
        self.assertEqual(hash(composed), hash(decomposed))
        self.assertEqual(StringValue('e') + StringValue('\u0301'), composed)

    def test_prohibited_unicode(self):
        for code in (0xfeff, 0xfffe, 0xd800, 0xdfff):
            with self.subTest(code=code), self.assertRaises(EvaluationError):
                StringValue(chr(code))

    def test_exact_arithmetic_and_kind_separation(self):
        large = 2**250
        self.assertEqual((IntegerValue(large) * IntegerValue(3)).value, large * 3)
        self.assertNotEqual(IntegerValue(1), StringValue('1'))
        self.assertNotEqual(IntegerValue(1), 1)
        with self.assertRaises(EvaluationError):
            IntegerValue(True)
        with self.assertRaises(EvaluationError):
            IntegerValue(1) + 1
        with self.assertRaises(EvaluationError):
            StringValue('1') + IntegerValue(1)

    def test_immutable_payloads(self):
        for value in (StringValue('a'), IntegerValue(1), ListValue(ValueKind.INTEGER, ())):
            with self.assertRaises((FrozenInstanceError, AttributeError, TypeError)):
                value.kind = ValueKind.STRING

    def test_lists_are_typed_ordered_and_recursive(self):
        a, b = IntegerValue(1), IntegerValue(2)
        first = ListValue(ValueKind.INTEGER, (a, b, a))
        self.assertEqual(first, ListValue(ValueKind.INTEGER, (a, b, a)))
        self.assertEqual(hash(first), hash(ListValue(ValueKind.INTEGER, (a, b, a))))
        self.assertNotEqual(first, ListValue(ValueKind.INTEGER, (a, a, b)))
        nested = ListValue(('list', ValueKind.INTEGER), (first,))
        self.assertEqual(nested.items, (first,))
        self.assertNotEqual(ListValue(ValueKind.INTEGER, ()), ListValue(ValueKind.STRING, ()))
        with self.assertRaises(EvaluationError):
            ListValue(ValueKind.INTEGER, (StringValue('1'),))
        with self.assertRaises(EvaluationError):
            ListValue(ValueKind.INTEGER, [a])
