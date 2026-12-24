"""Native declaration choice for every guarded template family."""
import unittest

import test_native_candidate as native


FAMILIES = ('module', 'world', 'build', 'deployment', 'type', 'intent', 'record',
            'trait', 'value', 'recipe read', 'recipe mutate', 'profile', 'alias', 'concept')
MODULAR = {'module', 'world', 'build', 'deployment'}


class GuardSelectionTests(unittest.TestCase):
    def routes(self, source, succeeds=True):
        report = native.NativeCandidateTests.route(self, source, succeeds)
        for diagnostic in report['diagnostics']:
            self.assertNotIn("UNSUPPORTED", diagnostic["code"])
            self.assertNotEqual(diagnostic["code"], "E_INTERNAL")
            self.assertGreater(diagnostic["line"], 0)
            self.assertGreater(diagnostic["column"], 0)
        return report

    def assert_choice(self, kind, source, offset):
        report = self.routes(source)
        choices = [app['selected'] for app in report['template_applications']
                   if app['family']['name'] == 'F']
        # Erased alias and value origins are checked directly before
        # unaliasing in consumer_inspection.rs, across both declaration orders.
        if kind in {"alias", "value"}:
            self.assertFalse(choices)
            return
        self.assertTrue(choices, source)
        for selected in choices:
            self.assertEqual((selected['line'], selected['column']), (1, offset + 1))

    def tail(self, kind, selected=False):
        typed = 'Integer' if selected else 'T'
        if kind in MODULAR:
            return '{public type Marker=' + typed + '}'
        if kind in {'record', 'trait'}:
            return '{item:' + typed + '}'
        if kind == 'intent':
            return ':' + typed
        if kind in {'profile', 'recipe read', 'recipe mutate'}:
            return '{}'
        if kind == 'concept':
            return '= evaluate(true);'
        return '=' + typed + ';'

    def family_source(self, kind, actual='Integer,1', primary_guard='', specials=''):
        definitions = (f'{kind} F[type T,value N:Integer] {primary_guard} {self.tail(kind)} ' + specials)
        if kind in MODULAR:
            return definitions + f'export create F[{actual}] as selected'
        return 'module M {public ' + definitions + f'public alias Chosen=F[{actual}];}} export create M as selected'

    def test_every_kind_true_false_local_and_pending_to_bound(self):
        for kind in FAMILIES:
            for actual, succeeds in [('Integer,1', True), ('Integer,0', False)]:
                with self.subTest(kind=kind, actual=actual):
                    self.routes(self.family_source(kind, actual, 'requires evaluate(N > 0)'), succeeds)
            # Check the declaration separately from each concrete use.
            source = (f'{kind} F[type T,value N:Integer] requires evaluate(N > 0) {self.tail(kind)}'
                      if kind in MODULAR else f'module M {{public {kind} F[type T,value N:Integer] requires evaluate(N > 0) {self.tail(kind)}}}')
            with self.subTest(kind=kind, form='generic-only'):
                self.routes(source)

    def test_every_kind_guarded_primary_full_partial_shared_owners(self):
        for kind in FAMILIES:
            specials = (f'specialize {kind} F[Text,1] requires evaluate(true) {self.tail(kind, True)} specialize[type U,value K:Integer] {kind} F[list[U],K] requires evaluate(K > 0) {self.tail(kind, True)} ')
            for actual, marker in [('Integer,1', kind + ' F'), ('Text,1', 'specialize '),
                                   ('list[Integer],1', 'specialize[')]:
                with self.subTest(kind=kind, actual=actual):
                    source = self.family_source(kind, actual, 'requires evaluate(N > 0)', specials)
                    self.assert_choice(kind, source, source.index(marker))

    def test_every_kind_family_role_and_primary_only_restriction(self):
        for kind in FAMILIES:
            full = f'specialize {kind} F[Text,0] {self.tail(kind, True)} '
            with self.subTest(kind=kind, scenario='primary-local-does-not-restrict-full'):
                self.routes(self.family_source(kind, 'Text,0', 'requires all evaluate(N >= 0) requires evaluate(N > 0)', full))
            with self.subTest(kind=kind, scenario='family-rejects-full'):
                self.routes(self.family_source(kind, 'Text,0', 'requires all evaluate(N > 0)', full), False)
            forbidden = f'specialize {kind} F[Text,1] requires all evaluate(true) {self.tail(kind, True)} '
            with self.subTest(kind=kind, scenario='family-on-specialization'):
                self.routes(self.family_source(kind, 'Text,1', '', forbidden), False)

    def test_every_kind_different_same_pattern_guards_and_order_invariance(self):
        for kind in FAMILIES:
            positive = (f'specialize[type U,value K:Integer] {kind} F[U,K] requires evaluate(K > 0) {self.tail(kind, True)} ')
            negative = (f'specialize[type V,value L:Integer] {kind} F[V,L] requires evaluate(L < 0) {self.tail(kind, True)} ')
            for specials in [positive + negative, negative + positive]:
                for actual, marker in [('Integer,1', 'K > 0'), ('Integer,-1', 'L < 0'), ('Integer,0', None)]:
                    with self.subTest(kind=kind, actual=actual, reverse=specials.startswith(negative)):
                        source = self.family_source(kind, actual, '', specials)
                        expected = source.rfind('specialize[', 0, source.index(marker)) if marker else source.index(kind + ' F')
                        self.assert_choice(kind, source, expected)
