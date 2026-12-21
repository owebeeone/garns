"""Report harness self-tests: order-free logs keep report-wide identities, and dependent
obligations are compared as the exact list in report order."""
from contextlib import redirect_stdout
import hashlib
import io
import json
import os
from pathlib import Path
import tempfile
import unittest

from garns import parser as syntax
from garns.frontend import Resolver
from tools import report_harness as harness


def interned(references, declaration, *, arguments=(), bindings=None, line=1):
    """Intern one exact reference as `selected` does (garns/frontend/collection_types.py)."""
    identity = dict(declaration=declaration, instance=[], surface=False,
                    arguments=list(arguments), bindings=dict(bindings or {}), role_owner=None)
    reference_id = hashlib.sha256(json.dumps(identity, sort_keys=True).encode()).hexdigest()
    file, _, kind, name = declaration.rsplit(':', 3)
    references.setdefault(reference_id, dict(
        reference_id=reference_id, name=name, kind=kind, **identity,
        provenance=[dict(file=file, line=line, argument=name)]))
    return references[reference_id]


class StoreProgram:
    """One generic read applied as `Store[Integer]`, `Store[Text]` and `Store[Bytes]` on one
    line, written in a temporary directory: the read dependencies of two applications
    differ only in hash IDs, which hash that directory's path."""

    def __init__(self, directory_name='tmpstore'):
        file = os.path.join(os.path.realpath(tempfile.gettempdir()), directory_name,
                            'store.garns')
        self.references = {}
        self.source = interned(self.references, f'{file}:12:source:S')
        self.reads = {}
        for start, scalar in ((1, 'Integer'), (2, 'Text'), (3, 'Bytes')):
            argument = interned(self.references, f'<prelude>:{start}:primitive:{scalar}')
            self.reads[scalar] = interned(
                self.references, f'{file}:40:query:Store',
                arguments=[argument['reference_id']],
                bindings={f'{file}:52:parameter:T': argument['reference_id']}, line=3)

    def dependency(self, scalar):
        root = [dict(root=self.source, category='source')]
        return dict(read=self.reads[scalar], direct_dependencies=root,
                    dependency_closure=root, asserted_dependencies=[], fully_instantiated=True)

    def report(self, *scalars):
        return dict(schema='garns.frontend.v1', files=1, declarations=3, resolutions=3,
                    template_applications=[], dependent_obligations=[], external_bindings=[],
                    selection_trace=[], candidate_rejections=[], representation_checks=[],
                    renamer_proposals=[], relation_checks=[],
                    read_dependencies=[self.dependency(scalar) for scalar in scalars],
                    relation_references=self.references, diagnostics=[], passed=True,
                    complete=True)


def per_entry_set(entries):
    """The comparison set as the harness built it before G0-3: IDs numbered per entry."""
    return {json.dumps(harness.Canonical()(entry), sort_keys=True) for entry in entries}


