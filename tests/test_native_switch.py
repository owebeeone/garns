"""Exercise the native candidate with language implementations unavailable."""
from copy import deepcopy
from contextlib import redirect_stdout, redirect_stderr
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from garns import _commands, parse_document
from garns import resolved_graph as candidate
from garns import native_parser
from garns._snapshot import snapshots
from garns.backends.postgresql.probe import Column, Table, generate
from garns.resolved_graph import from_graph_json

HERE = Path(__file__).resolve().parent
ROOT = ' create App as app build mainBuild {world app}'
ROWS = ('world App {record R {id:Text active:Boolean rule:id==id} '
        'resource Rows of R {identity(id) supplied unique(id) when row.active rule: row.id==row.id} '
        'view V of R {key(id) select {from Rows as a join Rows as b on a.id==b.id '
        'where a.active show id=a.id,active=b.active}} query q(){select {V}}}')


def analyze(source):
    return snapshots({'entry': parse_document(source, 'entry')}).analyze('entry')


class NativeSwitch(unittest.TestCase):
    def test_forwarded_public_capture_and_conflicts(self):
        for pattern, actual, expected in [('T', 'Integer', []), ('list[T]', 'list[Integer]', ['E_DUPLICATE'])]:
            source = (f'module F[public type T]; specialize[type T] module F[{pattern}] {{}} '
                      f'create F[{actual}] as f')
            result = snapshots({'a': parse_document(source, 'a')}).check()
            self.assertEqual([d['code'] for d in result['diagnostics']], expected)

    def test_dotted_constructor_checks_actual_field_type(self):
        for value, passed in [('1', True), ('"text"', False)]:
            source = ('module M {record Point {x:Integer} record R {point:Point} '
                      'operation P() {effects {new R {point.x=' + value + '}}}}')
            result = snapshots({'a': parse_document(source, 'a')}).check()
            self.assertEqual(result['passed'], passed)

    def test_row_guards_filter_and_keyed_join(self):
        self.assertEqual(analyze(ROWS + ROOT)['exit_code'], 0)
        for before, after in [
            ('when row.active', 'when row.id'), ('rule: row.id==row.id', 'rule: row.missing'),
            ('rule:id==id', 'rule:id==active'), ('where a.active', 'where a.id'),
            ('on a.id==b.id', 'on a.active==b.active'), ('id=a.id', 'id=b.id'),
            ('identity(id)', 'identity(id,active)'), ('join Rows', 'join V'),
            ('as b on', 'as a on'), ('on a.id==b.id', 'on a.id==b.active'),
        ]:
            with self.subTest(after=after):
                report = analyze(ROWS.replace(before, after) + ROOT)
                self.assertTrue(report['diagnostics'])
                self.assertFalse(report['coverage_complete'])
                self.assertFalse(report['renamer_proposals'])

    def test_deployment_references(self):
        source = (ROWS + ' create App as app deployment mainDeployment {world app '
                  'store main=backend("sqlite","1") authority main for app.Rows '
                  'transactions tx.strategy binding api with read,write publication local_atomic}')
        report = analyze(source)
        self.assertEqual(report['exit_code'], 0)
        tx, binding = report['external_bindings']
        self.assertEqual(tx['name'], 'tx.strategy')
        self.assertEqual(binding['capabilities'], ['read', 'write'])
        for invalid in ['authority app', 'authority missing']:
            self.assertTrue(analyze(source.replace('authority main', invalid))['diagnostics'])

    def test_frozen_loaded_import_and_sql(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory).resolve() / 'main.garns'
            paths = [path, path.with_name('schema.garns')]
            docs = {}
            for src in paths:
                text = (HERE / 'data/native_schema' / src.name).read_text()
                src.write_text(text)
                docs[src] = parse_document(text, str(src))
            expected = candidate.resolve_garns(path).to_json()
            original = deepcopy(docs)
            for src in paths:
                src.unlink()
            with patch('garns.native_parser.parse_document', side_effect=AssertionError), \
                    patch('garns._snapshot.load', side_effect=AssertionError):
                self.assertEqual(candidate.from_documents(docs, path).to_json(), expected)
            self.assertEqual(docs, original)
        fixture = HERE / 'data/postgresql_probe'
        live = candidate.resolve_garns(fixture / 'main.garns')
        for graph in (live, from_graph_json(live.to_json())):
            world = graph.world('App')
            resource, = world.resources()
            field, = resource.fields()
            table = Table(resource.identity, 'public', resource.name,
                          (Column(field.identity, field.name, 'numeric', False),), ('Id',))
            self.assertEqual(generate(world, (table,)), (fixture / 'expected.sql').read_text())

    def test_structural_cst_errors(self):
        doc = parse_document('world App {}' + ROOT, 'a')
        for where, key, value in [
            ((), 'schema', 'garns.cst.v2'), ((), 'file', 'b'), ((), 'source_sha256', ''),
            (('root',), 'children', []), (('root',), 'node', 'module_body'),
            (('root', 'children', 0), 'node', 'record_decl'),
            (('root', 'children', 0, 'children', 0), 'text', 'other'),
            (('root', 'span'), 'end', 0), (('root', 'span'), 'line', False),
        ]:
            bad = deepcopy(doc)
            node = bad
            for component in where:
                node = node[component]
            node[key] = value
            with self.subTest(key=key), self.assertRaises(candidate.GraphError):
                candidate.from_documents({'a': bad}, 'a')

    def test_missing_and_stale_binding(self):
        for outcome in [ImportError(), object()]:
            with patch.object(native_parser, '_cached', None), \
                    patch.object(native_parser.importlib, 'import_module',
                                 side_effect=outcome if isinstance(outcome, Exception) else None,
                                 return_value=outcome):
                with self.assertRaisesRegex(native_parser.NativeUnavailable, 'install|rebuild'):
                    parse_document('')

    def test_cli(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory).resolve() / 'main.garns'
            for command, source, status in [
                ('check', 'module M {}', 0), ('analyze', ROWS + ROOT, 0),
                ('analyze', 'world App {}', 1), ('check', 'module M {\n @', 2)
            ]:
                path.write_text(source)
                out, err = io.StringIO(), io.StringIO()
                with redirect_stdout(out), redirect_stderr(err):
                    code = _commands.main([command, str(path), '--json', '--diagnostic-format=jsonl'])
                self.assertEqual(code, status)
                if status == 2:
                    self.assertEqual(json.loads(err.getvalue())['location']['line'], 2)
                else:
                    self.assertEqual(json.loads(out.getvalue())['exit_code'], status)
