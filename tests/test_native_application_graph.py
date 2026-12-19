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
        live = resolve_application_sources({'main.garns': source}, 'main.garns')
        for graph in (live, from_graph_json(live.to_json())):
            row, = graph.world("App").resources()
            clause, = row.constraints()
            self.assertEqual(clause["node"], "unique_clause")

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
        from test_switch_goldens import with_offsets
        current = with_offsets(expected, source)
        self.assertEqual(live.to_json(), current)
        self.assertEqual(from_graph_json(expected).to_json(), expected)
        script = ("import sys; from garns.resolved_graph import resolve_application_sources; "
                  "sys.stdout.write(resolve_application_sources({'main.garns':sys.stdin.read()},'main.garns').to_json())")
        for seed in ('1', '42'):
            with tempfile.TemporaryDirectory() as cwd:
                result = subprocess.run([sys.executable, '-c', script], input=source, text=True,
                                        capture_output=True, check=True, cwd=cwd,
                                        env=dict(os.environ, PYTHONHASHSEED=seed))
                self.assertEqual(result.stdout, current)

    def test_selected_consumer_members_are_checked_or_rejected(self):
        for consumer, target in (('build', 'mainBuild'), ('deployment', 'mainDeployment')):
            for member in ('record Row {id:Missing}', 'alias x=Missing', 'create Missing as unused'):
                with self.subTest(consumer=consumer, member=member):
                    source = ('world App {} create App as app ' + consumer + ' ' + target
                              + ' {world app\n' + member + '}')
                    with self.assertRaises(ValueError) as raised:
                        resolve_application_sources({'main.garns': source}, 'main.garns')
                    self.assertIn(raised.exception.code, ('E_SCHEDULER_UNSUPPORTED', 'E_NAME'))
                    self.assertEqual(raised.exception.origin['line'], 2)

    def test_import_rejects_foreign_or_missing_owned_context(self):
        source = ('world App[type T] {record Row {id:T} resource Rows of Row {identity(id) supplied}} '
                  'build B[type T] {create App[T] as app world app} '
                  'deployment D[type T] {create App[T] as app world app} '
                  'create B[Text] as mainBuild create D[Integer] as mainDeployment')
        original = resolve_application_sources({'main.garns': source}, 'main.garns').to_json()
        for corruption in ('missing-bindings', 'foreign-bindings', 'foreign-row', 'foreign-type'):
            with self.subTest(corruption=corruption):
                document = json.loads(original)
                nodes = document['nodes']
                def find(view, owner):
                    return next((key, node) for key, node in nodes.items()
                                if node.get('view') == view and node['path'][0] == owner)
                _, field = find('field', 'mainBuild')
                _, other_field = find('field', 'mainDeployment')
                row_id, row = find('type', 'mainDeployment')
                _, resource = find('resource', 'mainBuild')
                if corruption == 'missing-bindings':
                    field['bindings'] = field['arguments']
                elif corruption == 'foreign-bindings':
                    field['bindings'] = other_field['bindings']
                elif corruption == 'foreign-type':
                    field['details']['declared_type'] = {'ref': row_id}
                else:
                    resource['details']['row_type'] = {'ref': row_id}
                    resource['details']['fields'] = row['details']['fields']
                with self.assertRaises(ValueError) as raised:
                    from_graph_json(json.dumps(document))
                self.assertEqual(raised.exception.code, 'E_GRAPH_FORMAT')

    def test_import_keeps_ownership_when_world_paths_and_bindings_match(self):
        sources = {
            'shared.garns': 'export world App {record Row {id:Text} resource Rows of Row {identity(id) supplied}}',
            'left.garns': 'import "shared.garns" as Common export create Common.App as app',
            'right.garns': 'import "shared.garns" as Common export create Common.App as app',
            'main.garns': 'import "left.garns" as L import "right.garns" as R build mainBuild {world L.app} deployment mainDeployment {world R.app}',
        }
        live = resolve_application_sources(sources, 'main.garns')
        first, second = live.worlds()
        self.assertEqual(first.path, second.path)
        self.assertEqual(first.bindings, second.bindings)
        self.assertNotEqual(first.identity, second.identity)
        original = live.to_json()
        self.assertEqual(len(from_graph_json(original).worlds()), 2)
        for corruption in ('foreign-row', 'foreign-type', 'shared-inventory'):
            with self.subTest(corruption=corruption):
                document = json.loads(original)
                nodes = document['nodes']
                worlds = [node for node in nodes.values() if node.get('view') == 'world']
                def members(world):
                    sequence = nodes[world['details']['declarations']['ref']]
                    return [item['ref'] for item in sequence['representation']['items']]
                first_members, second_members = map(members, worlds)
                field_id = next(key for key in first_members if nodes[key].get('view') == 'field')
                resource_id = next(key for key in first_members if nodes[key].get('view') == 'resource')
                row_id = next(key for key in second_members if nodes[key].get('view') == 'type')
                if corruption == 'foreign-row':
                    nodes[resource_id]['details']['row_type'] = {'ref': row_id}
                    nodes[resource_id]['details']['fields'] = nodes[row_id]['details']['fields']
                elif corruption == 'foreign-type':
                    nodes[field_id]['details']['declared_type'] = {'ref': row_id}
                else:
                    worlds[0]['details']['declarations'] = worlds[1]['details']['declarations']
                with self.assertRaises(ValueError) as raised:
                    from_graph_json(json.dumps(document))
                self.assertEqual(raised.exception.code, 'E_GRAPH_FORMAT')

    def test_import_rejects_foreign_rows_within_one_world(self):
        source = ('module Data[type T] {record Row {id:T} resource Rows of Row {identity(id) supplied}} '
                  'world App {create Data[Text] as left create Data[Text] as right} '
                  'create App as app build mainBuild {world app}')
        original = resolve_application_sources({'main.garns': source}, 'main.garns').to_json()
        for corruption in ('foreign-row', 'foreign-type'):
            with self.subTest(corruption=corruption):
                document = json.loads(original)
                nodes = document['nodes']
                row_id, row = next((key, node) for key, node in nodes.items()
                                   if node.get('view') == 'type' and node['path'] == ['app', 'right', 'Row'])
                resource = next(node for node in nodes.values()
                                if node.get('view') == 'resource' and node['path'] == ['app', 'left', 'Rows'])
                if corruption == 'foreign-row':
                    resource['details']['row_type'] = {'ref': row_id}
                    resource['details']['fields'] = row['details']['fields']
                else:
                    field = next(node for node in nodes.values()
                                 if node.get('view') == 'field' and node['path'] == ['app', 'left', 'Row', 'id'])
                    field['details']['declared_type'] = {'ref': row_id}
                with self.assertRaises(ValueError) as raised:
                    from_graph_json(json.dumps(document))
                self.assertEqual(raised.exception.code, 'E_GRAPH_FORMAT')

    def test_unsupported_consumer_member_uses_its_defining_file(self):
        sources = {
            'library.garns': 'export world App {} export build Build {create App as app world app\nrecord Row {id:Missing}}',
            'main.garns': 'import "library.garns" as Library create Library.Build as mainBuild',
        }
        with self.assertRaises(ValueError) as raised:
            resolve_application_sources(sources, 'main.garns')
        self.assertEqual(raised.exception.code, 'E_NAME')
        self.assertEqual(raised.exception.origin['file'], 'library.garns')
        self.assertEqual(raised.exception.origin['line'], 2)
