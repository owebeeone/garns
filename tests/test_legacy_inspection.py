"""Private Python observations kept active until equivalent evidence is available."""
import json
from pathlib import Path
import unittest

import legacy_resolution
from garns.frontend.resolver import Resolver
from garns.frontend.substitution_context import depends_on
from garns.parser import parse_document


class LegacyInspectionTests(unittest.TestCase):
    def test_frontend_preserves_decoded_backend_and_version_without_validation_claim(self):
        name, version = 'custom"provider', 'v2.4-rc1+vendor.7'
        source = 'deployment Main {store main = backend('+json.dumps(name)+', '+json.dumps(version)+')}'
        path = Path('/virtual/main.garns').resolve()
        doc = parse_document(source, str(path))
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

    def test_dependencies_include_actuals_and_not_member_or_argument_labels(self):
        for expression, dependent in (('Fixed.T', False), ('Fixed[T]', True),
                                      ('Fixed(T)', True), ('Fixed[T]', True),
                                      ('Fixed(T=1)', False), ('T.member', True),
                                      ('Fixed[Other.T]', False)):
            with self.subTest(expression=expression):
                root = parse_document('alias Example='+expression+';', 'synthetic')['root']
                self.assertEqual(depends_on(root, {'T'}), dependent)

    def test_representation_admission_does_not_claim_codec_proof(self):
        import test_representations
        source = test_representations.RepresentationTests().program()
        path = Path('/virtual/test.garns')
        report = Resolver({path: parse_document(source, str(path))}).run()
        self.assertEqual(report['diagnostics'], [])
        checks = report['representation_checks']
        self.assertEqual(len(checks), 1)
        self.assertTrue(checks[0]['admitted_numeric_domain'])
        self.assertFalse(checks[0]['codec_laws_proved'])

    resolve = legacy_resolution.FrontendTests.resolve
    rejected = legacy_resolution.FrontendTests.rejected

    def test_reference_unknown_name_message(self):
        self.rejected('module M {public predicate P(x:Text)=typo}', 'E_NAME', 'typo')

    def test_reference_unknown_member_message(self):
        self.rejected('module M {public record R {x:Text} public predicate P(r:R)=r.typo}',
                      'E_MEMBER', 'typo')

    def test_reference_member_provenance(self):
        errors = self.rejected(
            'module D {} module M[module X] {public type V=X.Missing} create M[D] as bad',
            'E_MEMBER', 'Missing')
        self.assertTrue(any(site['declaration'] == 'bad'
                            for error in errors for site in error['related']))

    def test_reference_specialization_provenance(self):
        errors = self.rejected(
            'module F[type T]; specialize module F[Text] {public type Broken=Missing} '
            'create F[Text] as first create F[Text] as second', 'E_NAME')
        related = {site['declaration'] for error in errors for site in error['related']}
        self.assertTrue({'F', 'first', 'second'} <= related, related)
