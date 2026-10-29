"""Shared call binding preserves named argument identity without computation."""
import unittest

from garns.frontend.template_core import bind_call_arguments


class CallBindingTests(unittest.TestCase):
    def bind(self, arguments):
        def error(message, argument):
            raise ValueError(message)
        return bind_call_arguments(('x', 'y'), arguments, lambda name: name,
                                   lambda argument: argument[0], error)

    def test_named_order_and_mixed_positional_keep_original_arguments(self):
        a, b = ('y', object()), ('x', object())
        result = self.bind((a, b))
        self.assertIs(result[0][0], a)
        self.assertEqual(tuple(formal for _, formal in result), ('y', 'x'))
        self.assertEqual(tuple(formal for _, formal in self.bind(((None, object()), a))), ('x', 'y'))

    def test_invalid_bindings_have_distinct_errors(self):
        for arguments, message in (
            ((('wrong', None),), 'unknown'),
            ((('x', None), ('x', None)), 'duplicate'),
            ((('x', None), (None, None)), 'duplicate'),
            ((('x', None),), 'missing'),
            (((None, None), (None, None), (None, None)), 'too many'),
        ):
            with self.subTest(arguments=arguments), self.assertRaisesRegex(ValueError, message):
                self.bind(arguments)


if __name__ == '__main__':
    unittest.main()
