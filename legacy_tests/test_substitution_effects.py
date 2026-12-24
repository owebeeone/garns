"""Nested speculative journals restore cache containers and publication hooks."""
from types import SimpleNamespace
import unittest

from garns.frontend.substitution_context import SubstitutionContext


class SubstitutionEffectsTests(unittest.TestCase):
    def test_nested_cache_rollback_preserves_container_identity(self):
        context = SubstitutionContext()
        hook, stable = object(), object()
        owner = SimpleNamespace(events=[], cache={'stable': stable}, checked={'stable'}, observer=hook)
        cache, checked = owner.cache, owner.checked
        outer = context.begin_effects(owner, ('events',), ('observer',), collections=('cache', 'checked'))
        owner.cache['outer'] = 1
        owner.checked.add('outer')
        owner.events.append('outer')
        inner = context.begin_effects(owner, ('events',), ('observer',), collections=('cache', 'checked'))
        owner.cache.clear()
        owner.checked.clear()
        owner.events.append('inner')
        inner()
        self.assertEqual(owner.cache, {'stable': stable, 'outer': 1})
        self.assertEqual(owner.checked, {'stable', 'outer'})
        self.assertEqual(owner.events, ['outer'])
        self.assertIsNone(owner.observer)
        outer()
        self.assertIs(owner.cache, cache)
        self.assertIs(owner.checked, checked)
        self.assertIs(owner.cache['stable'], stable)
        self.assertEqual(owner.checked, {'stable'})
        self.assertEqual(owner.events, [])
        self.assertIs(owner.observer, hook)
        self.assertEqual(context.tokens, [])
        self.assertEqual(context.speculating, 0)


if __name__ == '__main__':
    unittest.main()
