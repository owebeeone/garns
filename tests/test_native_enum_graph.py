"""Selected enum membership through native and imported graph views."""
import unittest

from garns.resolved_graph import Type, from_graph_json, resolve_application_sources


class EnumGraphTests(unittest.TestCase):
    def test_ordered_variants_remain_nominal(self):
        source = ('world App {enum Stage {Zulu,Alpha,low-case} record Row {stage:Stage}} '
                  'create App as app build mainBuild {world app}')
        live = resolve_application_sources({'main.garns': source}, 'main.garns')
        for graph in (live, from_graph_json(live.to_json())):
            world, = graph.worlds()
            stage = world.find(('Stage',))
            self.assertIsInstance(stage, Type)
            self.assertEqual(stage.fields(), ())
            self.assertEqual(world.find(('Row',)).variants(), ())
            self.assertEqual(world.find(('Row', 'stage')).declared_type.identity, stage.identity)
            members = stage.variants()
            self.assertEqual(tuple(member.name for member in members), ('Zulu', 'Alpha', 'low-case'))
            self.assertTrue(all(member.kind == 'enum_variant' for member in members))
            self.assertEqual(len({member.identity for member in members}), 3)
