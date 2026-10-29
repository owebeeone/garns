"""Permitted formation failure cannot hide an independent later argument."""
import unittest

from garns.frontend.template_core import bind_formals


class DependentFailure(Exception):
    pass


class ArgumentSchedulingTests(unittest.TestCase):
    def test_later_hard_error_wins_after_dependent_placeholder(self):
        failure = DependentFailure('dependent first')
        bindings, visited = {}, []
        def bind(formal, syntax, supplied, index):
            visited.append(formal)
            if formal == 'T':
                raise failure
            self.assertIsNone(bindings['T'])
            raise ValueError('independent second')
        def recover(error, formal, syntax, supplied, index):
            self.assertIs(error, failure)
            bindings[formal] = None
        with self.assertRaisesRegex(ValueError, 'independent second'):
            bind_formals(('T', 'U'), ('dependent', 'bad'), lambda f: None, bind,
                         self.fail, self.fail, failure_types=(DependentFailure,), recover=recover)
        self.assertEqual(visited, ['T', 'U'])

    def test_original_failure_is_rethrown_before_results_escape(self):
        failure = DependentFailure('dependent')
        visited = []
        def bind(formal, syntax, supplied, index):
            visited.append(formal)
            if formal == 'T':
                raise failure
            return syntax
        with self.assertRaises(DependentFailure) as raised:
            bind_formals(('T', 'U'), (1, 2), lambda f: None, bind, self.fail, self.fail,
                         failure_types=(DependentFailure,), recover=lambda *args: None)
        self.assertIs(raised.exception, failure)
        self.assertEqual(visited, ['T', 'U'])

    def test_excess_syntax_and_defaults_are_validated_before_dependent_exit(self):
        def dependent(*args):
            raise DependentFailure('dependent')
        def hard_extra(syntax, index):
            raise ValueError('independent extra')
        with self.assertRaisesRegex(ValueError, 'independent extra'):
            bind_formals(('T',), (1, 'bad'), lambda f: None, dependent, self.fail, dependent,
                         failure_types=(DependentFailure,), recover=lambda *args: None,
                         inspect_extra=hard_extra)
        def bind(formal, syntax, supplied, index):
            raise ValueError('independent default')
        with self.assertRaisesRegex(ValueError, 'independent default'):
            bind_formals(('T', 'U'), (), lambda f: None if f == 'T' else 'bad', bind,
                         dependent, self.fail, failure_types=(DependentFailure,),
                         recover=lambda *args: None)

    def test_without_recovery_preserves_immediate_failure(self):
        visited = []
        def bind(formal, syntax, supplied, index):
            visited.append(formal)
            raise DependentFailure('original')
        with self.assertRaises(DependentFailure):
            bind_formals(('T', 'U'), (1, 2), lambda f: None, bind, self.fail, self.fail)
        self.assertEqual(visited, ['T'])


if __name__ == '__main__':
    unittest.main()
