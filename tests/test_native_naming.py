"""Application naming consumes native facts and retains the proposal writer contract."""
from pathlib import Path
from unittest.mock import patch
import tempfile
import os
import json
import hashlib
import unittest

from garns.native_services import analyze_documents, check_documents
from garns.parser import make_parser, parse_text, tree_document
from garns.renamers.writer import write_proposals
from garns.renamers.native import portable_selection
from tests import test_renamer_mapping as _legacy_mapping
from tests import test_renamer_cli as _legacy_cli

SOURCE = '''module Data[type Id] {
    public record Row {id:Id value:Text}
    public resource Rows of Row {identity(id) supplied}
}
world App {public create Data[Text] as left public create Data[Integer] as right}
deployment mainDeployment {create App as application world application
store main=backend("postgresql","18")
import "names.garns" as Mapping select {Names}}
'''
INITIAL = 'export renamer Names {proposal "names.proposed.garns"}'


class NativeNamingTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def report(self, source=SOURCE, names=INITIAL, directory='/virtual'):
        docs = {}
        for name, text in [('main.garns', source), ('names.garns', names)]:
            path = Path(directory) / name
            docs[path] = tree_document(parse_text(text, self.parser), text, str(path))
        return analyze_documents(docs, Path(directory) / 'main.garns')

    def accepted(self, source=SOURCE):
        report = self.report(source)
        self.assertEqual({d['code'] for d in report['diagnostics']}, {'E_RENAMER_INCOMPLETE'}, report)
        return report['renamer_proposals'][0]['text'].replace('state proposed', 'state accepted', 1).replace('state unmapped', 'state resolved')

    def test_native_inventory_generates_actual_read_only_proposals(self):
        report = self.report()
        proposal = report['renamer_proposals'][0]
        self.assertEqual(len(proposal['entries']), 6)
        self.assertEqual(len({e['object'] for e in proposal['entries']}), 6)
        self.assertEqual(report['coverage_status'], 'checked')
        self.assertFalse(proposal['naming_valid'])
        self.assertFalse(proposal['baseline_verified'])
        parse_text(proposal['text'], self.parser)
        names = self.accepted()
        accepted = self.report(names=names)
        self.assertTrue(accepted['complete'], accepted)
        self.assertTrue(accepted['renamer_proposals'][0]['naming_valid'])
        self.assertTrue(accepted['renamer_proposals'][0]['previous_model'].startswith('sha256:'))

    def test_broken_paths_properties_and_collisions_are_positioned(self):
        names = self.accepted()
        for source, modified, code in [
            (SOURCE.replace(' as left', ' as renamed'), names, 'E_RENAMER_PATH'),
            (SOURCE, names.replace('relation.table_name', 'arbitrary.property'), 'E_RENAMER_PROPERTY'),
            (SOURCE, names.replace('application_right_rows', 'application_left_rows'), 'E_RENAMER_COLLISION'),
            (SOURCE, names.replace('mapping version 1', 'mapping version 2'), 'E_RENAMER_FORMAT'),
            (SOURCE, names.replace('mode bootstrap', 'mode continuation'), 'E_RENAMER_BASELINE'),
        ]:
            with self.subTest(code=code):
                report = self.report(source, modified)
                diagnostics = [d for d in report['diagnostics'] if d['code'] == code]
                self.assertTrue(diagnostics, report)
                self.assertTrue(all(d['file'] == '/virtual/names.garns' and d['line'] >= 1 for d in diagnostics))
                self.assertEqual(report['coverage_status'], 'checked')

    def test_aliases_and_backend_collision_domains(self):
        source = SOURCE.replace('public create Data[Integer] as right', 'public alias left as right')
        report = self.report(source)
        self.assertEqual(len(report['renamer_proposals'][0]['entries']), 3, report)
        self.assertTrue(self.report(source, self.accepted(source).replace('.left.', '.right.'))['complete'])
        sqlite = SOURCE.replace('"postgresql","18"', '"sqlite","3.46"')
        names = self.accepted(sqlite).replace('application_left_rows', 'Company').replace('application_right_rows', 'company')
        self.assertIn('E_RENAMER_COLLISION', {d['code'] for d in self.report(sqlite, names)['diagnostics']})

    def test_namespace_only_import_and_explicit_write_no_clobber(self):
        self.assertEqual(self.report(SOURCE.replace(' select {Names}', ''))['renamer_proposals'], [])
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'names.garns'
            path.write_text(INITIAL)
            report = self.report(directory=directory)
            output = Path(directory) / 'names.proposed.garns'
            self.assertFalse(output.exists())
            write_proposals(report['renamer_proposals'], [path])
            self.assertTrue(output.exists())
            with self.assertRaises(ValueError):
                write_proposals(report['renamer_proposals'], [path])
            self.assertEqual(path.read_text(), INITIAL)

    def test_full_check_selects_nonconventional_concrete_deployment(self):
        source = ('world App {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}} '
                  'deployment Configuration {create App as application world application '
                  'store main=backend("postgresql","18") import "names.garns" as M select {Names}}')
        def check(names):
            docs = {}
            for name, text in [('main.garns', source), ('names.garns', names)]:
                path = Path('/virtual') / name
                docs[path] = tree_document(parse_text(text, self.parser), text, str(path))
            return check_documents(docs)
        first = check(INITIAL)
        self.assertEqual({d['code'] for d in first['diagnostics']}, {'E_RENAMER_INCOMPLETE'}, first)
        accepted = first['renamer_proposals'][0]['text'].replace('state proposed', 'state accepted', 1).replace('state unmapped', 'state resolved')
        self.assertTrue(check(accepted)['complete'])


