"""Keep Phase 0 candidate inputs and their decisions under native checking."""
import json
from pathlib import Path
import unittest

from garns import parse_document
from garns._snapshot import snapshots

CASES = json.loads((Path(__file__).parent / 'fixtures' / 'candidate_carryover.json')
                   .read_text(encoding='utf-8'))['cases']


class CandidateCarryoverTests(unittest.TestCase):
    # One-based fixture positions. Preserve the reviewed Phase 6 exceptions
    # alongside the original oracle codes, including clean outcomes.
    updates = {
        38: (['E_NAME'], ['E_ARITY', 'E_NAME']),
        40: (['E_NAME'], ['E_ARITY', 'E_NAME']),
        47: (['E_NAME'], ['E_ARITY', 'E_NAME']),
        63: ([], ['E_NO_SPECIALIZATION']),
        64: ([], ['E_NO_SPECIALIZATION']),
        132: (['E_SPECIALIZATION_AMBIGUOUS'], []),
        145: (['E_MEMBER'], []),
        160: (['E_DUPLICATE_SPECIALIZATION', 'E_SPECIALIZATION_AMBIGUOUS'],
              ['E_DUPLICATE_SPECIALIZATION']),
        173: (['E_SCHEMA_TYPE'], ['E_TYPE']),
        176: (['E_CREATION_CYCLE'], ['E_INSTANCE_CYCLE']),
        177: (['E_CREATION_LIMIT'], ['E_LIMIT']),
    }

    def test_carried_programs_keep_their_reviewed_outcome(self):
        self.assertEqual(len(CASES), 198)
        for index, case in enumerate(CASES, 1):
            with self.subTest(index=index, origin=case['origin']):
                document = parse_document(case['source'], 'test.garns')
                report = snapshots({'test.garns': document}).check()
                expected = case['promoted_codes']
                if index in self.updates:
                    previous, replacement = self.updates[index]
                    self.assertEqual(expected, previous)
                    expected = replacement
                codes = sorted({d['code'] for d in report['diagnostics']})
                self.assertEqual(codes, expected)

    def test_disagreeing_cases_record_a_decision(self):
        # Phase 3 has started, so every case where the routes disagree must record how it
        # was decided (R3: decided P0-1 differences are listed, like R8 fixes).
        disagreeing = [case for case in CASES if case['routes_disagree']]
        self.assertTrue(disagreeing)
        for case in disagreeing:
            with self.subTest(origin=case['origin']):
                decision = case.get('decision')
                self.assertTrue(isinstance(decision, str) and decision.strip(), case['source'])
