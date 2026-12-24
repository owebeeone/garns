"""Candidate semantics consume deterministic CST directly."""
from pathlib import Path
import unittest
from garns.parser import parse_document
from garns._snapshot import snapshots

class NativeCandidateTests(unittest.TestCase):
    def route(self, source, succeeds=True):
        path = Path('native-candidate-synthetic.garns').resolve()
        report = snapshots({path: parse_document(source, str(path))}).check()
        self.assertEqual(report["passed"], succeeds, report["diagnostics"])
        return report

    def test_named_concept_and_transparent_alias(self):
        for guard in ['supports(M.Key)', 'evaluate(HasKey[M])', 'evaluate(Forward[M])']:
            for provider, succeeds in [('Yes',True),('No',False)]:
                with self.subTest(guard=guard,provider=provider):
                    self.route('module Yes{public type Key=Integer} module No{} concept HasKey[module M] =supports(M.Key); alias Forward[module M] =HasKey[M]; module F[module M] requires '+guard+' {} export create F['+provider+'] as x', succeeds)

    def test_partial_selection_and_raw_selected_body(self):
        source = ('module F[type T]{} specialize[type U] module F[list[U]] requires evaluate(true) {} specialize module F[list[Text]] requires evaluate(false) {} export create F[list[Text]] as x')
        report = self.route(source)
        selected, = report['template_applications']
        self.assertEqual(selected['selected']['name'], 'F')
        self.assertEqual(selected['selected']['column'], source.index('specialize[') + 1)
        self.assertEqual(selected['bindings'][0]['selection']['name'], 'Text')

    def test_guard_roles_and_capture(self):
        self.route('module F[value N:Integer] requires all evaluate(N>=0) requires evaluate(N>0){} specialize module F[0]{} export create F[0] as x')
        self.route('module F[value N:Integer] requires all evaluate(N>0){} specialize module F[0]{} export create F[0] as x',False)
        self.route('module Outer[value N:Integer]{public concept C[value Extra:Integer=0] =evaluate(N+Extra>0); public module Inner requires evaluate(C[0]){} create Inner as inner} export create Outer[1] as x')

if __name__=='__main__':
    unittest.main()


