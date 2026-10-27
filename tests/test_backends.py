"""Shared semantic probes across backend/version/configuration selectors."""
from pathlib import Path
import unittest

import test_frontend as fixtures
from garns.backends import Disposition, EngineVersion, Requirement, TargetProfile, backend
from garns.backends.contract import (ATOMIC_MULTI_RECORD, DEFERRED_FOREIGN_KEY,
                                     FOREIGN_KEY, VIRTUAL_COLUMN)
from garns.frontend.analysis import analyze


class BackendTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.syntax.make_parser()

    def profile(self, name, version, **options):
        return TargetProfile(name, EngineVersion.parse(version), tuple(sorted(options.items())))

    def admission(self, feature, profile):
        return backend(profile.backend).admit(profile, (Requirement(feature),))

    def test_same_foreign_key_requirement_across_three_backends(self):
        for feature in [FOREIGN_KEY, DEFERRED_FOREIGN_KEY]:
            self.assertTrue(self.admission(feature, self.profile('postgresql', '17')).ready)
            mongo = self.admission(feature, self.profile('mongodb', '8.0'))
            self.assertFalse(mongo.compilable)
            self.assertEqual(mongo.diagnostics[0]['code'], 'E_BACKEND_CAPABILITY')
            sqlite = self.admission(feature, self.profile('sqlite', '3.46.0'))
            self.assertTrue(sqlite.compilable)
            self.assertFalse(sqlite.ready)
            self.assertEqual(len(sqlite.admissions[0].checks), 2)
            self.assertTrue(self.admission(feature, self.profile('sqlite', '3.46.0',
                foreign_keys_compiled='yes', foreign_keys='on')).ready)

    def test_known_incompatible_sqlite_settings_are_errors(self):
        for options in [dict(foreign_keys='off'), dict(foreign_keys_compiled='no')]:
            result = self.admission(FOREIGN_KEY, self.profile('sqlite', '3.46.0', **options))
            self.assertFalse(result.compilable)
            self.assertEqual(result.admissions[0].disposition, Disposition.UNSUPPORTED)

    def test_version_selector_changes_admission_without_per_release_tables(self):
        for version, ready in [('17', False), ('17.10', False), ('18', True), ('18.3', True)]:
            self.assertEqual(self.admission(VIRTUAL_COLUMN,
                self.profile('postgresql', version)).ready, ready)
        for version, ready in [('3.30.1', False), ('3.31.0', True), ('3.46.0', True)]:
            self.assertEqual(self.admission(VIRTUAL_COLUMN,
                self.profile('sqlite', version)).ready, ready)
        self.assertFalse(self.admission(VIRTUAL_COLUMN, self.profile('mongodb', '8.0')).compilable)

    def test_transaction_topology_and_compatibility_selector(self):
        self.assertTrue(self.admission(ATOMIC_MULTI_RECORD, self.profile('postgresql', '17')).ready)
        self.assertTrue(self.admission(ATOMIC_MULTI_RECORD, self.profile('sqlite', '3.46.0')).ready)
        unknown = self.admission(ATOMIC_MULTI_RECORD, self.profile('mongodb', '8.0'))
        self.assertTrue(unknown.compilable)
        self.assertFalse(unknown.ready)
        for topology, fcv, ready in [('standalone', '8.0', False), ('replica_set', '8.0', True),
                                     ('sharded', '4.0', False), ('sharded', '8.0', True),
                                     ('replica_set', '9.0', False)]:
            result = self.admission(ATOMIC_MULTI_RECORD, self.profile('mongodb', '8.0',
                topology=topology, feature_compatibility_version=fcv))
            self.assertEqual(result.ready, ready)

    def test_unknown_features_and_major_families_fail_closed(self):
        for name, version in [('postgresql', '17'), ('mongodb', '8.0'), ('sqlite', '3.46.0')]:
            self.assertFalse(self.admission('future.unrecognized', self.profile(name, version)).compilable)
        for name, version in [('postgresql', '99'), ('mongodb', '99.0'), ('sqlite', '4.0.0'),
                              ('sqlite', '3')]:
            result = self.admission(FOREIGN_KEY, self.profile(name, version))
            self.assertEqual(result.diagnostics[0]['code'], 'E_BACKEND_PROFILE')
        with self.assertRaises(ValueError):
            backend('unknown')

    def test_dotted_versions_are_numeric_and_floats_are_rejected(self):
        self.assertTrue(EngineVersion.parse('17.10').at_least('17.9'))
        self.assertFalse(EngineVersion.parse('17.1').at_least('17.9'))
        for version in [17.1, '17beta', '', '-1', '17..1']:
            with self.assertRaises(ValueError):
                EngineVersion.parse(version)

    def test_diagnostics_preserve_bound_instance_context(self):
        requirement = Requirement(FOREIGN_KEY, 'schema.garns', 6, 9,
                                  ('application', 'one'), (('Data.T', 'Text'),), 'Child.parent')
        profile = self.profile('mongodb', '8.0')
        report = backend('mongodb').admit(profile, (requirement,))
        diagnostic = report.diagnostics[0]
        self.assertEqual(diagnostic['location']['line'], 6)
        self.assertIn('Data.T=Text', diagnostic['related'][0]['message'])
        self.assertIn('application/one', diagnostic['related'][0]['message'])
        self.assertEqual(report, backend('mongodb').admit(profile, (requirement,)))

    def test_garns_fixture_schemas_are_concrete_and_admit_their_explicit_probes(self):
        probes = [('foreign-key.garns', FOREIGN_KEY), ('atomic-writes.garns', ATOMIC_MULTI_RECORD),
                  ('derived-scalar.garns', VIRTUAL_COLUMN)]
        for name, feature in probes:
            path = Path(__file__).parent / 'backend_fixtures' / name
            source = path.read_text()
            document = fixtures.syntax.tree_document(
                fixtures.syntax.parse_text(source, self.parser), source, str(path))
            report = analyze({path:document}, path)
            self.assertTrue(report['complete'], report['diagnostics'])
            # Explicit probe: derived values do not themselves request virtual columns,
            # and two effects do not by themselves define a future transaction mapping.
            for profile in [self.profile('postgresql', '17'), self.profile('postgresql', '18'),
                            self.profile('sqlite', '3.46.0'), self.profile('mongodb', '8.0')]:
                self.assertEqual(len(self.admission(feature, profile).admissions), 1)


if __name__ == '__main__':
    unittest.main()
