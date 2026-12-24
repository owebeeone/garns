"""Native report guarantees corresponding to legacy creation and inspection tests."""
from pathlib import Path
from unittest import TestCase

from garns import parse_document
from garns._snapshot import snapshots


class NativeDiagnosticEvidence(TestCase):
    def check(self, source):
        path = Path('/virtual/main.garns')
        return snapshots({path: parse_document(source, str(path))}).check()

    def error(self, source, code, token, related):
        report = self.check(source)
        self.assertFalse(report['passed'])
        diagnostic, = report['diagnostics']
        self.assertEqual(diagnostic['code'], code)
        prefix = source[:source.index(token)]
        self.assertEqual((diagnostic['file'], diagnostic['line'], diagnostic['column']),
                         ('/virtual/main.garns', prefix.count('\n') + 1,
                          len(prefix.split('\n')[-1]) + 1))
        self.assertEqual([r['declaration'] for r in diagnostic['related']], related)
        return report

    def test_both_failed_candidates_leave_the_family_unselected(self):
        source = """module Provider {} module Choose[component C,type R];
specialize[component X] module Choose[X,X.First] {}
specialize[component X] module Choose[X,X.Second] {}
create Provider as provider create Choose[provider,Text] as chosen"""
        report = self.error(source, 'E_NO_SPECIALIZATION', '[provider,Text', ['chosen'])
        self.assertEqual([a['family']['name'] for a in report['template_applications']],
                         ['Provider'])
        for member in ('First', 'Second'):
            with self.subTest(member=member):
                fixed = source.replace('Provider {}', 'Provider {public type '+member+'=Text}')
                self.assertTrue(self.check(fixed)['passed'])

    def test_predicate_error_locates_unknown_operand(self):
        source = 'module M {public predicate P(x:Text)=typo}'
        self.error(source, 'E_NAME', 'typo', ['M', 'P'])
        self.assertTrue(self.check(source.replace('typo', 'true'))['passed'])

    def test_shared_invalid_specialization_reports_the_definition(self):
        source = ('module F[type T]; specialize module F[Text] {public type Broken=Missing} '
                  'create F[Text] as first create F[Text] as second')
        report = self.error(source, 'E_NAME', 'Missing', ['F', 'Broken'])
        self.assertEqual([a['result']['name'] for a in report['template_applications']],
                         ['F', 'F'])
        self.assertTrue(self.check(source.replace('Missing', 'Integer'))['passed'])
