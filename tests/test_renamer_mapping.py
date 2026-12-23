"""Concrete mapping validation and review-only proposal generation."""
from pathlib import Path
import tempfile
import unittest

from garns._snapshot import snapshots
from garns import parse_document
from garns.renamers.writer import write_proposals


SOURCE = '\nmodule Data[type Id] {\n    public record Row { id: Id value: Text }\n    public resource Rows of Row { identity(id) supplied }\n}\nworld App {\n    public create Data[Text] as left\n    public create Data[Integer] as right\n}\ndeployment mainDeployment {\n    create App as application\n    world application\n    store main = backend("postgresql", "18")\n    import "names.garns" as Mapping select {Names}\n}\n'
INITIAL = 'export renamer Names { proposal "names.proposed.garns" }'


def mapping_documents(source, names, directory):
    docs = {}
    for name, text in [('main.garns', source), ('names.garns', names)]:
        path = Path(directory)/name
        docs[path] = parse_document(text, str(path))
    return docs


class RenamerMappingTests(unittest.TestCase):
    def analyze(self, source=SOURCE, names=INITIAL, directory='/virtual'):
        docs = mapping_documents(source, names, directory)
        return snapshots(docs).analyze(str(Path(directory)/'main.garns'))

    def codes(self, report):
        return {d['code'] for d in report['diagnostics']}

    def accepted(self, source=SOURCE):
        report = self.analyze(source)
        self.assertEqual(self.codes(report), {'E_RENAMER_INCOMPLETE'}, report['diagnostics'])
        return report['renamer_proposals'][0]['text'].replace(
            'state proposed', 'state accepted', 1).replace('state unmapped', 'state resolved')

    def proposal(self, report):
        self.assertTrue(report['renamer_proposals'], report['diagnostics'])
        return report['renamer_proposals'][0]

    def test_minimal_proposer_discovers_concrete_relations_and_fields(self):
        report = self.analyze()
        proposal = self.proposal(report)
        self.assertEqual(len(proposal['entries']), 6)
        self.assertEqual({e['state'] for e in proposal['entries']}, {'unmapped'})
        self.assertEqual(len({e['object'] for e in proposal['entries']}), 6)
        self.assertFalse(proposal['baseline_verified'])
        self.assertFalse(proposal['lowering_verified'])
        self.assertFalse(proposal['naming_valid'])
        parse_document(proposal['text'])

    def test_accepted_complete_mapping_preserves_names_and_anchors(self):
        names = self.accepted()
        report = self.analyze(names=names)
        self.assertTrue(report['complete'], report['diagnostics'])
        proposal = self.proposal(report)
        self.assertTrue(proposal['naming_valid'])
        self.assertEqual({e['state'] for e in proposal['entries']}, {'resolved'})
        self.assertIn('state proposed', proposal['text'])

    def test_broken_paths_retained_beside_new_unmapped_paths(self):
        names = self.accepted()
        source = SOURCE.replace(' as left', ' as renamed')
        report = self.analyze(source, names)
        self.assertIn('E_RENAMER_PATH', self.codes(report))
        proposal = self.proposal(report)
        old = [e for e in proposal['entries'] if '.left.' in e['path']]
        new = [e for e in proposal['entries'] if '.renamed.' in e['path']]
        self.assertEqual(len(old), 3)
        self.assertEqual(len(new), 3)
        self.assertEqual({e['state'] for e in old}, {'unresolved'})
        self.assertEqual({e['state'] for e in new}, {'unmapped'})
        for entry in old:
            self.assertIn(entry['object'], names)
            self.assertIn('"'+entry['value']+'"', names)
        self.assertTrue(proposal['writable'])
        parse_document(proposal['text'])
        self.assertTrue(all(d['file'] == str(Path('/virtual/names.garns').resolve()) and d['line'] > 1
                            for d in report['diagnostics'] if d['code'] == 'E_RENAMER_PATH'))

    def test_separate_template_instances_keep_distinct_relations_and_fields(self):
        proposal = self.proposal(self.analyze())
        for suffix in ('.Rows', '.Rows.id', '.Rows.value'):
            left = next(e for e in proposal['entries'] if '.left.' in e['path'] and
                        e['path'].endswith(suffix))
            right = next(e for e in proposal['entries'] if '.right.' in e['path'] and
                         e['path'].endswith(suffix))
            self.assertNotEqual(left['object'], right['object'])
            self.assertNotEqual(left['selection']['reference_id'],
                                right['selection']['reference_id'])
        names = self.accepted()
        entries = proposal['entries']
        left = next(e for e in entries if e['path'].endswith('.left.Rows'))
        right = next(e for e in entries if e['path'].endswith('.right.Rows'))
        report = self.analyze(names=names.replace(right['object'], left['object']))
        self.assertIn('E_RENAMER_IDENTITY', self.codes(report))
        self.assertFalse(self.proposal(report)['writable'])

    def test_identical_arguments_do_not_merge_separate_creations(self):
        source = SOURCE.replace('Data[Integer]', 'Data[Text]')
        entries = self.proposal(self.analyze(source))['entries']
        self.assertEqual(len(entries), 6)
        self.assertEqual(len({e['object'] for e in entries}), 6)

    def test_only_unselected_template_definitions_are_ignored(self):
        source = SOURCE.replace('world App {', 'module Unused[type T] {resource Ghost of T { identity(id) supplied }} world App {')
        proposal = self.proposal(self.analyze(source))
        self.assertEqual(len(proposal['entries']), 6)
        self.assertNotIn('Ghost', proposal['text'])

    def test_aliases_do_not_allocate_duplicate_objects(self):
        source = SOURCE.replace('public create Data[Integer] as right',
                                'public alias left as right')
        report = self.analyze(source)
        proposal = self.proposal(report)
        self.assertEqual(len(proposal['entries']), 3)
        names = self.accepted(source)
        # Mapping one of the alternate full paths still covers the same instance.
        report = self.analyze(source, names.replace('.left.', '.right.'))
        self.assertTrue(report['complete'], report['diagnostics'])
        duplicate = names[names.index('    rename '):names.index('    rename ', names.index('    rename ')+1)]
        report = self.analyze(source, names[:-2]+duplicate.replace('.left.', '.right.')+'}\n')
        self.assertIn('E_RENAMER_DUPLICATE', self.codes(report))

    def test_column_collision_scoped_to_relation_but_table_collision_is_global(self):
        names = self.accepted()
        self.assertTrue(self.analyze(names=names)['complete'])  # Both id columns named id.
        names = names.replace('application_right_rows', 'application_left_rows')
        report = self.analyze(names=names)
        self.assertIn('E_RENAMER_COLLISION', self.codes(report))

    def test_backend_owned_properties_and_names_are_validated(self):
        names = self.accepted()
        for changed, code in [
            (names.replace('relation.table_name', 'field.column_name'), 'E_RENAMER_PROPERTY'),
            (names.replace('"application_left_rows"', '"'+('x'*64)+'"'), 'E_RENAMER_PROPERTY'),
            (names.replace('backend postgresql', 'backend sqlite'), 'E_RENAMER_BACKEND'),
            (names.replace('target mainDeployment', 'target Other'), 'E_RENAMER_BACKEND'),
            (names.replace('mapping version 1', 'mapping version 2'), 'E_RENAMER_FORMAT'),
            (names.replace('mode bootstrap', 'mode continuation'), 'E_RENAMER_BASELINE')]:
            with self.subTest(code=code):
                report = self.analyze(names=changed)
                self.assertIn(code, self.codes(report))
                self.assertTrue(not report['renamer_proposals'] or
                                not report['renamer_proposals'][0]['writable'])

    def test_sqlite_and_mongo_use_separate_contracts(self):
        pg = self.accepted()
        for backend, role in [('sqlite', 'field.column_name'), ('mongodb', 'field.document_name')]:
            source = SOURCE.replace('backend("postgresql", "18")', f'backend("{backend}", "test")')
            report = self.analyze(source)
            proposal = self.proposal(report)
            self.assertEqual(proposal['backend'], backend)
            self.assertIn(role, proposal['text'])
            self.assertIn('E_RENAMER_BACKEND', self.codes(self.analyze(source, pg)))

    def test_initial_proposal_output_is_explicit_and_never_overwrites_input(self):
        with tempfile.TemporaryDirectory() as directory:
            directory = Path(directory)
            config = directory/'names.garns'
            config.write_text(INITIAL)
            report = self.analyze(directory=directory)
            output = directory/'names.proposed.garns'
            self.assertFalse(output.exists())
            write_proposals(report['renamer_proposals'], [config])
            self.assertEqual(config.read_text(), INITIAL)
            self.assertEqual(output.read_text(), self.proposal(report)['text'])
            with self.assertRaises(ValueError):
                write_proposals(report['renamer_proposals'], [config])
            bad = self.analyze(names=INITIAL.replace('names.proposed.garns', 'names.garns'),
                               directory=directory)
            self.assertIn('E_RENAMER_OUTPUT', self.codes(bad))

    def test_broken_table_name_is_reserved_while_proposing_a_replacement(self):
        names = self.accepted().replace('"application_left_rows"', '"application_renamed_rows"')
        report = self.analyze(SOURCE.replace(' as left', ' as renamed'), names)
        entries = self.proposal(report)['entries']
        old = next(e for e in entries if e['path'].endswith('.left.Rows'))
        new = next(e for e in entries if e['path'].endswith('.renamed.Rows'))
        self.assertEqual(old['value'], 'application_renamed_rows')
        self.assertNotEqual(new['value'], old['value'])

    def test_unknown_properties_on_broken_paths_are_not_silently_carried_forward(self):
        names = self.accepted().replace('relation.table_name', 'arbitrary.property')
        report = self.analyze(SOURCE.replace(' as left', ' as renamed'), names)
        self.assertIn('E_RENAMER_PROPERTY', self.codes(report))
        self.assertFalse(self.proposal(report)['writable'])

    def test_same_record_used_by_two_relations_keeps_field_ownership(self):
        source = SOURCE.replace('public resource Rows of Row',
                                'public resource Other of Row { identity(id) supplied } '
                                'public resource Rows of Row')
        entries = self.proposal(self.analyze(source))['entries']
        self.assertEqual(len(entries), 12)
        self.assertEqual(len({e['object'] for e in entries}), 12)
        names = self.accepted(source)
        self.assertTrue(self.analyze(source, names)['complete'])

    def test_only_selected_specializations_contribute_storage(self):
        source = SOURCE.replace('world App {',
            'specialize module Data[Integer] {public record R {id:Integer} public resource Numbers of R {identity(id) supplied}} specialize module Data[Boolean] {public record R {id:Boolean} public resource Never of R {identity(id) supplied}} world App {')
        entries = self.proposal(self.analyze(source))['entries']
        self.assertEqual(len(entries), 5)
        self.assertFalse(any('.Never' in e['path'] for e in entries))
        self.assertTrue(any('.right.Numbers' in e['path'] for e in entries))

    def test_generated_identity_binding_is_specific_to_its_source_target(self):
        first = self.proposal(self.analyze(directory='/virtual/one'))
        second = self.proposal(self.analyze(directory='/virtual/two'))
        self.assertNotEqual(first['entries'][0]['object'], second['entries'][0]['object'])

    def test_resource_owned_fields_and_synthetic_keys_are_included(self):
        source = ('world App {public resource Rows {identity Text}} '
                  'deployment mainDeployment {create App as application world application '
                  'store main=backend("postgresql","18") '
                  'import "names.garns" as Mapping select {Names}}')
        proposal = self.proposal(self.analyze(source))
        self.assertEqual({e['path'] for e in proposal['entries']},
                         {'mainDeployment.application.Rows', 'mainDeployment.application.Rows.key'})

    def test_mapping_introspection_does_not_satisfy_usage_coverage(self):
        mapped = self.analyze()
        self.assertEqual(mapped["coverage_status"], "blocked_by_incomplete_analysis")
        self.assertEqual(mapped["reference_groups"], [])
        mapped = self.analyze(names=self.accepted())
        self.assertEqual(mapped["coverage_status"], "checked")
        self.assertTrue(mapped["reference_groups"])
        plain = self.analyze(SOURCE.replace(' select {Names}', ''))
        self.assertEqual(mapped['reference_groups'], plain['reference_groups'])

    def test_new_fields_require_mappings_in_each_selected_instance(self):
        names = self.accepted()
        report = self.analyze(SOURCE.replace('value: Text', 'value: Text added: Text'), names)
        proposal = self.proposal(report)
        old = [e for e in proposal['entries'] if e['state'] == 'resolved']
        new = [e for e in proposal['entries'] if e['state'] == 'unmapped']
        self.assertEqual(len(old), 6)
        self.assertEqual({e['path'] for e in new},
                         {'mainDeployment.application.left.Rows.added',
                          'mainDeployment.application.right.Rows.added'})
        self.assertNotEqual(new[0]['object'], new[1]['object'])
        self.assertIn('E_RENAMER_INCOMPLETE', self.codes(report))

    def test_sqlite_case_collisions_follow_backend_rules(self):
        source = SOURCE.replace('"postgresql", "18"', '"sqlite", "3.46"')
        names = self.accepted(source).replace('application_left_rows', 'Company').replace(
            'application_right_rows', 'company')
        report = self.analyze(source, names)
        self.assertIn('E_RENAMER_COLLISION', self.codes(report))

    def test_invalid_output_filename_is_a_positioned_diagnostic(self):
        report = self.analyze(names=INITIAL.replace('names.proposed.garns', r'bad\u0000name'))
        self.assertIn('E_RENAMER_OUTPUT', self.codes(report))
        self.assertFalse(report['renamer_proposals'])

    def test_concrete_deployment_can_inherit_world_and_store_configuration(self):
        source = SOURCE.replace('deployment mainDeployment {', 'deployment Base {').replace(
            '    import "names.garns" as Mapping select {Names}\n}',
            '} deployment mainDeployment extends Base {'
            'import "names.garns" as Mapping select {Names}}')
        report = self.analyze(source)
        proposal = self.proposal(report)
        self.assertEqual(len(proposal['entries']), 6)
        self.assertTrue(all(e['path'].startswith('mainDeployment.application.')
                            for e in proposal['entries']))
        self.assertTrue(self.analyze(source, self.accepted(source))['complete'])

    def test_selected_concrete_deployment_creation_uses_its_entry_name(self):
        source = SOURCE.replace('deployment mainDeployment {', 'deployment Configuration {')
        source += 'create Configuration as mainDeployment'
        proposal = self.proposal(self.analyze(source))
        self.assertEqual(proposal['target'], 'mainDeployment')
        self.assertEqual(len(proposal['entries']), 6)
        self.assertTrue(all(e['path'].startswith('mainDeployment.application.')
                            for e in proposal['entries']))
        self.assertTrue(self.analyze(source, self.accepted(source))['complete'])

    def test_hidden_inherited_storage_is_diagnosed_instead_of_crashing_or_omitted(self):
        source = SOURCE.replace('module Data[type Id] {',
                                'module Base[type Id] {record R {id:Id} private resource Hidden of R {identity(id) supplied}} module Data[type Id] inherits Base[Id] {')
        report = self.analyze(source)
        self.assertTrue(self.codes(report) & {'E_INHERITANCE_NAME'},
                        report['diagnostics'])
        self.assertEqual(report['renamer_proposals'], [])

    def test_existing_unmapped_entries_receive_suggestions_for_missing_values(self):
        initial = self.proposal(self.analyze())
        entry = initial['entries'][0]
        source = initial['text'].replace('"'+entry['object']+'"', 'none').replace(
            '"'+entry['value']+'"', 'none')
        report = self.analyze(names=source)
        proposal = self.proposal(report)
        self.assertEqual(len(proposal['entries']), 6)
        self.assertTrue(all(e['object'] and e['value'] for e in proposal['entries']))
        self.assertEqual({e['state'] for e in proposal['entries']}, {'unmapped'})
        parse_document(proposal['text'])

    def test_namespace_only_import_never_produces_output(self):
        source = SOURCE.replace(' select {Names}', '')
        report = self.analyze(source)
        self.assertTrue(report['complete'], report['diagnostics'])
        self.assertEqual(report['renamer_proposals'], [])

    def test_bad_selected_graph_prevents_proposal_writes(self):
        source = SOURCE.replace('world application', 'world missing')
        report = self.analyze(source)
        self.assertTrue(report['diagnostics'])
        self.assertTrue(not report['renamer_proposals'] or
                        not report['renamer_proposals'][0]['writable'])

    def test_writer_rejects_symlink_destination(self):
        with tempfile.TemporaryDirectory() as directory:
            directory = Path(directory)
            config = directory/'names.garns'
            config.write_text(INITIAL)
            proposal = self.proposal(self.analyze(directory=directory))
            output = Path(proposal['destination'])
            try:
                output.symlink_to(config)
            except OSError as error:
                if getattr(error, 'winerror', None) == 1314:
                    self.skipTest('symbolic-link creation requires a Windows privilege')
                raise
            with self.assertRaises(ValueError):
                write_proposals([proposal], [config])
            self.assertEqual(config.read_text(), INITIAL)

    def test_writer_rejects_hardlinks_and_destination_conflicts(self):
        import os
        with tempfile.TemporaryDirectory() as directory:
            directory = Path(directory)
            config = directory/'names.garns'
            config.write_text(INITIAL)
            proposal = self.proposal(self.analyze(directory=directory))
            output = Path(proposal['destination'])
            os.link(config, output)
            with self.assertRaises(ValueError):
                write_proposals([proposal], [config])
            output.unlink()
            with self.assertRaises(ValueError):
                write_proposals([proposal, proposal], [config])
            self.assertFalse(output.exists())
            self.assertEqual(config.read_text(), INITIAL)

    def test_proposed_map_is_not_accepted_implicitly(self):
        report = self.analyze(names=self.proposal(self.analyze())['text'])
        self.assertIn('E_RENAMER_PROPOSED', self.codes(report))
        self.assertIn('E_RENAMER_INCOMPLETE', self.codes(report))


if __name__ == '__main__':
    unittest.main()
