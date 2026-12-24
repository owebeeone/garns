"""Chosen composition syntax and removal of its superseded spellings."""
import unittest

import test_frontend as fixtures
from garns import parse_document, ValidationError


class SyntaxMigrationTests(unittest.TestCase):
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected
    resolve = fixtures.FrontendTests.resolve

    @classmethod
    def setUpClass(cls):
        fixtures.FrontendTests.setUpClass()

    def test_superseded_spellings_are_rejected(self):
        for source in [
            'module M {} instance selected=M',
            'module M {} export instance selected=M',
            'module M {} assembly A {instance selected=M}',
            'module M {signature S {method get() returns Text}}',
            'module M {requires pure function get() returns Text}',
            'module M {} module C {shared inherit M as child using selected}',
            'world W {assembly A}',
            'world W {instances selected}',
        ]:
            with self.subTest(source=source):
                with self.assertRaises(ValidationError):
                    parse_document(source)

    def test_new_forms_preserve_selected_identity_and_visibility(self):
        resolver, report = self.accepted(
            'module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}} module Reader[public component D:Data.Surface] {public shared inherit D as data public alias D.Rows as Visible} world Root {public create Data as database public create Reader[database] as reads} export create Root as application build mainBuild {world application} deployment Hosting {world application}')
        from garns.resolved_graph import from_graph_json
        graph = resolver.checked_graph('/virtual/test.garns')
        for selected in (graph, from_graph_json(graph.to_json())):
            world, = selected.worlds()
            direct = world.find(['database', 'Rows'])
            shared = world.find(['reads', 'Visible'])
            self.assertEqual(direct.identity, shared.alias_target.identity)
        self.assertTrue(report['passed'])

    def test_uncreated_world_is_not_a_consumer_root(self):
        self.rejected('world Root {} build Code {world Root}', 'E_WORLD_INCOMPLETE')
        self.rejected('world Root {} deployment Hosting {world Root}', 'E_WORLD_INCOMPLETE')

    def test_operation_result_block_is_retained(self):
        self.accepted('module M {public operation Echo(value:Text) {returns {value}}}')

    def test_source_and_view_aliases_remain_read_only(self):
        for relation in ('S', 'V'):
            for aliases, target in [('', relation),
                                    (f'alias {relation} as Chosen ', 'Chosen'),
                                    (f'alias {relation} as First alias First as Chosen ', 'Chosen')]:
                source = ('world Root {public record Row {id:Text} '
                          'public source S of Row {key(id)} '
                          'public view V of Row {key(id) '
                          'select {from S as row show id=row.id}} ' + aliases +
                          'operation Change() {effects {remove ' + target + '}}} '
                          'create Root as application')
                with self.subTest(relation=relation, target=target):
                    self.rejected(source, 'E_COLLECTION_READ_ONLY')


if __name__ == '__main__':
    unittest.main()
