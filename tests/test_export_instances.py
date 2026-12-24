"""Declaration-site instance exports preserve ordinary binding and visibility rules."""
from pathlib import Path
import unittest

import test_frontend as fixtures


class ExportInstanceTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    def test_parse_exported_instance(self):
        tree = fixtures.syntax.parse_document('export create Missing[Text] as selected')
        document = fixtures.syntax.parse_document('export create Missing[Text] as selected', '/virtual/test.garns')
        self.assertEqual(document['root']['children'][0]['node'], 'exported_decl')

    def test_incomplete_or_nested_export_is_not_admitted(self):
        for source in ['export instance selected', 'export instance selected=',
                       'module M {export create Other as selected}']:
            with self.subTest(source=source):
                with self.assertRaises(fixtures.syntax.ValidationError):
                    fixtures.syntax.parse_document(source)

    def test_parameterized_instance_aliases_preserve_identity_and_substitution(self):
        sources = {
            'base.garns': 'module Box[type T] {public type Item=T} export create Box[Text] as words export create Box[Integer] as numbers',
            'middle.garns': 'import "base.garns" as base select {export words as Renamed} '
                            'export base.words as Again',
            'app.garns': 'import "middle.garns" as middle select {Renamed, Again} '
                         'import "base.garns" as base select {numbers} '
                         'module Consumer {type A=Renamed.Item type B=Again.Item '
                         'type C=numbers.Item}',
        }
        _, report = self.accepted(sources)
        self.assertTrue(report['complete'], report)
        sources['app.garns'] += (
            ' module Observe[component X,component Y,component Z] {} '
            'create Observe[Renamed,Again,numbers] as proof'
        )
        _, report = self.accepted(sources)
        proof, = [a for a in report['template_applications'] if a['family']['name'] == 'Observe']
        first, second, other = (b['selection'] for b in proof['bindings'])
        self.assertEqual(first['reference_id'], second['reference_id'])
        self.assertNotEqual(first['instance'], other['instance'])
        for name, expected in [('Renamed', 'Text'), ('Again', 'Text'), ('numbers', 'Integer')]:
            self.accepted(dict(sources, **{'app.garns': sources['app.garns'] +
                f' module Require[type T:{expected}] {{}} create Require[{name}.Item] as checked'}))

    def test_separate_export_remains_supported(self):
        self.accepted({'base.garns': 'module M {public type Item=Text} create M as selected export selected',
                       'app.garns': 'import "base.garns" as p select {selected} '
                                    'module C {type T=selected.Item}'})

    def test_unexported_instance_and_private_members_stay_hidden(self):
        self.rejected({'base.garns': 'module M {} create M as hidden',
                       'app.garns': 'import "base.garns" as p select {hidden}'},
                      'E_NOT_EXPORTED')
        self.rejected({'base.garns': 'module M {private type Secret=Text} export create M as selected',
                       'app.garns': 'import "base.garns" as p '
                                    'module C {type T=p.selected.Secret}'}, 'E_VISIBILITY')

    def test_exported_instance_keeps_arity_and_duplicate_checks(self):
        self.rejected('module Box[type T] {} export create Box as selected', 'E_ARITY')
        self.rejected('module M {} export create M as selected export selected',
                      'E_DUPLICATE_EXPORT')


if __name__ == '__main__':
    unittest.main()
