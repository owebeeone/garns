"""Named inherited storage: source lookup and stable concrete graph addresses."""
import unittest

import test_renamer_mapping as fixtures


BASE = '''module Base<type Id> {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}'''


def program(definitions, world='public create Both as data', query=''):
    return (definitions+'world App {'+world+' '+query+'} '
            'deployment mainDeployment {create App as application world application '
            'store main=backend("postgresql","18") '
            'import "names.garns" as Mapping select {Names}}')


class NamedInheritanceTests(unittest.TestCase):
    analyze = fixtures.RenamerMappingTests.analyze
    codes = fixtures.RenamerMappingTests.codes
    accepted = fixtures.RenamerMappingTests.accepted
    proposal = fixtures.RenamerMappingTests.proposal

    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.RenamerMappingTests.parser if hasattr(
            fixtures.RenamerMappingTests, 'parser') else fixtures.make_parser()

    def test_two_bound_bases_are_named_in_both_source_and_renamer(self):
        source = program(BASE+'module Both inherits Base<Text> as contacts, '
                         'Base<Integer> as accounts {}',
                         query='public query read() {select {data.contacts.Rows}}')
        report = self.analyze(source)
        self.assertEqual(self.codes(report), {'E_RENAMER_INCOMPLETE'}, report['diagnostics'])
        entries = self.proposal(report)['entries']
        self.assertEqual({e['path'] for e in entries}, {
            'mainDeployment.application.data.contacts.Rows',
            'mainDeployment.application.data.contacts.Rows.id',
            'mainDeployment.application.data.accounts.Rows',
            'mainDeployment.application.data.accounts.Rows.id'})
        self.assertEqual(len({e['object'] for e in entries}), 4)
        self.assertTrue(self.analyze(source, self.accepted(source))['complete'])

    def test_unnamed_storage_base_is_rejected_without_any_renamer(self):
        source = program(BASE+'module Both inherits Base<Text> {}').replace(' select {Names}', '')
        report = self.analyze(source)
        self.assertIn('E_INHERITANCE_NAME', self.codes(report))

    def test_type_only_inheritance_does_not_require_a_name(self):
        source = program('module Base {public type Value=Text} module Both inherits Base {}')
        self.assertTrue(self.analyze(source)['complete'])

    def test_nested_creations_make_base_stateful(self):
        definitions = BASE.replace('module Base', 'module Inner')
        definitions += ('module Base<type Id> {public create Inner<Id> as child} '
                        'module Both inherits Base<Text> {}')
        self.assertIn('E_INHERITANCE_NAME', self.codes(self.analyze(program(definitions))))
        source = program(definitions.replace('inherits Base<Text> {}', 'inherits Base<Text> as storage {}'))
        report = self.analyze(source)
        self.assertEqual(self.codes(report), {'E_RENAMER_INCOMPLETE'}, report['diagnostics'])
        self.assertTrue(any('.data.storage.child.Rows' in e['path']
                            for e in self.proposal(report)['entries']))

    def test_alias_collisions_are_errors(self):
        for body in ['module Both inherits Base<Text> as X, Base<Integer> as X {}',
                     'module Both inherits Base<Text> as X {public create Base<Integer> as X}',
                     'module Both inherits Base<Text> as Rows {}']:
            report = self.analyze(program(BASE+body))
            self.assertIn('E_INHERITANCE_ALIAS', self.codes(report))

    def test_unqualified_ambiguous_member_is_still_an_error(self):
        source = program(BASE+'module Both inherits Base<Text> as contacts, '
                         'Base<Integer> as accounts {}',
                         query='public query read() {select {data.Rows}}')
        self.assertIn('E_AMBIGUOUS', self.codes(self.analyze(source)))

    def test_qualified_specializations_can_have_different_contents(self):
        source = program(BASE+'specialize module Base<Integer> {'
                         'public record R {id:Integer} public resource Numbers of R {'
                         'identity(id) supplied}} module Both inherits Base<Text> as contacts, '
                         'Base<Integer> as accounts {}',
                         query='public query read() {select {data.accounts.Numbers}}')
        report = self.analyze(source)
        entries = self.proposal(report)['entries']
        self.assertEqual(self.codes(report), {'E_RENAMER_INCOMPLETE'}, report['diagnostics'])
        self.assertEqual(len(entries), 4)
        self.assertTrue(any('.contacts.Rows' in e['path'] for e in entries))
        self.assertTrue(any('.accounts.Numbers' in e['path'] for e in entries))

    def test_diamonds_deduplicate_only_identical_bound_origins(self):
        for right_type, count in [('Text', 2), ('Integer', 4)]:
            definitions = (BASE+'module L inherits Base<Text> as base {} '
                           'module R inherits Base<'+right_type+'> as base {} '
                           'module Both inherits L as left, R as right {}')
            source = program(definitions)
            report = self.analyze(source)
            self.assertEqual(self.codes(report), {'E_RENAMER_INCOMPLETE'}, report['diagnostics'])
            entries = self.proposal(report)['entries']
            self.assertEqual(len(entries), count)
            self.assertEqual(len({e['object'] for e in entries}), count)

    def test_named_base_does_not_allocate_a_fresh_copy(self):
        source = program(BASE+'module Both inherits Base<Text> as inherited {'
                         'public create Base<Text> as fresh}')
        entries = self.proposal(self.analyze(source))['entries']
        self.assertEqual(len(entries), 4)
        self.assertEqual(len({e['object'] for e in entries}), 4)

    def test_definition_rename_keeps_creation_paths_and_accepted_names(self):
        source = program(BASE+'module Both inherits Base<Text> as storage {}')
        names = self.accepted(source)
        before = self.proposal(self.analyze(source, names))
        changed = source.replace('Base', 'MovedDefinition')
        report = self.analyze(changed, names)
        after = self.proposal(report)
        self.assertTrue(report['complete'], report['diagnostics'])
        self.assertEqual([(e['path'],e['object'],e['value']) for e in before['entries']],
                         [(e['path'],e['object'],e['value']) for e in after['entries']])

    def test_definition_can_move_under_a_namespace_without_changing_creation_paths(self):
        original = program(BASE+'module Both inherits Base<Text> as storage {}')
        names = self.accepted(original)
        moved_base = 'module Definitions {'+BASE.replace('module Base', 'public module Base')+'}'
        moved = program(moved_base+'module Both inherits Definitions.Base<Text> as storage {}')
        before = self.proposal(self.analyze(original, names))
        report = self.analyze(moved, names)
        self.assertTrue(report['complete'], report['diagnostics'])
        after = self.proposal(report)
        self.assertEqual([(e['path'],e['object'],e['value']) for e in before['entries']],
                         [(e['path'],e['object'],e['value']) for e in after['entries']])

    def test_alias_rename_requires_explicit_mapping_reconciliation(self):
        source = program(BASE+'module Both inherits Base<Text> as storage {}')
        names = self.accepted(source)
        report = self.analyze(source.replace('as storage', 'as renamed'), names)
        self.assertIn('E_RENAMER_PATH', self.codes(report))
        self.assertEqual({e['state'] for e in self.proposal(report)['entries']},
                         {'unresolved', 'unmapped'})

    def test_aliases_remain_distinct_under_separate_parent_creations(self):
        source = program(BASE+'module Both inherits Base<Text> as storage {}',
                         world='public create Both as first public create Both as second')
        entries = self.proposal(self.analyze(source))['entries']
        self.assertEqual(len(entries), 4)
        self.assertEqual(len({e['object'] for e in entries}), 4)
        self.assertTrue(any('.first.storage.Rows' in e['path'] for e in entries))
        self.assertTrue(any('.second.storage.Rows' in e['path'] for e in entries))

    def test_private_storage_is_enumerated_without_exporting_it_to_queries(self):
        definitions = BASE.replace('public resource Rows', 'private resource Rows')
        source = program(definitions+'module Both inherits Base<Text> as storage {}')
        report = self.analyze(source)
        self.assertEqual(len(self.proposal(report)['entries']), 2)
        queried = source.replace('world App {',
            'world App {public query read() {select {data.storage.Rows}} ')
        self.assertIn('E_VISIBILITY', self.codes(self.analyze(queried)))

    def test_storage_inspection_preserves_recursive_creation_detection(self):
        source = program('module Endless<type T> {public create Endless<T> as next} '
                         'module Both inherits Endless<Text> {}')
        report = self.analyze(source)
        self.assertIn('E_CREATION_CYCLE', self.codes(report))
        self.assertEqual(report['renamer_proposals'], [])

    def test_ordinary_definitions_skip_identity_walk_when_no_inherited_views_exist(self):
        from types import SimpleNamespace
        from unittest.mock import Mock
        from garns.frontend.composition import selected
        identity = Mock(side_effect=AssertionError('unnecessary graph identity walk'))
        ref = SimpleNamespace(symbol=SimpleNamespace(kind='module'), instance=(), identity=identity)
        resolver = SimpleNamespace(components={}, inherited_components=set())
        self.assertFalse(selected(resolver, ref))
        identity.assert_not_called()

    def test_named_shared_paths_do_not_traverse_type_formals(self):
        source = program(BASE+'create Base<Text> as left create Base<Integer> as right '
                         'module Both {public shared inherit left as L public shared inherit right as R}')
        report = self.analyze(source)
        self.assertEqual(self.codes(report), {'E_RENAMER_INCOMPLETE'}, report['diagnostics'])
        self.assertEqual(len(self.proposal(report)['entries']), 4)


if __name__ == '__main__':
    unittest.main()