# Reuse the established synthetic mapping contract against the independent
# native route, including inherited configuration, synthetic keys and writes.

class NativeRenamerMappingContractTests(_legacy_mapping.RenamerMappingTests):
    def analyze(self, source=_legacy_mapping.SOURCE, names=_legacy_mapping.INITIAL,
                directory='/virtual'):
        docs = {}
        for name, text in [('main.garns', source), ('names.garns', names)]:
            path = Path(directory) / name
            docs[path] = tree_document(parse_text(text, self.parser), text, str(path))
        return analyze_documents(docs, Path(directory) / 'main.garns')

    def test_normalized_mapping_policy_matches_reference(self):
        names = self.accepted()
        for source, mapping in [
            (_legacy_mapping.SOURCE, _legacy_mapping.INITIAL),
            (_legacy_mapping.SOURCE, names),
            (_legacy_mapping.SOURCE.replace(' as left', ' as renamed'), names),
            (_legacy_mapping.SOURCE, names.replace('relation.table_name', 'arbitrary.property')),
            (_legacy_mapping.SOURCE, names.replace('application_right_rows', 'application_left_rows')),
        ]:
            with self.subTest(mapping=mapping[:60]):
                native = self.analyze(source, mapping)
                reference = _legacy_mapping.RenamerMappingTests.analyze(self, source, mapping)
                self.assertEqual(self.codes(native), self.codes(reference))
                if native['renamer_proposals']:
                    actual, expected = native['renamer_proposals'][0], reference['renamer_proposals'][0]
                    for flag in ('target', 'backend', 'backend_version', 'naming_valid',
                                 'baseline_verified', 'lowering_verified', 'writable'):
                        self.assertEqual(actual[flag], expected[flag])
                    def entries(proposal):
                        return [{key: entry[key] for key in ('path', 'state', 'property', 'value')}
                                for entry in proposal['entries']]
                    self.assertEqual(entries(actual), entries(expected))

    def test_reference_hashes_and_existing_accepted_baseline_migrate_exactly(self):
        reference = _legacy_mapping.RenamerMappingTests.analyze(self)
        native = self.analyze()
        self.assertEqual(native['renamer_proposals'][0]['text'], reference['renamer_proposals'][0]['text'])
        accepted = reference['renamer_proposals'][0]['text'].replace(
            'state proposed', 'state accepted', 1).replace('state unmapped', 'state resolved')
        migrated = self.analyze(names=accepted)
        expected = _legacy_mapping.RenamerMappingTests.analyze(self, names=accepted)
        self.assertTrue(migrated['complete'], migrated)
        self.assertEqual(migrated['renamer_proposals'][0], expected['renamer_proposals'][0])

    def test_repeated_runs_document_order_and_unrelated_ids_preserve_hash_contract(self):
        def documents(source, reverse=False):
            pairs = [('main.garns', source), ('names.garns', _legacy_mapping.INITIAL),
                     ('unused.garns', 'module Unrelated {record Row {value:Text}}')]
            if reverse:
                pairs.reverse()
            return {Path('/virtual') / name:
                    tree_document(parse_text(text, self.parser), text, '/virtual/' + name)
                    for name, text in pairs}
        first = analyze_documents(documents(_legacy_mapping.SOURCE), Path('/virtual/main.garns'))
        for _ in range(2):
            again = analyze_documents(documents(_legacy_mapping.SOURCE, True), Path('/virtual/main.garns'))
            self.assertEqual(first['renamer_proposals'], again['renamer_proposals'])
        # Adding another selected root changes session allocation/traversal, while
        # the existing source declarations and creation sites retain their offsets.
        extra = _legacy_mapping.SOURCE + '\nworld Extra {} create Extra as extra build mainBuild {world extra}'
        actual = analyze_documents(documents(extra), Path('/virtual/main.garns'))
        expected = _legacy_mapping.RenamerMappingTests.analyze(self, source=extra)
        self.assertEqual(actual['renamer_proposals'][0]['text'], expected['renamer_proposals'][0]['text'])
        self.assertEqual(first['renamer_proposals'][0]['text'], actual['renamer_proposals'][0]['text'])

    def test_structural_hashes_match_for_concrete_alias_inherited_and_shared_storage(self):
        base = _legacy_mapping.SOURCE
        inherited = base.replace('deployment mainDeployment {', 'deployment Base {').replace(
            '    import "names.garns" as Mapping select {Names}\n}',
            '} deployment mainDeployment extends Base {import "names.garns" as Mapping select {Names}}')
        created = base.replace('deployment mainDeployment {', 'deployment Configuration {') + 'create Configuration as mainDeployment'
        alias = base.replace('public create Data[Integer] as right', 'public alias left as right')
        specialized = base.replace('world App {',
            'specialize module Data[Integer] {public record R {id:Integer} public resource Numbers of R {identity(id) supplied}} world App {')
        shared = '''module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
create Data as provider
world App {public shared inherit provider as left public shared inherit provider as right}
deployment mainDeployment {create App as application world application
store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}'''
        for source in (inherited, created, alias, specialized, shared):
            with self.subTest(source=source[-100:]):
                native = self.analyze(source)
                reference = _legacy_mapping.RenamerMappingTests.analyze(self, source)
                self.assertEqual(self.codes(native), self.codes(reference))
                self.assertEqual(native['renamer_proposals'][0]['text'], reference['renamer_proposals'][0]['text'])

    def test_supplied_component_provenance_matches_reference_model(self):
        source = '''module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
create Data as data
world App[public component D] {}
deployment mainDeployment {create App[data] as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}'''
        native = self.analyze(source)
        reference = _legacy_mapping.RenamerMappingTests.analyze(self, source)
        self.assertEqual(self.codes(native), self.codes(reference))
        self.assertEqual(native['renamer_proposals'][0], reference['renamer_proposals'][0])

    def test_forwarded_supplied_component_origin_chain_matches_model(self):
        source = '''module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
create Data as data
module Reader[public component C] {}
world App[component D] {public create Reader[D] as consumer}
deployment mainDeployment {create App[data] as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}'''
        native = self.analyze(source)
        reference = _legacy_mapping.RenamerMappingTests.analyze(self, source)
        self.assertEqual(native['renamer_proposals'][0], reference['renamer_proposals'][0])

    def test_generic_row_field_bindings_keep_concrete_relation_owner(self):
        source = '''module Data {public record Row[type T] {id:T} public resource Rows of Row[Text] {identity(id) supplied}}
world App {public create Data as data}
deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}'''
        native = self.analyze(source)
        reference = _legacy_mapping.RenamerMappingTests.analyze(self, source)
        self.assertEqual(native['renamer_proposals'][0], reference['renamer_proposals'][0])

    def test_constant_actuals_use_structural_value_identity_in_fingerprints(self):
        source = '''module Data[value N:Integer] {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
world App {public create Data[10] as left public create Data[-1] as right}
deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}'''
        native = self.analyze(source)
        reference = _legacy_mapping.RenamerMappingTests.analyze(self, source)
        self.assertEqual(native['renamer_proposals'][0], reference['renamer_proposals'][0])

    def test_inherited_store_names_resolve_on_concrete_consumer(self):
        source = _legacy_mapping.SOURCE.replace('deployment mainDeployment {', 'deployment Base {').replace(
            '    import "names.garns" as Mapping select {Names}\n}',
            '} deployment mainDeployment extends Base {store main=backend("sqlite","3") '
            'import "names.garns" as Mapping select {Names}}')
        native = self.analyze(source)
        reference = _legacy_mapping.RenamerMappingTests.analyze(self, source)
        self.assertEqual(native['renamer_proposals'], reference['renamer_proposals'])

    def test_inherited_consumer_renamer_is_not_implicitly_selected(self):
        source = _legacy_mapping.SOURCE.replace('deployment mainDeployment {', 'deployment Base {').replace(
            '    import "names.garns" as Mapping select {Names}\n}',
            '    import "names.garns" as Mapping select {Names}\n} '
            'deployment mainDeployment extends Base {import "names.garns" as More select {Other}}')
        names = _legacy_mapping.INITIAL + '\nexport renamer Other {proposal "other.proposed.garns"}'
        native = self.analyze(source, names)
        reference = _legacy_mapping.RenamerMappingTests.analyze(self, source, names)
        self.assertEqual(self.codes(native), self.codes(reference))
        self.assertEqual(native['renamer_proposals'], reference['renamer_proposals'])

    def _compare_production_path_snapshots(self, symlink):
        from garns.analyzer import analyze as production_analyze
        with tempfile.TemporaryDirectory() as temporary:
            real = Path(temporary) / 'real'
            real.mkdir()
            directory = real
            if symlink:
                directory = Path(temporary) / 'alias'
                try:
                    directory.symlink_to(real, target_is_directory=True)
                except OSError as error:
                    if getattr(error, 'winerror', None) == 1314:
                        self.skipTest('symbolic-link creation requires a Windows privilege')
                    raise
            paths = [Path(os.path.relpath(directory / name))
                     for name in ('main.garns', 'names.garns')]
            for name in ('main.garns', 'names.garns'):
                (real / name).write_text('invalid physical source after snapshot')
            def documents(names):
                return {path: tree_document(parse_text(text, self.parser), text, str(path))
                        for path, text in zip(paths, (_legacy_mapping.SOURCE, names))}
            initial = documents(_legacy_mapping.INITIAL)
            reference = _legacy_mapping.analyze(initial, paths[0])
            with patch('garns.analyzer._analyze_snapshot', analyze_documents):
                actual = production_analyze(initial, paths[0])
            self.assertTrue(actual['native_naming_inputs'])
            self.assertEqual(actual['renamer_proposals'], reference['renamer_proposals'])
            self.assertTrue(all(document['file'] == str(path)
                                for path, document in initial.items()))
            accepted = reference['renamer_proposals'][0]['text'].replace(
                'state proposed', 'state accepted', 1).replace('state unmapped', 'state resolved')
            snapshots = documents(accepted)
            expected = _legacy_mapping.analyze(snapshots, paths[0])
            with patch('garns.analyzer._analyze_snapshot', analyze_documents):
                migrated = production_analyze(snapshots, paths[0])
            self.assertTrue(migrated['complete'], migrated)
            self.assertEqual(migrated['renamer_proposals'], expected['renamer_proposals'])
            self.assertTrue(all((real / name).read_text() == 'invalid physical source after snapshot'
                                for name in ('main.garns', 'names.garns')))

    def test_relative_production_snapshots_preserve_legacy_naming_fingerprints(self):
        self._compare_production_path_snapshots(False)

    def test_symlink_production_snapshots_preserve_legacy_naming_fingerprints(self):
        self._compare_production_path_snapshots(True)

    def test_nested_actual_fact_dag_has_linear_storage_and_hash_work(self):
        for depth in (3, 6, 9, 18):
            with self.subTest(depth=depth):
                actual = 'Text'
                for _ in range(depth):
                    actual = 'Shape.Box[' + actual + ']'
                source = ('module Shape {public record Box[type U] {value:U}} '
                          'module Data[type T] {public record Row {id:Text value:T} '
                          'public resource Rows of Row {identity(id) supplied}} '
                          'world App {public create Data[' + actual + '] as data} '
                          'deployment mainDeployment {create App as application world application '
                          'store main=backend("postgresql","18") '
                          'import "names.garns" as Mapping select {Names}}')
                docs = {}
                for name, text in [('main.garns', source), ('names.garns', _legacy_mapping.INITIAL)]:
                    path = Path('/virtual') / name
                    docs[path] = tree_document(parse_text(text, self.parser), text, str(path))
                with patch('garns.renamers.native.hashlib.sha256', wraps=hashlib.sha256) as hashes:
                    native = analyze_documents(docs, Path('/virtual/main.garns'))
                    hash_work = hashes.call_count
                context = native['native_naming_inputs'][0]
                facts = context['portable_facts']
                edges = sum(len(fact.get('arguments', [])) + len(fact.get('bindings', {})) +
                            bool(fact.get('role_owner')) for fact in facts.values())
                self.assertLessEqual(len(facts), depth + 12)
                self.assertLessEqual(edges, 4 * depth + 16)
                self.assertLessEqual(len(json.dumps(context)), 2048 * (len(facts) + edges))
                self.assertLessEqual(hash_work, len(facts) + len(context['objects']) + 16)
                reference = _legacy_mapping.RenamerMappingTests.analyze(self, source)
                self.assertEqual(native['renamer_proposals'], reference['renamer_proposals'])
                self.assertNotIn('naming-fact-', json.dumps(native['renamer_proposals']))

    def test_recursive_fact_stub_is_local_to_the_active_hash_path(self):
        from types import SimpleNamespace
        from garns.frontend.model import Ref, Symbol, Scope
        from garns.frontend.collection_types import selected
        scope = Scope(None)
        a = Ref(Symbol('A', 'module', {'span': {'start': 0}}, Path('/virtual/cycle.garns'), scope))
        b = Ref(Symbol('B', 'module', {'span': {'start': 1}}, Path('/virtual/cycle.garns'), scope))
        a.args, b.args = (b,), (a,)
        def fact(ref, child):
            return dict(declaration=ref.symbol.uid, instance=[], surface=False,
                        name=ref.symbol.name, kind='module', arguments=[child],
                        bindings={}, role_owner=None, provenance=[])
        facts = {'a': fact(a, 'b'), 'b': fact(b, 'a')}
        memo, references = {}, {}
        for key, ref in [('a', a), ('b', b), ('a', a)]:
            actual = portable_selection(key, references, facts, memo)
            expected = selected(SimpleNamespace(relation_references={}), ref)
            self.assertEqual(actual, expected)
            self.assertNotIn('a', memo)
            self.assertNotIn('b', memo)

    def test_variadic_actual_without_v1_identity_is_a_positioned_unsupported_contract(self):
        source = _legacy_mapping.SOURCE.replace('module Data[type Id]',
                    'module Data[type Id, ...Rest]').replace('Data[Text]', 'Data[Text, Boolean]')
        report = self.analyze(source)
        diagnostics = [d for d in report['diagnostics'] if d['code'] == 'E_RENAMER_UNSUPPORTED']
        self.assertTrue(diagnostics, report)
        self.assertTrue(all(d['file'] == '/virtual/names.garns' and d['line'] >= 1
                            for d in diagnostics))
        self.assertFalse(report['complete'])
        self.assertEqual(report['renamer_proposals'], [])
        self.assertEqual(report['coverage_status'], 'checked')
        legacy = _legacy_mapping.RenamerMappingTests.analyze(self, source)
        self.assertIn('E_UNSUPPORTED_REFERENCE_CONTEXT', self.codes(legacy))


class NativeRenamerCLIContractTests(_legacy_cli.RenamerCLITests):
    def test_read_only_default_explicit_write_and_no_clobber(self):
        # Exercise the CLI's existing load/render/write seam with actual native
        # report production; production cutover remains a separate owner step.
        with patch('garns.analyzer.analyze', analyze_documents):
            super().test_read_only_default_explicit_write_and_no_clobber()
