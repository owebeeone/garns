"""Selected-world completeness separates definitions from concrete applications."""
from pathlib import Path
import unittest

from garns import make_parser, parse_text, tree_document
from garns.frontend.analysis import analyze_resolved
from garns.frontend.resolver import Resolver


class ConceptsAnalysisTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def documents(self, body):
        source = ('module Host {'+body+'} world App {public create Host as h} '
                  'create App as app build mainBuild {world app}')
        path = Path('selected-template-definitions.garns').resolve()
        return path, {path: tree_document(parse_text(source, self.parser), source, str(path))}

    def analyze(self, body):
        path, documents = self.documents(body)
        return analyze_resolved(documents, path)[1]

    def test_unused_generic_pending_requirements_do_not_block_selected_world(self):
        body = ('public type Positive<value N:Integer> requires evaluate(N>0) '
                '=Integer requires $>=N '
                'public recipe read Run<value N:Integer> requires evaluate(N>0) {} '
                'public concept C<value N:Integer> = evaluate(N>0) '
                'public alias Alias<value N:Integer> = C<N>;')
        report = self.analyze(body)
        self.assertEqual(report['diagnostics'], [])
        self.assertTrue(report['complete'])
        self.assertEqual(report['dependent_obligations'], [])
        _, documents = self.documents(body)
        whole_file = Resolver(documents).run()
        self.assertFalse(whole_file['complete'])
        self.assertTrue(whole_file['dependent_obligations'])

    def test_independent_definition_errors_are_still_validated(self):
        report = self.analyze('public type Bad<type T>=Unknown;')
        self.assertFalse(report['complete'])
        self.assertIn('E_NAME', {diagnostic['code'] for diagnostic in report['diagnostics']})

    def test_needed_concrete_false_requirement_still_fails(self):
        report = self.analyze('public type Positive<value N:Integer> requires evaluate(N>0) '
                              '=Integer; public alias Bound=Positive<0>;')
        self.assertFalse(report['complete'])
        self.assertIn('E_TEMPLATE_REQUIREMENT', {d['code'] for d in report['diagnostics']})


if __name__ == '__main__':
    unittest.main()
