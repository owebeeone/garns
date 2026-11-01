"""Denominator, typed outcomes and shared cause/context integrity."""
import copy
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from tools import template_retained_contexts as retained


def reference():
    rows = []
    for request in retained.prepare()[1]:
        alias, case = request["alias"], request["case"]
        if alias == "Hard" or alias == "Open" and case == "default-replay-opposite":
            outcome = {"kind": "hard", "exception": "StopResolution"}
        else:
            value = 2 if alias in ("Open", "Yes") else 3 if case == "default-replay-opposite" else 0
            uid = "<builtin>:0:builtin_type:Integer" if alias == "Soft" else f"constant:('integer', {hex(value)})"
            outcome = {"kind": "success", "identity": [uid, [], False, [], [], None]}
        rows.append({"case": case, "query": alias, "outcome": outcome, "diagnostics": []})
    return {"rows": rows, "metadata": {}, "setup": []}


class RetainedContextInstrumentTests(unittest.TestCase):
    def test_population_and_approved_differences_are_explicit(self):
        batch, requests = retained.prepare()
        self.assertEqual(6, len(batch["programs"]))
        self.assertEqual(32, len(requests))
        self.assertEqual(8, sum(row["approved_difference"] == "D-20" for row in requests))
        self.assertEqual((batch, requests), retained.prepare())

    def test_missing_rows_stay_in_denominator_and_reference_truncation_is_rejected(self):
        report = retained.compare([], reference())
        self.assertEqual(32, report["denominator"])
        self.assertEqual(32, len(report["rows"]))
        self.assertEqual({"missing": 32}, report["root_counts"])
        self.assertEqual(0, report["historical_gate_a"]["newly_matched"])
        truncated = reference()
        truncated["rows"].pop()
        with self.assertRaises(ValueError):
            retained.compare([], truncated)

    def test_unavailable_or_invalid_rows_cannot_be_overridden_by_observations(self):
        row = {"index": 0, "unavailable": "unsupported", "observation": {"outcome": {"kind": "pending"}}}
        report = retained.compare([row, row, None], reference())
        self.assertEqual("unavailable", report["rows"][0]["root_status"])
        self.assertEqual(row, report["rows"][0]["actual"])
        self.assertEqual(2, len(report["instrument_errors"]))
        self.assertFalse(report["root_differential_complete"])

    def test_availability_markers_withhold_an_otherwise_matching_row(self):
        request = retained.prepare()[1][0]
        observation = {"execution": "authored-source-entry", "observer_work_unchanged": True,
                       "context": {"historical_context_replay": False},
                       "source": {"program": request["program"], "entry_alias": request["query"]["entry_alias"],
                                  "files": request["files"]}}
        expected = ({"kind": "pending"} if request["approved_difference"] else
                    retained.reference_outcome(reference()["rows"][0]))
        with patch.object(retained, "native_outcome", return_value=expected), \
                patch.object(retained, "causal_checks", return_value=("matched", [])):
            control = retained.compare([{"index": 0, "observation": observation}], reference())
            self.assertIn(control["rows"][0]["root_status"], {"matched", "approved-difference"})
            for markers, status in [({"unsupported": "pending identity was not observed"}, "unsupported"),
                                    ({"unavailable": "missing service"}, "unavailable"),
                                    ({"unsupported": "a", "unavailable": "b"}, "invalid"),
                                    ({"unsupported": " "}, "invalid"), ({"unsupported": True}, "invalid")]:
                with self.subTest(markers=markers):
                    row = {"index": 0, "observation": observation, **markers}
                    report = retained.compare([row], reference())
                    self.assertEqual(status, report["rows"][0]["root_status"])
                    self.assertNotEqual("matched", report["rows"][0]["causal_status"])
                    self.assertFalse(report["root_differential_complete"])

    def test_unknown_outcomes_and_truncated_or_mistyped_values_are_rejected(self):
        observation = {"outcome": {"kind": "success", "resolved_identity": retained.scalar(2)}}
        self.assertEqual({"kind": "success", "integer": "2"}, retained.native_outcome(observation))
        for kind in ["unknown", None, False]:
            malformed = copy.deepcopy(observation)
            malformed["outcome"]["kind"] = kind
            with self.assertRaises(ValueError):
                retained.native_outcome(malformed)
        malformed = copy.deepcopy(observation)
        malformed["outcome"]["resolved_identity"]["type"][2] = 0
        with self.assertRaises(ValueError):
            retained.native_outcome(malformed)

    def test_shared_dag_comparison_does_not_require_a_join_tree_shape(self):
        nodes = [{"kind": "input", "path": [["root", "formal:A"]], "facet": "value"},
                 {"kind": "closed"}, {"kind": "join", "left": 0, "right": 1},
                 {"kind": "join", "left": 2, "right": 0}]
        self.assertEqual(retained.leaves(nodes, 0), retained.leaves(nodes, 3))
        nodes[2]["right"] = 3
        with self.assertRaises(ValueError):
            retained.leaves(nodes, 3)
        with self.assertRaises(ValueError):
            retained.leaves(nodes, True)

    def test_owner_boundaries_are_preserved_without_requiring_layer_splitting(self):
        split = [{"owner": None, "bindings": [["Next", retained.scalar(2)]]},
                 {"owner": "candidate", "bindings": [["K", retained.scalar(1)]]},
                 {"owner": "primary", "bindings": []}]
        merged = [{"owner": "candidate", "bindings": [["Next", retained.scalar(2)], ["K", retained.scalar(1)]]},
                  {"owner": "primary", "bindings": []}]
        self.assertEqual(retained.owned_layers(split), retained.owned_layers(merged))
        wrong_owner = copy.deepcopy(merged)
        wrong_owner[0]["owner"] = "outer"
        self.assertNotEqual(retained.owned_layers(split), retained.owned_layers(wrong_owner))

    def test_reference_capture_cannot_be_replaced_with_a_new_result(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "reference.jsonl"
            path.write_text("{}\n")
            with self.assertRaises(ValueError):
                retained.load_reference(path)


if __name__ == "__main__":
    unittest.main()
