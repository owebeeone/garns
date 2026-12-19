"""Run the schema consumer in a fresh interpreter without the Python language stack."""
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


class NativeSchemaSlice(unittest.TestCase):
    def test_isolated_consumer(self):
        subprocess.run([sys.executable, '-B', str(Path(__file__).resolve())],
                       cwd=Path(__file__).resolve().parents[1], check=True)


EXPECTED = {
    'world': ['store', 'Store'],
    'settings': [{'name': 'Prefix', 'value': 'eu'}, {'name': 'Capacity', 'value': 50},
                 {'name': 'MinimumCapacity', 'value': 1}],
    'resources': [
        {'path': ['store', 'Cities'], 'record': ['store', 'City'], 'identity': [['id']],
         'fields': [{'name': 'id', 'type': ['Integer']}, {'name': 'name', 'type': ['Text']}]},
        {'path': ['store', 'Offices'], 'record': ['store', 'Office'], 'identity': [['number']],
         'fields': [{'name': 'number', 'type': ['Integer']}, {'name': 'city', 'type': ['store', 'City']}]},
    ],
}


def isolated():
    sys.path.insert(0, str(Path.cwd()))

    class BlockLanguage:
        def find_spec(self, fullname, path=None, target=None):
            if fullname.startswith(('garns.frontend', 'garns.parser', 'garns.native_parser',
                                    'garns.cst', 'garns.values.evaluator', 'garns.values.types',
                                    'garns.resolved_graph.adapter', 'lark')):
                raise AssertionError(fullname)

    sys.meta_path.insert(0, BlockLanguage())
    import _garns_native as extension
    from garns.resolved_graph import native
    from garns.resolved_graph.configuration import write_application, write_configuration

    check = unittest.TestCase()
    fixture = Path(__file__).parent / 'data/native_schema'
    sources = {name: (fixture / name).read_text() for name in ('main.garns', 'schema.garns')}
    entry = 'main.garns'

    def inspect(graph, expected):
        check.assertEqual(graph.state, 'complete')
        check.assertFalse(graph.diagnostics)
        world, = graph.worlds()
        cities, offices = world.resources()
        check.assertNotEqual(cities.row_type.identity, offices.row_type.identity)
        check.assertEqual(offices.fields()[1].declared_type.identity, cities.row_type.identity)
        check.assertEqual(cities.fields()[0].declared_type.identity,
                          offices.fields()[0].declared_type.identity)
        check.assertEqual(offices.fields()[1].origin['file'], 'schema.garns')
        out = io.StringIO()
        write_configuration(graph, out)
        check.assertEqual(json.loads(out.getvalue()), expected)

    def compare(live, expected):
        inspect(live, expected)
        restored = native.from_graph_json(live.to_json())
        inspect(restored, expected)
        check.assertNotEqual(live.worlds()[0].identity, restored.worlds()[0].identity)

    def failure(action, expected):
        with check.assertRaises(ValueError) as caught:
            action()
        error = caught.exception
        origin = error.origin
        check.assertEqual((error.code, origin['file'], origin['line'], origin['column'],
                           origin['end_line'], origin['end_column']), expected)
        check.assertEqual([d['code'] for d in error.diagnostics], [error.code])

    variants = [
        (entry, '', '', None),
        ('schema.garns', 'city: City', 'city: Missing', ('E_NAME', 'schema.garns', 3, 50, 3, 57)),
        (entry, 'Label["eu"]', 'Label["eu"],Label["us"]', ('E_NO_SPECIALIZATION', entry, 15, 27, 15, 28)),
        (entry, 'Limit[50, 1]', 'Limit[50, 51]', ('E_TEMPLATE_REQUIREMENT', entry, 14, 20, 14, 21)),
    ]
    for file, old, new, error in variants:
        files = dict(sources)
        files[file] = files[file].replace(old, new)
        if error:
            failure(lambda: native.resolve_application_sources(files, entry), error)
        else:
            compare(native.resolve_application_sources(files, entry), EXPECTED)
        with tempfile.TemporaryDirectory() as folder:
            paths = [Path(folder) / name for name in files]
            for path in paths:
                path.write_text(files[path.name])
            snapshot = native.parse_application_documents({p.name: p.read_text() for p in paths})
        files.clear()
        trap = AssertionError('source access or reparse')
        with (patch.object(Path, 'open', side_effect=trap), patch('builtins.open', side_effect=trap),
              patch.object(extension, 'resolve_application_sources', side_effect=trap),
              patch.object(extension, 'parse_application_documents', side_effect=trap),
              patch.dict(os.environ, GARNS_TEST_NO_PARSE='1')):
            output = io.StringIO()
            if error:
                failure(lambda: write_application(snapshot, entry, output), error)
                failure(lambda: snapshot.resolve(entry), error)
                check.assertEqual(output.getvalue(), '')
            else:
                compare(snapshot.resolve(entry), EXPECTED)
                write_application(snapshot, entry, output)
                check.assertEqual(json.loads(output.getvalue()), EXPECTED)

    changed = sources[entry].replace('"eu"', '"west"').replace('Limit[50, 1]', 'Limit[7, 7]')
    compare(native.resolve_application_sources({**sources, entry: changed}, entry),
            {**EXPECTED, 'settings': [{'name': 'Prefix', 'value': 'west'},
                                      {'name': 'Capacity', 'value': 7},
                                      {'name': 'MinimumCapacity', 'value': 7}]})
    with check.assertRaises(ValueError) as invalid:
        native.parse_application_documents({entry: 'world {'})
    check.assertEqual(invalid.exception.code, 'E_PARSE')


if __name__ == '__main__':
    isolated()
