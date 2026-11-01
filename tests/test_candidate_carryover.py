"""Promoted-route checks carried over from candidate-route tests (Rust resolver plan, Phase 0).

The candidate route is being retired. These programs were only ever checked through it.
Each case pins the promoted resolver's diagnostic codes at the Phase 0 baseline, so the
behavior stays checked after the candidate route and its tests are removed. Cases marked
`routes_disagree` are programs where the two routes behave differently; their expected
codes are the promoted reference's, and each records its `decision`: the operator's P0-1
rule, or why the case is not a rule conflict (dev-docs/RustResolver-Phase0-Log.md,
section 5).
"""
import json
from pathlib import Path
import unittest

import test_frontend as fixtures

CASES = json.loads((Path(__file__).parent / 'fixtures' / 'candidate_carryover.json')
                   .read_text(encoding='utf-8'))['cases']


class CandidateCarryoverTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve

    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.syntax.make_parser()

    def test_carried_programs_keep_their_promoted_outcome(self):
        self.assertEqual(len(CASES), 198)
        for case in CASES:
            with self.subTest(origin=case['origin'], disagreeing=case['routes_disagree']):
                _, report = self.resolve(case['source'])
                codes = sorted({d['code'] for d in report['diagnostics']})
                self.assertEqual(codes, case['promoted_codes'])

    def test_disagreeing_cases_record_a_decision(self):
        # Phase 3 has started, so every case where the routes disagree must record how it
        # was decided (R3: decided P0-1 differences are listed, like R8 fixes).
        disagreeing = [case for case in CASES if case['routes_disagree']]
        self.assertTrue(disagreeing)
        for case in disagreeing:
            with self.subTest(origin=case['origin']):
                decision = case.get('decision')
                self.assertTrue(isinstance(decision, str) and decision.strip(), case['source'])
