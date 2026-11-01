"""Sensitivity-runner orchestration checks using synthetic comparator reports."""
import copy
import unittest
from unittest.mock import patch

from tools import template_concept_sensitivity as sensitivity


def comparison_report(requests):
    """A valid normative/causal baseline with twenty unapproved Python differences."""
    warm = []
    for program in range(8):
        group = [request for request in requests if request["program"] == program]
        warm.extend(request["query"]["index"] for request in group[len(group) // 2:])
    return {
        "denominator": 84, "root_counts": {"matched": 64, "different": 20},
        "direct_denominator": 84, "direct_counts": {"matched": 84},
        "causal_denominator": 84, "causal_counts": {"matched": 84},
        "root_complete": False, "direct_complete": True, "causal_complete": True,
        "complete": False, "approved_differences": [], "instrument_errors": [], "native_setup": [],
        "reuse": {"denominator": 42, "matched": 42, "errors": [], "scope": "synthetic reuse",
                  "rows": [{"index": index, "status": "matched", "reason": None} for index in warm]},
        "rows": [{"index": index, "root_status": "different" if index < 20 else "matched",
                  "direct_status": "matched", "causal_status": "matched", "problems": []}
                 for index in range(84)],
    }


class ConceptSensitivityTests(unittest.TestCase):
    def setUp(self):
        self.requests = sensitivity.contexts.prepare()[1]
        self.rows = [{"index": request["query"]["index"], "observation": {"synthetic": request["alias"]}}
                     for request in self.requests]
        self.baseline = comparison_report(self.requests)
        self.calls = []

    def mutation(self, name="change", alias="Positive", gate="direct", change=None, occurrence=0):
        if change is None:
            change = lambda view: view.row.__setitem__("mutation", gate)
        return sensitivity.Mutation(name, "nested-values-and-validity", alias, gate, change, occurrence=occurrence)

    def compare(self, rows, *args, **kwargs):
        self.calls.append(copy.deepcopy(rows))
        report = copy.deepcopy(self.baseline)
        for row in rows:
            gate, index = row.get("mutation"), row["index"]
            if gate in ("direct", "causal"):
                status = "different" if gate == "direct" else "invalid"
                report[f"{gate}_counts"] = {"matched": 83, status: 1}
                report[f"{gate}_complete"] = False
                report["rows"][index][f"{gate}_status"] = status
            elif gate == "reuse":
                report["reuse"]["matched"] = 41
                report["reuse"]["rows"][0].update(status="different-or-unavailable", reason="synthetic rerun")
                report["causal_complete"] = False
        return report

    def run_plan(self, mutations, rows=None):
        with patch.object(sensitivity.contexts, "compare", side_effect=self.compare):
            return sensitivity.run(self.rows if rows is None else rows, mutations=mutations)

    def test_target_selection_is_deterministic_across_cold_warm_and_reverse_orders(self):
        indices = [sensitivity.request_index(self.requests, "nested-values-and-validity", "Positive", occurrence)
                   for occurrence in range(4)]
        self.assertEqual([0, 6, 17, 23], indices)
        self.assertEqual(0, sensitivity.request_index(self.requests, "nested-values-and-validity", "Positive"))
        for case, alias, occurrence in [("missing", "Positive", 0), ("nested-values-and-validity", "missing", 0),
                                        ("nested-values-and-validity", "Positive", 4),
                                        ("nested-values-and-validity", "Positive", -1),
                                        ("nested-values-and-validity", "Positive", True)]:
            with self.subTest(case=case, alias=alias, occurrence=occurrence), self.assertRaises(ValueError):
                sensitivity.request_index(self.requests, case, alias, occurrence)

    def test_summary_keeps_84_observations_and_42_reuse_pairs_without_approving_python(self):
        summary = sensitivity.summarize(self.baseline)
        self.assertEqual({"matched": 64, "different": 20}, summary["root_counts"])
        self.assertFalse(summary["root_pass"])
        self.assertTrue(summary["direct_pass"] and summary["causal_pass"] and summary["reuse_pass"])
        for field in ("denominator", "direct_denominator", "causal_denominator"):
            report = copy.deepcopy(self.baseline)
            report[field] = 83
            with self.subTest(field=field), self.assertRaises(ValueError):
                sensitivity.summarize(report)
        for mutate in (lambda report: report["reuse"].update(denominator=41),
                       lambda report: report["rows"].pop(), lambda report: report["reuse"]["rows"].pop(),
                       lambda report: report.update(direct_counts={"matched": 83}),
                       lambda report: report.update(causal_counts={"matched": 85}),
                       lambda report: report.update(root_counts={"matched": 63, "different": 20})):
            report = copy.deepcopy(self.baseline)
            mutate(report)
            with self.assertRaises(ValueError):
                sensitivity.summarize(report)

    def test_mutations_are_independent_detected_by_their_gate_and_preserve_inputs(self):
        original = copy.deepcopy(self.rows)
        plan = [self.mutation("direct", "Positive", "direct"), self.mutation("causal", "Negative", "causal"),
                self.mutation("reuse", "Positive", "reuse", occurrence=1)]
        report = self.run_plan(plan)
        self.assertTrue(report["baseline_valid"] and report["complete"])
        self.assertEqual(3, report["mutation_count"])
        self.assertEqual(3, report["detected"])
        self.assertEqual([], report["errors"])
        self.assertEqual(original, self.rows)
        self.assertEqual(4, len(self.calls))
        self.assertEqual([0, 1, 6], [entry["index"] for entry in report["mutations"]])
        for entry, supplied in zip(report["mutations"], self.calls[1:]):
            self.assertTrue(entry["changed"] and entry["detected"])
            self.assertEqual([], entry["errors"])
            self.assertIn(entry["gate"], entry["failed_gates"])
            self.assertNotEqual(entry["observation_sha256_before"], entry["observation_sha256_after"])
            self.assertEqual(1, sum("mutation" in row for row in supplied))
        self.assertFalse(report["baseline"]["root_pass"])
        self.assertEqual({"matched": 84}, report["mutations"][2]["result"]["causal_counts"])
        self.assertTrue(report["mutations"][2]["result"]["causal_pass"])

    def test_shuffled_result_rows_still_mutate_the_indexed_request(self):
        rows = list(reversed(copy.deepcopy(self.rows)))
        report = self.run_plan([self.mutation(occurrence=1)], rows)
        self.assertEqual(6, report["mutations"][0]["index"])
        changed = next(row for row in self.calls[-1] if "mutation" in row)
        self.assertEqual(6, changed["index"])
        self.assertTrue(report["complete"])

    def test_no_op_is_not_detected_and_skips_mutated_comparison(self):
        report = self.run_plan([self.mutation(change=lambda view: None)])
        self.assertTrue(report["baseline_valid"])
        self.assertFalse(report["complete"])
        self.assertEqual(0, report["detected"])
        self.assertEqual(1, len(self.calls))
        result = report["mutations"][0]
        self.assertFalse(result["changed"] or result["detected"])
        self.assertEqual(result["observation_sha256_before"], result["observation_sha256_after"])
        self.assertIsNone(result["result"])
        self.assertTrue(result["errors"])

    def test_changed_but_undetected_or_wrong_gate_does_not_complete(self):
        mutations = [self.mutation("undetected", change=lambda view: view.row.update(unchecked=True)),
                     self.mutation("wrong-gate", gate="direct", change=lambda view: view.row.update(mutation="causal"))]
        report = self.run_plan(mutations)
        self.assertEqual(0, report["detected"])
        self.assertFalse(report["complete"])
        self.assertTrue(all(row["changed"] and not row["detected"] for row in report["mutations"]))
        self.assertEqual(["causal"], report["mutations"][1]["failed_gates"])

    def test_compound_gate_requires_both_causal_and_reuse_rejection(self):
        mutation = self.mutation(gate="causal+reuse", change=lambda view: view.row.update(changed=True))
        for reuse_failed in (False, True):
            rejected = copy.deepcopy(self.baseline)
            rejected.update(causal_counts={"matched": 83, "invalid": 1}, causal_complete=False)
            rejected["rows"][0]["causal_status"] = "invalid"
            if reuse_failed:
                rejected["reuse"]["matched"] = 41
                rejected["reuse"]["rows"][0].update(status="different-or-unavailable", reason="synthetic rerun")
            with self.subTest(reuse_failed=reuse_failed), patch.object(
                    sensitivity.contexts, "compare", side_effect=[self.baseline, rejected]):
                report = sensitivity.run(self.rows, mutations=[mutation])
            entry = report["mutations"][0]
            self.assertTrue(entry["changed"])
            self.assertEqual({"causal", "reuse"} if reuse_failed else {"causal"}, set(entry["failed_gates"]))
            self.assertEqual(reuse_failed, entry["detected"])
            self.assertEqual(int(reuse_failed), report["detected"])
            self.assertEqual(reuse_failed, report["complete"])

    def test_failed_baselines_never_apply_changes(self):
        failures = [lambda report: report.update(direct_complete=False),
                    lambda report: report.update(causal_complete=False),
                    lambda report: report["reuse"].update(matched=41)]
        for fail in failures:
            baseline = copy.deepcopy(self.baseline)
            fail(baseline)
            applied = []
            mutation = self.mutation(change=lambda view: applied.append(view.index))
            with patch.object(sensitivity.contexts, "compare", return_value=baseline) as comparator:
                report = sensitivity.run(self.rows, mutations=[mutation])
            self.assertFalse(report["baseline_valid"] or report["complete"])
            self.assertEqual([], report["mutations"])
            self.assertEqual([], applied)
            self.assertEqual(1, comparator.call_count)
            self.assertTrue(report["errors"])

    def test_malformed_or_throwing_baseline_is_reported_without_running_plan(self):
        for baseline in ({}, {**self.baseline, "denominator": 83}):
            with patch.object(sensitivity.contexts, "compare", return_value=baseline):
                report = sensitivity.run(self.rows, mutations=[self.mutation()])
            self.assertFalse(report["baseline_valid"] or report["complete"])
            self.assertEqual([], report["mutations"])
            self.assertTrue(report["errors"])
        with patch.object(sensitivity.contexts, "compare", side_effect=ValueError("synthetic baseline failure")):
            report = sensitivity.run(self.rows, mutations=[self.mutation()])
        self.assertFalse(report["baseline_valid"])
        self.assertEqual([], report["mutations"])
        self.assertTrue(report["errors"])


if __name__ == "__main__":
    unittest.main()