class ReportHarnessTests(unittest.TestCase):
    def resolve(self, source):
        path = Path('/virtual/test.garns')
        document = syntax.parse_document(source, str(path))
        return Resolver({path: document}).run()

    def compare(self, base, new):
        """Record each list of reports as the harness does, then compare the recordings."""
        with tempfile.TemporaryDirectory() as directory:
            paths = []
            for label, reports in (('base', base), ('new', new)):
                path = Path(directory) / f'{label}.jsonl'
                recorder = harness.Recorder()
                recorder.test = 'synthetic'
                for report in reports:
                    recorder.hook('promoted', lambda instance, report=report: report)(None)
                write(path, recorder)
                paths.append(path)
            output = io.StringIO()
            with redirect_stdout(output):
                status = harness.compare(*paths)
        return status, output.getvalue()

    def test_entries_differing_only_in_a_hash_id_stay_two_elements(self):
        report = StoreProgram().report('Integer', 'Text')
        entries = report['read_dependencies']
        self.assertEqual(len(per_entry_set(entries)), 1)   # the defect this guards against
        identities = harness.ContentIdentities(report['relation_references'])
        canonical = harness._order_free(entries, 'read_dependencies', identities)
        self.assertEqual(len(canonical['__set__']), 2)

    def test_deleting_one_of_them_changes_the_field_digest(self):
        program = StoreProgram()
        _, both = harness.fingerprint(program.report('Integer', 'Text'))
        _, one = harness.fingerprint(program.report('Integer'))
        self.assertNotEqual(both['read_dependencies'], one['read_dependencies'])
        status, output = self.compare([program.report('Integer', 'Text')],
                                      [program.report('Integer')])
        self.assertEqual(status, 1, output)
        self.assertIn('fields: read_dependencies', output)

    def test_rebinding_an_entry_to_another_instantiation_is_a_difference(self):
        program = StoreProgram()
        before, after = program.report('Integer', 'Text'), program.report('Integer', 'Bytes')
        # Every application exists in both reports; only the entry's binding differs.
        self.assertEqual(before['relation_references'], after['relation_references'])
        self.assertEqual(per_entry_set(before['read_dependencies']),
                         per_entry_set(after['read_dependencies']))
        _, old = harness.fingerprint(before)
        _, new = harness.fingerprint(after)
        self.assertNotEqual(old['read_dependencies'], new['read_dependencies'])
        status, output = self.compare([before], [after])
        self.assertEqual(status, 1, output)
        self.assertIn('fields: read_dependencies', output)

    def test_deliberate_edit_to_a_promoted_order_free_field_is_a_difference(self):
        source = ('module M {public record R {id:Text; name:Text} '
                  'public source S of R {key(id)} '
                  'public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} '
                  'public query read() {select {V}}}')
        base, edited = self.resolve(source), self.resolve(source)
        self.assertEqual(base['diagnostics'], [])
        self.assertEqual(len(edited['relation_checks']), 2)
        self.assertEqual(self.compare([base], [edited])[0], 0)
        edited['relation_checks'][1]['key'] = [['name']]
        status, output = self.compare([base], [edited])
        self.assertEqual(status, 1, output)
        self.assertIn('DIFFERENT synthetic call 0 (promoted)', output)
        self.assertIn('fields: relation_checks', output)

    def test_content_identities_are_equal_across_temporary_directories(self):
        first, second = StoreProgram('tmpstorefirst'), StoreProgram('tmpstoresecond')
        self.assertNotEqual(set(first.references), set(second.references))
        self.assertEqual(harness.fingerprint(first.report('Integer', 'Text')),
                         harness.fingerprint(second.report('Integer', 'Text')))

    def test_a_hash_id_that_is_not_a_reference_key_is_a_harness_error(self):
        report = StoreProgram().report('Integer', 'Text')
        report['read_dependencies'][1] = dict(report['read_dependencies'][1], note='ab' * 32)
        with self.assertRaisesRegex(harness.HarnessError, 'read_dependencies: hash ID abab'):
            harness.fingerprint(report)
        recorder = harness.Recorder()
        recorder.test = 'synthetic'
        with self.assertRaises(harness.HarnessError):
            recorder.hook('promoted', lambda instance: report)(None)
        (entry,) = recorder.entries
        self.assertIn('read_dependencies', entry['harness_error'])
        self.assertEqual(len(recorder.harness_errors), 1)
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'error.jsonl'
            write(path, recorder)
            output = io.StringIO()
            with redirect_stdout(output):
                status = harness.compare(path, path)
        self.assertEqual(status, 1, output.getvalue())
        self.assertIn('HARNESS ERROR', output.getvalue())

    def test_a_reference_that_contains_itself_is_a_harness_error(self):
        looped = 'cd' * 32
        references = {looped: dict(reference_id=looped, declaration='<prelude>:1:type:Loop',
                                   instance=[], surface=False, arguments=[looped],
                                   bindings={}, role_owner=None)}
        report = dict(read_dependencies=[dict(read=references[looped])],
                      relation_references=references)
        with self.assertRaisesRegex(harness.HarnessError, 'contains itself'):
            harness.fingerprint(report)

    def test_deep_reference_chains_need_no_recursion(self):
        references, previous = {}, []
        for depth in range(1500):
            previous = [interned(references, f'<prelude>:{depth}:type:Nested',
                                 arguments=previous)['reference_id']]
        report = dict(read_dependencies=[dict(read=references[previous[0]])],
                      relation_references=references)
        _, digests = harness.fingerprint(report)
        self.assertIn('read_dependencies', digests)

    def test_obligation_order_and_count_are_compared(self):
        source = ('world App {}\ncreate App as app\nbuild mainBuild {\nworld app\n'
                  'public type Zeta[module P]=P.Zeta\npublic type Alpha[module P]=P.Alpha\n}\n')
        base = self.resolve(source)
        obligations = base['dependent_obligations']
        self.assertEqual([(o['member'], o['line']) for o in obligations],
                         [('Zeta', 5), ('Alpha', 6)])
        for label, changed in (('swapped', [obligations[1], obligations[0]]),
                               ('duplicated', [obligations[0], dict(obligations[0]),
                                               obligations[1]])):
            with self.subTest(label):
                status, output = self.compare([base], [dict(base, dependent_obligations=changed)])
                self.assertEqual(status, 1, output)
                self.assertIn('fields: dependent_obligations', output)


def write(path, recorder):
    with open(path, 'w', encoding='utf-8') as out:
        out.write(json.dumps({'groups': ['unit'], 'tests': 1,
                              'outcomes': {'synthetic': 'ok'}}) + '\n')
        for entry in recorder.entries:
            out.write(json.dumps(entry, sort_keys=True) + '\n')


if __name__ == '__main__':
    unittest.main()


class NativeFingerprintTests(unittest.TestCase):
    def test_v2_preserves_order_and_multiplicity_and_rejects_omissions(self):
        from garns._snapshot import snapshots
        source = "module A {} create A as a create A as b"
        report = snapshots({"a": syntax.parse_document(source, "a")}).check()
        digest = harness.report_hash(report, "library")
        apps = report["template_applications"]
        self.assertEqual(len(apps), 2)
        for changed in (apps[::-1], apps[:1], [], apps + apps):
            self.assertNotEqual(digest, harness.report_hash(
                dict(report, template_applications=changed), "library"))
        del report["read_dependencies"]
        with self.assertRaises(harness.HarnessError):
            harness.report_hash(report, "library")
