"""Backend constructor strings are data; legacy store selectors are rejected."""
import json
from pathlib import Path
import unittest
from cst_assertions import find_nodes, find_tokens

from garns._snapshot import snapshots
from garns.parser import ValidationError, parse_document


class BackendConstructorTests(unittest.TestCase):
    def parse(self, clause):
        return parse_document('deployment Main {'+clause+'}')['root']

    def test_versions_are_opaque_strings_not_numbers_or_semver(self):
        for name, version in [('postgresql', '18'), ('sqlite', '3.50.4'),
                              ('vendor-db', 'v2.4-rc1+vendor.7'), ('vendor.db', '0018.010'),
                              ('provider/alternate', 'release train alpha'),
                              ('custom"provider', 'v1\\build')]:
            source = 'store main = backend('+json.dumps(name)+', '+json.dumps(version)+')'
            with self.subTest(name=name, version=version):
                tree = self.parse(source)
                constructor = next(find_nodes(tree, 'backend_constructor'))
                self.assertEqual([json.loads(t['text']) for t in constructor['children']
                                  if t.get('token') == 'STRING'], [name, version])

    def test_legacy_store_forms_are_removed(self):
        for rhs in ['postgresql', 'postgresql 18', 'vendor.postgresql 18',
                    'postgresql "18.1"', 'postgresql 18.1', 'postgresql 18e2']:
            with self.subTest(rhs=rhs), self.assertRaises(ValidationError):
                self.parse('store main = '+rhs)

    def test_constructor_requires_exactly_two_literal_strings(self):
        for rhs in ['backend()', 'backend("postgresql")', 'backend(postgresql, "18")',
                    'backend("postgresql", 18)', 'backend("postgresql", 3.50.4)',
                    'backend("postgresql", version)', 'backend("postgresql", "18", "extra")',
                    'backend("postgresql", "18" + suffix)', 'other("postgresql", "18")']:
            with self.subTest(rhs=rhs), self.assertRaises(ValidationError):
                self.parse('store main = '+rhs)

    def test_existing_store_modifiers_follow_the_constructor(self):
        for flag in ['', 'replica_set', 'projection_only']:
            with self.subTest(flag=flag):
                self.parse('store main = backend("mongodb", "8.0") '+flag)

    def test_frontend_preserves_decoded_backend_and_version_without_validation_claim(self):
        name, version = 'custom"provider', 'v2.4-rc1+vendor.7'
        source = 'deployment Main {store main = backend('+json.dumps(name)+', '+json.dumps(version)+')}'
        path = Path('/virtual/main.garns').resolve()
        doc = parse_document(source, str(path))
        report = snapshots({path: doc}).check(True)
        self.assertEqual(report['diagnostics'], [])
        self.assertTrue(report['complete'])
        constructor, = find_nodes(doc['root'], 'backend_constructor')
        strings = [json.loads(t['text']) for t in find_tokens(constructor, 'STRING')]
        self.assertEqual(strings, [name, version])


if __name__ == '__main__':
    unittest.main()
