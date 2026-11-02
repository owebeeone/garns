"""Application target/world views come from native selection and typed transport."""
import json
import os
from pathlib import Path
import tempfile
import subprocess
import sys
import unittest

from garns.resolved_graph import Resource, World, from_graph_json, resolve_application_sources


class NativeApplicationGraphTests(unittest.TestCase):
    def test_shared_world_round_trip_keeps_native_world_interface(self):
        source = 'world App {} create App as app build mainBuild {world app} deployment mainDeployment {world app}'
        live = resolve_application_sources({'main.garns': source}, 'main.garns')
        for graph in (live, from_graph_json(live.to_json())):
            world, = graph.worlds()
            self.assertIsInstance(world, World)
            self.assertEqual(world.name, 'App')
            self.assertEqual(world.declarations(), ())
            self.assertEqual(world.resources(), ())
            self.assertEqual(world.callables(), ())
            self.assertEqual(graph.world('App').identity, world.identity)
            root, = graph.roots()
            self.assertEqual(root.role, 'world')
            self.assertEqual(root.selector, ('app',))
            self.assertEqual(root.declaration.identity, world.identity)
            with self.assertRaises(LookupError):
                world.find(('missing',))

    def test_separate_consumer_creations_keep_distinct_worlds(self):
        source = ('world App[type T] {} build Build[type T] {create App[T] as app world app} '
                  'deployment Deploy[type T] {create App[T] as app world app} '
                  'create Build[Text] as mainBuild create Deploy[Text] as mainDeployment')
        live = resolve_application_sources({'main.garns': source}, 'main.garns')
        for graph in (live, from_graph_json(live.to_json())):
            first, second = graph.worlds()
            self.assertNotEqual(first.identity, second.identity)
            self.assertNotEqual(first.path, second.path)
            self.assertEqual(first.bindings[0][1].name, 'Text')
            with self.assertRaisesRegex(LookupError, 'found 2'):
                graph.world('App')

    def test_world_members_cannot_disappear_into_a_successful_empty_graph(self):
        source = 'world App {record Row {id:Integer} resource Rows of Row {identity(id) supplied unique(id)}} create App as app build mainBuild {world app}'
        with self.assertRaises(ValueError) as raised:
            resolve_application_sources({'main.garns': source}, 'main.garns')
        self.assertEqual(raised.exception.code, 'E_GRAPH_UNSUPPORTED')

    def test_native_selection_does_not_import_python_frontend(self):
        code = '''
import importlib.abc
import sys
class BlockFrontend(importlib.abc.MetaPathFinder):
    def find_spec(self, fullname, path=None, target=None):
        if fullname == 'garns.frontend' or fullname.startswith('garns.frontend.'):
            raise AssertionError('application selection imported Python semantics')
sys.meta_path.insert(0, BlockFrontend())
from garns.resolved_graph import resolve_application_sources
source = 'world App {} create App as app build mainBuild {world app}'
graph = resolve_application_sources({'main.garns': source}, 'main.garns')
assert len(graph.worlds()) == 1
assert graph.worlds()[0].name == 'App'
'''
        subprocess.run([sys.executable, '-c', code], check=True, capture_output=True, text=True)

    def test_world_root_role_and_selector_are_checked_on_import(self):
        live = resolve_application_sources({'main.garns': 'world App {} create App as app build mainBuild {world app}'}, 'main.garns')
        for selector in [['App'], ['wrong'], []]:
            value = json.loads(live.to_json())
            value['roots'][0]['selector'] = selector
            with self.assertRaises(ValueError) as raised:
                from_graph_json(json.dumps(value))
            self.assertEqual(raised.exception.code, 'E_GRAPH_FORMAT')

    def test_owned_records_keep_shared_types_and_distinct_component_fields(self):
        source = ('world App[type T] {public record Row {id:T;other:T}} '
                  'build Build[type T] {create App[T] as app world app} '
                  'deployment Deploy[type T] {create App[T] as app world app} '
                  'create Build[Text] as mainBuild create Deploy[Text] as mainDeployment')
        live = resolve_application_sources({'main.garns': source}, 'main.garns')
        for graph in (live, from_graph_json(live.to_json())):
            first, second = graph.worlds()
            left, right = first.find(('Row',)), second.find(('Row',))
            self.assertNotEqual(left.identity, right.identity)
            lf, rf = left.fields()[0], right.fields()[0]
            self.assertNotEqual(lf.identity, rf.identity)
            self.assertEqual(lf.declared_type.identity, rf.declared_type.identity)
            self.assertEqual(lf.declared_type.name, 'Text')
            self.assertEqual(first.find(('Row', 'id')).identity, lf.identity)
            self.assertEqual(len(first.declarations()), 3)

    def test_duplicate_root_outcomes_do_not_duplicate_world_inventory(self):
        source = 'world App {} create App as app build mainBuild {world app}'
        document = json.loads(resolve_application_sources({'main.garns': source}, 'main.garns').to_json())
        document['roots'].append(document['roots'][0].copy())
        graph = from_graph_json(json.dumps(document))
        self.assertEqual(len(graph.roots()), 2)
        self.assertEqual(len(graph.worlds()), 1)
        self.assertEqual(graph.world('App').name, 'App')

    def test_resources_reuse_row_field_identity_after_import(self):
        source = 'world App {record Row {id:Integer} resource Rows of Row {identity(id) supplied}} create App as app build mainBuild {world app}'
        live = resolve_application_sources({'main.garns': source}, 'main.garns')
        for graph in (live, from_graph_json(live.to_json())):
            world, = graph.worlds()
            resource, = world.resources()
            self.assertIsInstance(resource, Resource)
            row = world.find(('Row',))
            field, = row.fields()
            self.assertEqual(resource.row_type.identity, row.identity)
            self.assertEqual(resource.fields()[0].identity, field.identity)
            self.assertEqual(world.find(('Rows', 'id')).identity, field.identity)
            self.assertEqual(resource.identity_paths, (('id',),))
            self.assertEqual(resource.constraints(), ())
            self.assertIsNone(resource.target_name)

    def test_owned_module_resources_have_distinct_rows_and_shared_types(self):
        source = ('module Data[type T] {public record Row {id:T} resource Rows of Row {identity(id) supplied}} '
                  'world App {create Data[Text] as left create Data[Text] as right} '
                  'create App as app build mainBuild {world app}')
        live = resolve_application_sources({'main.garns': source}, 'main.garns')
        for graph in (live, from_graph_json(live.to_json())):
            world, = graph.worlds()
            left = world.find(('left', 'Rows'))
            right = world.find(('right', 'Rows'))
            self.assertEqual(len(world.resources()), 2)
            self.assertNotEqual(left.row_type.identity, right.row_type.identity)
            self.assertEqual(left.fields()[0].declared_type.identity, right.fields()[0].declared_type.identity)
            self.assertEqual(left.bindings[0][1].name, 'Text')

    def test_resource_identity_rejects_unknown_fields(self):
        source = 'world App {record Row {id:Integer} resource Rows of Row {identity(missing) supplied}} create App as app build mainBuild {world app}'
        with self.assertRaises(ValueError) as raised:
            resolve_application_sources({'main.garns': source}, 'main.garns')
        self.assertEqual(raised.exception.code, 'E_MEMBER')

    def test_nested_record_links_and_resource_paths(self):
        source = ('world App {record Key {id:Integer} record Row {key:Key;other:Key} '
                  'resource Rows of Row {identity(key.id) supplied}} '
                  'create App as app build mainBuild {world app}')
        live = resolve_application_sources({'main.garns': source}, 'main.garns')
        for graph in (live, from_graph_json(live.to_json())):
            world, = graph.worlds()
            key = world.find(('Key',))
            row = world.find(('Row',))
            for field in row.fields():
                self.assertEqual(field.declared_type.identity, key.identity)
            resource, = world.resources()
            self.assertEqual(resource.identity_paths, (('key', 'id'),))
            self.assertEqual(world.find(('Rows', 'key', 'id')).identity, key.fields()[0].identity)
            with self.assertRaises(LookupError):
                world.find(('Rows', 'key', 'missing'))

    def test_recursive_record_link_uses_one_identity(self):
        source = 'world App {record Node {next:Node}} create App as app build mainBuild {world app}'
        live = resolve_application_sources({'main.garns': source}, 'main.garns')
        for graph in (live, from_graph_json(live.to_json())):
            world, = graph.worlds()
            node = world.find(('Node',))
            self.assertEqual(node.fields()[0].declared_type.identity, node.identity)
            self.assertEqual(world.find(('Node', 'next', 'next')).identity, node.fields()[0].identity)

    def test_import_rejects_resource_type_and_identity_corruption(self):
        source = ('world App {record Key {id:Integer} record Row {key:Key} '
                  'resource Rows of Row {identity(key.id) supplied}} '
                  'create App as app build mainBuild {world app}')
        original = resolve_application_sources({'main.garns': source}, 'main.garns').to_json()
        for corruption in ('field-type', 'identity-path', 'field-inventory'):
            with self.subTest(corruption=corruption):
                document = json.loads(original)
                resource_id, resource = next((key, node) for key, node in document['nodes'].items()
                                             if node.get('view') == 'resource')
                field = next(node for node in document['nodes'].values() if node.get('view') == 'field')
                if corruption == 'field-type':
                    field['details']['declared_type'] = {'ref': resource_id}
                elif corruption == 'identity-path':
                    resource['details']['identity_paths'] = [['key', 'missing']]
                else:
                    resource['details']['fields'] = resource['arguments']
                with self.assertRaises(ValueError):
                    from_graph_json(json.dumps(document))

    def test_fixed_application_golden_and_cross_process_stability(self):
        directory = Path(__file__).resolve().parents[1] / 'native/resolver/tests/data/resolved_graph'
        source = (directory / 'application.garns').read_text()
        expected = (directory / 'application.resolved.garns.json').read_text()
        live = resolve_application_sources({'main.garns': source}, 'main.garns')
        self.assertEqual(live.to_json(), expected)
        self.assertEqual(from_graph_json(expected).to_json(), expected)
        script = ("import sys; from garns.resolved_graph import resolve_application_sources; "
                  "sys.stdout.write(resolve_application_sources({'main.garns':sys.stdin.read()},'main.garns').to_json())")
        for seed in ('1', '42'):
            with tempfile.TemporaryDirectory() as cwd:
                result = subprocess.run([sys.executable, '-c', script], input=source, text=True,
                                        capture_output=True, check=True, cwd=cwd,
                                        env=dict(os.environ, PYTHONHASHSEED=seed))
                self.assertEqual(result.stdout, expected)
