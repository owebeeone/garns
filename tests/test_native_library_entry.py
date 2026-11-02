"""Root discovery and semantic outcomes stay in the actual native session."""
import json
from pathlib import Path
import subprocess
import sys
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from garns.resolved_graph import from_graph_json, resolve_library_sources
from garns.resolved_graph.native import NativeGraphUnavailable


class NativeLibraryEntryTests(unittest.TestCase):
    def test_inventory_and_round_trip_preserve_authored_roots_and_shared_type(self):
        source = 'module Data {public record Row {id:Integer;other:Integer} public alias T=Integer}'
        live = resolve_library_sources({'main.garns': source})
        restored = from_graph_json(live.to_json())
        for graph in (live, restored):
            roots = {root.selector: root.declaration for root in graph.roots()}
            self.assertEqual(tuple(roots), (('Data',), ('Data', 'Row'), ('Data', 'T')))
            row = roots[('Data', 'Row')]
            first, second = row.fields()
            self.assertEqual(first.declared_type.identity, second.declared_type.identity)
            self.assertEqual(first.declared_type.identity, roots[('Data', 'T')].alias_target.identity)
            self.assertEqual(roots[('Data',)].kind, 'module')

    def test_contextual_modules_cannot_be_imported_as_plain_roots(self):
        fixture = Path(__file__).resolve().parents[1] / 'native/resolver/tests/data/templates/defaults.resolved.garns.json'
        original = json.loads(fixture.read_text())
        for bindings_only in (False, True):
            with self.subTest(bindings_only=bindings_only):
                document = json.loads(json.dumps(original))
                node_id, module = next((key, node) for key, node in document['nodes'].items()
                                       if node.get('kind') == 'module' and node.get('name') == 'Pair'
                                       and document['nodes'][node['arguments']['ref']]['length'] != '0')
                if bindings_only:
                    empty = next(key for key, node in document['nodes'].items()
                                 if node.get('tag') == 'sequence' and node['length'] == '0')
                    module['arguments'] = {'ref': empty}
                root = document['roots'][0]
                root['node'] = {'ref': node_id}
                root['selector'] = ['Pair']
                with self.assertRaises(ValueError) as raised:
                    from_graph_json(json.dumps(document))
                self.assertEqual(raised.exception.code, 'E_GRAPH_FORMAT')

    def test_record_alias_coverage_is_independent_of_declaration_order(self):
        for members in ('record Row {id:Integer} alias A=Row;',
                        'alias A=Row;record Row {id:Integer}'):
            with self.subTest(members=members), self.assertRaises(ValueError) as raised:
                resolve_library_sources({'main.garns': 'module Data {' + members + 'alias Good=Text}'})
            self.assertEqual(raised.exception.code, 'E_GRAPH_UNSUPPORTED')

    def test_unused_failure_survives_native_discovery(self):
        graph = resolve_library_sources({'main.garns': 'module Data {public alias Good=Integer;private alias Bad=Missing}'})
        self.assertEqual(graph.state, 'failed')
        failed = [root for root in graph.roots() if root.state == 'failed']
        self.assertEqual(len(failed), 1)
        self.assertEqual(failed[0].selector, ('Data', 'Bad'))
        self.assertEqual(failed[0].diagnostics[0]['code'], 'E_NAME')
        self.assertEqual(failed[0].diagnostics[0]['origin']['file'], 'main.garns')

    def test_unsupported_roots_raise_without_python_fallback(self):
        for source in ['world App {}', 'build mainBuild {}', 'module Open[type T] {}', '']:
            with self.subTest(source=source), self.assertRaises(ValueError) as raised:
                resolve_library_sources({'main.garns': source})
            self.assertEqual(raised.exception.code, 'E_GRAPH_UNSUPPORTED')

    def test_feature_absence_is_explicit_and_does_not_break_existing_graph_api(self):
        with patch('garns.resolved_graph.native._bindings', return_value=SimpleNamespace()):
            with self.assertRaisesRegex(NativeGraphUnavailable, 'root discovery'):
                resolve_library_sources({'main.garns': 'module Data {}'})

    def test_native_entry_never_imports_the_python_semantic_frontend(self):
        code = '''
import importlib.abc
import json
import sys
class BlockFrontend(importlib.abc.MetaPathFinder):
    def find_spec(self, fullname, path=None, target=None):
        if fullname == 'garns.frontend' or fullname.startswith('garns.frontend.'):
            raise AssertionError('production native entry imported Python semantics')
sys.meta_path.insert(0, BlockFrontend())
from garns.resolved_graph import resolve_library_sources
graph = resolve_library_sources({'main.garns': 'module Data {public record Row {id:Integer}}'})
print(json.dumps([list(root.selector) for root in graph.roots()]))
'''
        result = subprocess.run([sys.executable, '-c', code], check=True, capture_output=True, text=True)
        self.assertEqual(json.loads(result.stdout), [['Data'], ['Data', 'Row']])
