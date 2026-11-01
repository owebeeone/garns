"""The supplementary source instrument cannot erase missing/invalid entries."""
import copy
import unittest

from tools import template_source_contexts as source


class SourceContextInstrumentTests(unittest.TestCase):
    def setUp(self):
        self.batch, self.expected = source.prepare()
        self.rows = []
        for request in self.expected:
            outcome = {"kind": request["kind"]}
            if request["kind"] == "hard":
                outcome["code"] = request["value"]
            else:
                outcome["resolved_identity"] = [f"<builtin>:0:builtin_type:{request['value']}", [], False, [], [], None]
            self.rows.append({"index": request["index"], "observation": {
                "schema": "garns-source-selection-v1", "execution": "authored-source-entry",
                "source": {"program": request["program"], "file": request["query"]["file"],
                           "files": copy.deepcopy(self.batch["programs"][request["program"]]["files"]),
                           "entry_alias": request["query"]["entry_alias"]},
                "context": {"historical_context_replay": False},
                "outcome": outcome, "decisions": []}})

    def test_population_is_fixed_and_never_claims_historical_coverage(self):
        self.assertEqual((self.batch, self.expected), source.prepare())
        report = source.compare(self.rows)
        self.assertEqual(27, report["denominator"])
        self.assertEqual(27, report["matched"])
        self.assertTrue(report["complete_for_root_outcomes"])
        self.assertEqual(0, report["historical_gate_a"]["newly_matched_by_this_run"])
        self.assertEqual(458, report["historical_gate_a"]["denominator"])

    def test_dropped_or_unavailable_entries_stay_in_denominator(self):
        for rows in [self.rows[:-1], [{"index": 0, "unavailable": "unsupported"}] + self.rows[1:]]:
            report = source.compare(rows)
            self.assertEqual(27, report["denominator"])
            self.assertEqual(26, report["matched"])
            self.assertFalse(report["complete_for_root_outcomes"])

    def test_changed_outcome_and_wrong_source_are_visible(self):
        for field, value in [("outcome", {"kind": "hard", "code": "E_OTHER"}),
                             ("source", {"program": -1}),
                             ("context", {"historical_context_replay": True})]:
            rows = copy.deepcopy(self.rows)
            rows[0]["observation"][field] = value
            report = source.compare(rows)
            self.assertEqual(26, report["matched"])
            self.assertFalse(report["complete_for_root_outcomes"])

    def test_malformed_observations_are_retained_and_do_not_crash(self):
        for value in [None, [], 12, "invalid"]:
            rows = copy.deepcopy(self.rows)
            rows[0]["observation"]["source"] = value
            report = source.compare(rows)
            self.assertEqual(26, report["matched"])
            self.assertEqual(rows[0], report["rows"][0]["actual"])
        report = source.compare([None, [], {"index": 1000}] + self.rows)
        self.assertEqual(3, len(report["instrument_errors"]))
        self.assertFalse(report["complete_for_root_outcomes"])

    def test_setup_errors_and_duplicate_results_do_not_disappear(self):
        report = source.compare(self.rows + [self.rows[0], {"setup": 0, "diagnostics": ["error"]}])
        self.assertEqual(1, len(report["instrument_errors"]))
        self.assertEqual(1, len(report["setup_diagnostics"]))
        self.assertFalse(report["complete_for_root_outcomes"])

    def test_truncated_identity_and_changed_source_cannot_pass(self):
        rows = copy.deepcopy(self.rows)
        rows[0]["observation"]["outcome"]["resolved_identity"] = ["<builtin>:0:builtin_type:Integer"]
        self.assertEqual(26, source.compare(rows)["matched"])

        rows = copy.deepcopy(self.rows)
        rows[0]["observation"]["outcome"]["resolved_identity"][2] = 0
        self.assertEqual(26, source.compare(rows)["matched"])

        rows = copy.deepcopy(self.rows)
        # Same-length rewrite preserves offsets but avoids the selection entirely.
        files = rows[0]["observation"]["source"]["files"]
        files[0]["source"] = files[0]["source"].replace("Pick[Integer].R", "Integer        ")
        self.assertEqual(26, source.compare(rows)["matched"])

    def test_structured_term_identities_are_distinct_from_unavailable_projections(self):
        self.assertFalse(source.projection_unavailable({"constant": {"kind": "integer", "value": "1"}}))
        self.assertTrue(source.projection_unavailable({"family": {"unavailable": "pending term"}}))


if __name__ == "__main__":
    unittest.main()
