"""Renamer syntax, ordinary scoped imports and context requirements."""
from pathlib import Path
import tempfile
import unittest
from cst_assertions import find_nodes, find_tokens

from garns.parser import ValidationError, parse_document
from garns._snapshot import load, snapshots

FIXTURES = Path(__file__).parent / 'renamer_fixtures'


class RenamerSyntaxTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.proposal = (FIXTURES/'names.proposed.garns').read_text()

    def parse(self, source):
        return parse_document(source)['root']

    def test_full_fixture_preserves_three_states_and_source_spans(self):
        source = self.proposal
        tree = self.parse(source)
        self.assertEqual(len(list(find_nodes(tree, 'rename_entry'))), 3)
        for kind in ('renamer_resolved', 'renamer_unresolved', 'renamer_unmapped'):
            entry = next(find_nodes(tree, kind))
            self.assertGreater(entry['span']['line'], 1)
        for path in FIXTURES.glob('*.garns'):
            self.parse(path.read_text())
        self.parse(source.removeprefix('export '))

    def test_accepted_and_bootstrap_metadata_syntax(self):
        accepted = self.proposal.replace('state proposed', 'state accepted', 1)
        self.parse(accepted)  # Admission of entry states is a later semantic check.
        bootstrap = self.proposal.replace('mode continuation', 'mode bootstrap')
        for field, digit in [('accepted', '1'), ('applied', '2'), ('physical', '3')]:
            bootstrap = bootstrap.replace(field+' "sha256:'+digit*64+'"', field+' none')
        self.parse(bootstrap)

    def test_unmapped_can_hold_generated_anchor_or_name_without_being_resolved(self):
        self.parse(self.proposal.replace('object none', 'object "field:new-id"')
                   .replace('= none', '= "company_id"'))

    def test_renamer_has_no_template_parameters_or_bracket_arguments_in_paths(self):
        for source in [self.proposal.replace('renamer Names', 'renamer Names[type T]'),
                       self.proposal.replace('.data.Companies {', '.data<Text>.Companies {')]:
            with self.subTest(source=source[:100]), self.assertRaises(ValidationError):
                self.parse(source)

    def test_renamer_container_is_top_level_only(self):
        plain = self.proposal.removeprefix('export ')
        for wrapper in ['module M {%s}', 'world W {%s}', 'build B {%s}', 'deployment D {%s}']:
            with self.subTest(wrapper=wrapper), self.assertRaises(ValidationError):
                self.parse(wrapper % plain)

    def test_import_is_direct_member_of_concrete_deployment_only(self):
        imp = 'import "names.garns" as Names'
        self.parse('deployment Main {'+imp+'}')
        self.parse('export deployment Main extends concrete.Base {'+imp+'; world app}')
        self.parse(imp)  # Existing file-scope ordinary imports remain valid.
        self.parse('deployment Main {'+imp+' import \"other.garns\" as Other}')
        for source in ['module M {'+imp+'}', 'world W {'+imp+'}',
                       'build B {'+imp+'}', 'deployment Generic[type Id] {'+imp+'}',
                       'specialize module M[Text] {'+imp+'}',
                       'specialize world W[Text] {'+imp+'}',
                       'module Outer {deployment Main {'+imp+'}}',
                       'deployment Main {module Nested {'+imp+'}}']:
            with self.subTest(source=source), self.assertRaises(ValidationError):
                self.parse(source)

    def test_import_requires_literal_file_name(self):
        for clause in ['import File as Names',
                       'import "x.garns" as Names<T>',
                       'import choose() as Names']:
            with self.subTest(clause=clause), self.assertRaises(ValidationError):
                self.parse('deployment Main {'+clause+'}')

    def test_proposal_destination_is_required_literal_inside_renamer(self):
        tree = self.parse(self.proposal)
        destination = next(find_nodes(tree, 'renamer_proposal_destination'))
        self.assertIn('names.proposed.garns', destination['children'][-1]['text'])
        for replacement in ['', 'proposal output', 'proposal choose()', 'proposal "a" proposal "b"']:
            with self.subTest(replacement=replacement), self.assertRaises(ValidationError):
                self.parse(self.proposal.replace('proposal "names.proposed.garns"', replacement, 1))

    def test_initial_renamer_can_be_only_an_output_destination(self):
        source = 'export renamer Names {proposal "not-created-yet.garns"}'
        tree = self.parse(source)
        self.assertEqual(len(list(find_nodes(tree, 'renamer_proposal_destination'))), 1)
        self.assertEqual(len(list(find_nodes(tree, 'rename_entry'))), 0)
        with self.assertRaises(ValidationError):
            self.parse('renamer Names {}')
        with self.assertRaises(ValidationError):
            self.parse('renamer Names[type T] {proposal "output.garns"}')

    def test_proposal_destination_is_not_followed_as_an_input(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory)/'names.garns'
            path.write_text('export renamer Names {proposal "does-not-exist.garns"}')
            report = load([path]).check()
            self.assertEqual(report['files'], 1)
            self.assertEqual([d['code'] for d in report['diagnostics']], ['E_RENAMER_CONTEXT'])
            self.assertFalse((path.parent/'does-not-exist.garns').exists())

    def test_special_renamer_import_form_is_removed(self):
        with self.assertRaises(ValidationError):
            self.parse('deployment Main {import renamer "names.garns" as Names}')

    def test_deployment_propose_renamer_form_is_removed(self):
        for clause in ['propose renamer "next.garns"', 'proposal "next.garns"']:
            with self.subTest(clause=clause), self.assertRaises(ValidationError):
                self.parse('deployment Main {import "names.garns" as Names '+clause+'}')

    def test_entries_have_closed_state_specific_shapes(self):
        for old, new in [('state resolved', 'state pending'),
                         ('state resolved', 'state "resolved"'),
                         ('object "relation:company"', 'object none'),
                         ('= "companies"', '= none'),
                         ('= "companies"', '= 42'),
                         ('rename mainDeployment.application.data.Companies {', 'rename Companies {'),
                         ('property "relation.table_name"', 'property table_name')]:
            with self.subTest(old=old, new=new), self.assertRaises(ValidationError):
                self.parse(self.proposal.replace(old, new, 1))

    def test_digest_version_and_delimiter_errors(self):
        for source in [self.proposal.replace('1'*64, 'not-a-digest'),
                       self.proposal.replace('1'*64, 'a'*63),
                       self.proposal.replace('1'*64, 'A'*64),
                       self.proposal.replace('version 1', 'version 1.5', 1),
                       self.proposal[:-2]]:
            with self.subTest(source=source[:80]), self.assertRaises(ValidationError):
                self.parse(source)

    def test_generic_deployments_without_renamer_keep_their_old_syntax(self):
        self.parse('deployment Generic[type Id] {create App[Id] as app world app}')
        self.parse('create Generic[Text] as mainDeployment')

    def test_standalone_renamer_requires_deployment_context(self):
        path = Path('/virtual/names.garns').resolve()
        doc = parse_document(self.proposal, str(path))
        report = snapshots({path: doc}).check()
        self.assertFalse(report['complete'])
        self.assertIn('E_RENAMER_CONTEXT', [d['code'] for d in report['diagnostics']])

    def test_analysis_cannot_silently_ignore_import(self):
        source = ('world App {} create App as app deployment mainDeployment {'
                  'world app import "missing.garns" as Names}')
        path = Path('/virtual/main.garns').resolve()
        doc = parse_document(source, str(path))
        report = snapshots({path: doc}).analyze(str(path))
        self.assertFalse(report['complete'])
        errors = [d for d in report['diagnostics'] if d['code'] == 'E_IMPORT_MISSING']
        self.assertEqual(len(errors), 1)
        self.assertTrue(all(d['line'] == 1 and d['column'] > 1 for d in errors))

    def linked(self, sources):
        documents = {}
        for name, source in sources.items():
            path = (Path('/virtual')/name).resolve()
            documents[path] = parse_document(source, str(path))
        return snapshots(documents)

    def selection(self, clause, suffix=''):
        docs = self.linked({
            'names.garns': 'export renamer Names {proposal "out.garns"}',
            'main.garns': 'world App {} create App as app deployment mainDeployment {'
                          'world app store main=backend("postgresql","18") '
                          'import "names.garns" as Mapping ' + clause + '}' + suffix,
        })
        return docs

    def test_ordinary_select_binds_the_renamer_directly(self):
        report = self.selection('select {Names}').analyze(str(Path('/virtual/main.garns').resolve()))
        self.assertEqual(len(report['renamer_proposals']), 1, report)
        for name in ('Mapping', 'Names'):
            with self.subTest(name=name):
                result = self.selection('select {Names}', ' module Outside {type T=' + name + '}').check()
                self.assertIn('E_NAME', [d['code'] for d in result['diagnostics']])

    def test_package_only_import_does_not_select_its_renamer(self):
        report = self.selection('').analyze(str(Path('/virtual/main.garns').resolve()))
        self.assertTrue(report['complete'], report['diagnostics'])
        self.assertEqual(report['renamer_proposals'], [])

    def test_package_only_import_does_not_activate_unselected_renamer_during_analysis(self):
        r = self.linked({'names.garns': 'export renamer Names {proposal "out.garns"}',
                         'main.garns': 'world App {} create App as app deployment mainDeployment {'
                                       'world app import "names.garns" as Mapping}'})
        self.assertTrue(r.analyze(str(Path('/virtual/main.garns').resolve()))['complete'])

    def test_selected_renamer_requires_a_store_naming_contract(self):
        r = self.linked({'names.garns': 'export renamer Names {proposal "out.garns"}',
                         'main.garns': 'world App {} create App as app deployment mainDeployment {'
                                       'world app import "names.garns" as Mapping select {Names}}'})
        report = r.analyze(str(Path('/virtual/main.garns').resolve()))
        self.assertFalse(report['complete'])
        self.assertIn('E_RENAMER_BACKEND', [d['code'] for d in report['diagnostics']])

    def test_aliases_of_one_selected_renamer_are_deduplicated(self):
        report = self.selection('select {Names as First, Names as Second}').analyze(
            str(Path('/virtual/main.garns').resolve()))
        self.assertEqual(len(report['renamer_proposals']), 1, report['diagnostics'])
        self.assertNotIn('E_RENAMER_AMBIGUOUS', [d['code'] for d in report['diagnostics']])

    def test_multiple_distinct_selected_renamers_are_ambiguous(self):
        sources = {'a.garns': 'export renamer A {proposal "a.out"}',
                   'b.garns': 'export renamer B {proposal "b.out"}',
                   'main.garns': 'world App {} create App as app deployment mainDeployment {'
                                 'world app import "a.garns" as P select {A} '
                                 'import "b.garns" as Q select {B}}'}
        r = self.linked(sources)
        report = r.analyze(str(Path('/virtual/main.garns').resolve()))
        self.assertIn('E_RENAMER_AMBIGUOUS', [d['code'] for d in report['diagnostics']])

    def test_ordinary_import_resolves_a_concrete_world_in_deployment(self):
        r = self.linked({'data.garns': 'export world App {}',
                         'main.garns': 'deployment Main {import "data.garns" as P select {App} '
                                       'create App as app world app}'})
        self.assertTrue(r.check()['complete'])

    def test_selected_bound_world_keeps_its_arguments_and_instance_identity(self):
        r = self.linked({'data.garns': 'world App[type Id] {public record Row {id:Id}} export create App[Text] as app',
                         'main.garns': 'deployment mainDeployment {'
                                       'import "data.garns" as P select {app} world app}'})
        report = r.analyze(str(Path('/virtual/main.garns').resolve()))
        self.assertTrue(report['complete'], report['diagnostics'])
        selected, = report['analysis_targets'][0]['components']
        self.assertEqual(selected['name'], 'App')
        self.assertTrue(selected['instance'][-1].endswith(':instance:app'))
        application, = r.check()['template_applications']
        self.assertEqual(application['bindings'][0]['selection']['name'], 'Text')
        self.assertEqual(application['result']['instance'], selected['instance'])
        self.assertEqual(application['result']['bindings'], selected['bindings'])

    def test_loader_follows_scoped_input_but_never_proposal_output(self):
        with tempfile.TemporaryDirectory() as directory:
            main = Path(directory)/'main.garns'
            names = Path(directory)/'names.garns'
            main.write_text('deployment Main {import "names.garns" as P select {Names}}')
            names.write_text('export renamer Names {proposal "absent-output.garns"}')
            report = load([main]).check()
            self.assertEqual(report['files'], 2)
            self.assertEqual([d['code'] for d in report['diagnostics']], ['E_RENAMER_CONTEXT'])
            self.assertFalse((main.parent/'absent-output.garns').exists())

    def test_scoped_import_cycle_reports_error(self):
        r = self.linked({'a.garns': 'deployment A {import "b.garns" as B}',
                         'b.garns': 'import "a.garns" as A'})
        self.assertIn('E_IMPORT_CYCLE', [d['code'] for d in r.check()['diagnostics']])


if __name__ == '__main__':
    unittest.main()
