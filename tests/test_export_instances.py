"""Declaration-site instance exports preserve ordinary binding and visibility rules."""
from pathlib import Path
import unittest

import test_frontend as fixtures
from garns.frontend.templates import canonical


class ExportInstanceTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.syntax.make_parser()

    def test_parse_exported_instance(self):
        tree = fixtures.syntax.parse_text('export instance selected=Missing<Text>', self.parser)
        document = fixtures.syntax.tree_document(tree, 'export instance selected=Missing<Text>',
                                                '/virtual/test.garns')
        self.assertEqual(document['root']['children'][0]['node'], 'exported_decl')

    def test_incomplete_or_nested_export_is_not_admitted(self):
        for source in ['export instance selected', 'export instance selected=',
                       'module M {export instance selected=Other}']:
            with self.subTest(source=source):
                with self.assertRaises(fixtures.syntax.ValidationError):
                    fixtures.syntax.parse_text(source, self.parser)

    def test_parameterized_instance_aliases_preserve_identity_and_substitution(self):
        resolver, report = self.accepted({
            'base.garns': 'module Box<type T> {public type Item=T} '
                          'export instance words=Box<Text> '
                          'export instance numbers=Box<Integer>',
            'middle.garns': 'import "base.garns" as base select {export words as Renamed} '
                            'export base.words as Again',
            'app.garns': 'import "middle.garns" as middle select {Renamed, Again} '
                         'import "base.garns" as base select {numbers} '
                         'module Consumer {type A=Renamed.Item type B=Again.Item '
                         'type C=numbers.Item}',
        })
        self.assertTrue(report['complete'], report)
        aliases = resolver.exports[Path('/virtual/middle.garns')]
        scope = resolver.files[Path('/virtual/app.garns')]
        selected = []
        for name in ['Renamed', 'Again']:
            ref = aliases[name]
            selected.append(resolver.dereference(ref, scope, ref.symbol.node))
        self.assertEqual(selected[0].identity(), selected[1].identity())
        numbers = resolver.exports[Path('/virtual/base.garns')]['numbers']
        number_instance = resolver.dereference(numbers, scope, numbers.symbol.node)
        self.assertNotEqual(selected[0].identity(), number_instance.identity())
        for instance, expected in [(selected[0], 'Text'), (number_instance, 'Integer')]:
            member = resolver.member(instance, 'Item', scope, instance.symbol.node)
            self.assertEqual(canonical(resolver, member).symbol.name, expected)

    def test_separate_export_remains_supported(self):
        self.accepted({'base.garns': 'module M {public type Item=Text} '
                                     'instance selected=M export selected',
                       'app.garns': 'import "base.garns" as p select {selected} '
                                    'module C {type T=selected.Item}'})

    def test_unexported_instance_and_private_members_stay_hidden(self):
        self.rejected({'base.garns': 'module M {} instance hidden=M',
                       'app.garns': 'import "base.garns" as p select {hidden}'},
                      'E_NOT_EXPORTED')
        self.rejected({'base.garns': 'module M {private type Secret=Text} '
                                     'export instance selected=M',
                       'app.garns': 'import "base.garns" as p '
                                    'module C {type T=p.selected.Secret}'}, 'E_VISIBILITY')

    def test_exported_instance_keeps_arity_and_duplicate_checks(self):
        self.rejected('module Box<type T> {} export instance selected=Box', 'E_ARITY')
        self.rejected('module M {} export instance selected=M export selected',
                      'E_DUPLICATE_EXPORT')


if __name__ == '__main__':
    unittest.main()
