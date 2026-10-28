"""Backend constructor strings are data; legacy store selectors are rejected."""
import json
from pathlib import Path
import unittest

from garns.frontend.resolver import Resolver
from garns.parser import ValidationError, make_parser, parse_text, tree_document


class BackendConstructorTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def parse(self, clause):
        return parse_text('deployment Main {'+clause+'}', self.parser)

    def test_versions_are_opaque_strings_not_numbers_or_semver(self):
        for name, version in [('postgresql', '18'), ('sqlite', '3.50.4'),
                              ('vendor-db', 'v2.4-rc1+vendor.7'), ('vendor.db', '0018.010'),
                              ('provider/alternate', 'release train alpha'),
                              ('custom"provider', 'v1\\build')]:
            source = 'store main = backend('+json.dumps(name)+', '+json.dumps(version)+')'
            with self.subTest(name=name, version=version):
                tree = self.parse(source)
                constructor = next(tree.find_data('backend_constructor'))
                self.assertEqual([json.loads(str(t)) for t in constructor.children
                                  if getattr(t, 'type', None) == 'STRING'], [name, version])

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
        doc = tree_document(parse_text(source, self.parser), source, str(path))
        r = Resolver({path: doc})
        r.attempt(r.link_file, path)
        from garns.frontend.semantics import check_symbol
        for ref in list(r.files[path].names.values()):
            r.attempt(check_symbol, r, ref)
        report = r.report()
        self.assertEqual(report['diagnostics'], [])
        bindings = [b for b in report['external_bindings'] if b['kind'] == 'backend selector']
        self.assertEqual(len(bindings), 1)
        self.assertEqual(bindings[0]['name'], name)
        self.assertEqual(bindings[0]['version'], version)
        self.assertFalse(bindings[0]['version_validated'])


if __name__ == '__main__':
    unittest.main()
