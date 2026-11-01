"""Synthetic evidence tests for provenance, separate denominators and false passes."""
import copy
import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from tools import template_primary_contexts as primary


def baseline(case, alias):
    hard = "E_TEMPLATE_REQUIREMENT"
    if case in {"exhausted-primary-false", "declaration-only-exhausted"}:
        hard = "E_NO_SPECIALIZATION"
    elif case == "selected-skips-local":
        return {"kind": "success", "identity": primary.builtin("Text")}
    elif case == "closed-local-after-true-entry" and alias != "Direct":
        return {"kind": "success", "identity": primary.builtin("Integer")}
    elif case == "exhaustion-two-causes":
        if alias in {"CandidateSoft", "PrimarySoft"}:
            return {"kind": "success", "identity": primary.builtin("Integer")}
        hard = "E_NO_SPECIALIZATION"
    elif case == "hard-default-after-true-entry":
        hard = "E_NAME"
    elif case in {"unknown-entry-hard-default", "unknown-entry-hard-local"} and alias != "No":
        hard = "E_NAME"
    elif case == "unknown-entry-ambiguity" and alias != "No":
        hard = "E_SPECIALIZATION_AMBIGUOUS"
    elif case == "unknown-entry-exhausted-local-false" and alias != "No":
        hard = "E_NO_SPECIALIZATION"
    elif case in {"unknown-entry-viable", "unknown-local-fallback", "primary-only-local-pending",
                  "unknown-entry-primary-local-true"}:
        if alias != "No":
            identity = (["constant:('integer', 0x2)", [], False, [], [], None]
                        if case == "unknown-entry-viable" else primary.builtin("Integer"))
            return {"kind": "success", "identity": identity}
        if case == "unknown-local-fallback":
            hard = "E_NO_SPECIALIZATION"
    return {"kind": "hard", "exception": "StopResolution", "message": "synthetic failure",
            "reported_codes": [hard]}


class PrimaryContextTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)
        self.batch, self.requests = primary.prepare()
        fixtures, expectations, index, session = primary.cases(), [], 0, 0
        metadata = {"setup_mode": "link-and-register-only", "reference_commit": "synthetic-test",
                    "python": "synthetic", "reference_files": {}}
        for filename, first, last in primary.GROUPS:
            records = [metadata]
            for case in fixtures[first:last]:
                records.append({"case": case["name"], "source": case["source"], "rust_test": case["rust_test"],
                                "source_sha256": hashlib.sha256(case["source"].encode()).hexdigest()})
                for order in case["orders"]:
                    records.append({"case": case["name"], "session": session, "order": order,
                                    "initial_diagnostics": []})
                    for alias in order:
                        outcome = baseline(case["name"], alias)
                        diag = ([{"code": outcome["reported_codes"][0], "message": "synthetic failure",
                                  "file": "<reference>/test.garns", "line": 1, "column": 1}]
                                if outcome["kind"] == "hard" else [])
                        records.append({"index": index, "session": session, "case": case["name"],
                                        "query": alias, "outcome": outcome, "diagnostics": diag,
                                        "diagnostics_delta": [], "obligations": [], "selection_trace": [],
                                        "candidate_rejections": []})
                        observed = ({"kind": "hard", "codes": outcome["reported_codes"]}
                                    if outcome["kind"] == "hard" else outcome)
                        rule = self.requests[index]["approved_difference"]
                        expected = ({"kind": "pending"} if rule == "D-20" else
                                    {"kind": "hard", "codes": ["E_TEMPLATE_REQUIREMENT"]} if rule == "D-9" else observed)
                        expectations.append({"index": index, "session": session, "case": case["name"],
                                             "alias": alias, "decision": rule, "reference_file": filename,
                                             "expected_comparison": "approved-difference" if rule else "match",
                                             "python_observed": observed, "approved_rust_expected": expected})
                        index += 1
                    session += 1
            (self.directory / filename).write_text("".join(json.dumps(row) + "\n" for row in records))
        primary.write_json(self.directory / "approved-expectations.json", {
            "source_count": 15, "root_observations": 164, "expected_counts": primary.EXPECTED_COUNTS,
            "rows": expectations})
        self.pins = {name: hashlib.sha256((self.directory / name).read_bytes()).hexdigest() for name in primary.PINS}
        self.reference = primary.load_reference(self.directory, pins=self.pins)
        self.rows = []
        for request, expected in zip(self.requests, expectations):
            outcome = primary.compact_outcome(expected["approved_rust_expected"])
            row = {"index": request["query"]["index"]}
            if outcome["kind"] == "hard":
                outcome = {"kind": "hard", "code": outcome["codes"][0], "file": request["query"]["file"],
                           "line": 1, "column": 1}
                row.update(raised="StopResolution", diagnostics=[[outcome["code"], "synthetic failure",
                           outcome["file"], 1, 1]])
            else:
                identity = (primary.builtin(outcome["builtin"]) if "builtin" in outcome else
                            {"constant": {"kind": "integer", "value": outcome["integer"]},
                             "type": primary.builtin("Integer")} if "integer" in outcome else
                            primary.pending_projection(request)["resolved_identity"])
                outcome = {"kind": outcome["kind"], "resolved_identity": identity}
                row["plain_identity_unavailable"] = True
            row["observation"] = {"schema": "garns-source-selection-v1", "execution": "authored-source-entry",
                "source": {"program": request["program"], "entry_alias": request["query"]["entry_alias"],
                           "file": request["query"]["file"], "files": request["files"],
                           "node": primary.source_node(request), "scope": None},
                "context": {"initial_environment": "empty", "nested_binding_uses": "established-by-source-execution",
                            "historical_context_replay": False}, "outcome": outcome, "observer_work_unchanged": True}
            self.rows.append(row)

    def compare(self, rows, *, causal=("matched", []), reference=None):
        with patch.object(primary, "check_causality", return_value=causal):
            return primary.compare(rows, reference, reference_directory=self.directory, pins=self.pins)

    def test_fixed_population_and_exact_approved_difference_classes(self):
        report = self.compare(self.rows)
        self.assertEqual({"matched": 140, "approved-difference": 24}, report["root_counts"])
        self.assertEqual({"D-20": 20, "D-9": 4}, report["approved_difference_counts"])
        self.assertEqual({"matched": 164}, report["causal_counts"])
        self.assertEqual(164, report["causal_denominator"])
        self.assertTrue(report["complete"])
        self.assertFalse(report["full_contextual_parity_complete"])
        self.assertEqual({"denominator": 458, "newly_matched": 0}, report["historical_gate_a"])
        self.assertEqual(report, self.compare(list(reversed(self.rows))))

    def test_warm_hard_results_keep_cumulative_and_empty_delta_diagnostics(self):
        report = self.compare(self.rows)
        row = report["rows"][0]
        self.assertEqual("matched", row["root_status"])
        self.assertEqual([], row["reference"]["diagnostics_delta"])
        self.assertEqual("E_NO_SPECIALIZATION", row["reference"]["diagnostics"][0]["code"])
        self.assertEqual(self.rows[0]["diagnostics"], row["actual"]["diagnostics"])

    def test_missing_invalid_extra_and_duplicate_observations_remain_visible(self):
        rows = self.rows[1:] + [None, {"index": False}, {"index": []}, {"index": 999}, self.rows[1]]
        report = self.compare(rows)
        self.assertEqual(164, len(report["rows"]))
        self.assertEqual(1, report["root_counts"]["missing"])
        self.assertEqual(1, report["causal_counts"]["missing"])
        self.assertEqual(5, len(report["instrument_errors"]))
        self.assertFalse(report["complete"])

    def test_unavailable_cannot_be_overridden_by_an_observation(self):
        rows = copy.deepcopy(self.rows)
        rows[0]["unavailable"] = "missing service"
        report = self.compare(rows)
        self.assertEqual("unavailable", report["rows"][0]["root_status"])
        self.assertFalse(report["complete"])

    def test_typed_source_context_and_diagnostic_mutations_fail(self):
        mutations = [lambda row: row["observation"]["source"].update(program=False),
                     lambda row: row["observation"]["source"].update(files=[]),
                     lambda row: row["observation"]["source"].update(node=["made_up", 1, 2]),
                     lambda row: row["observation"]["context"].update(historical_context_replay=0),
                     lambda row: row["observation"].update(observer_work_unchanged=1),
                     lambda row: row["observation"]["outcome"].update(kind="unknown"),
                     lambda row: row["observation"]["outcome"].update(line=True),
                     lambda row: row["diagnostics"][0].__setitem__(0, "E_OTHER")]
        for mutation in mutations:
            rows = copy.deepcopy(self.rows)
            mutation(rows[0])
            report = self.compare(rows)
            self.assertEqual("invalid", report["rows"][0]["root_status"])
            self.assertFalse(report["complete"])

    def test_partial_and_mistyped_success_identities_do_not_match(self):
        index = next(i for i, row in enumerate(self.rows) if row["observation"]["outcome"]["kind"] == "success")
        for identity in [["<builtin>:0:builtin_type:Integer"], primary.builtin("Integer")[:2] + [0, [], [], None]]:
            rows = copy.deepcopy(self.rows)
            rows[index]["observation"]["outcome"]["resolved_identity"] = identity
            report = self.compare(rows)
            self.assertEqual("invalid", report["rows"][index]["root_status"])

    def test_pending_projection_cannot_claim_a_concrete_or_missing_identity(self):
        index = next(i for i, row in enumerate(self.rows) if row["observation"]["outcome"]["kind"] == "pending")
        for identity in [{}, primary.builtin("Integer"), {"member": "Result", "receiver": {}},
                         {"member": "Result", "receiver": {"unavailable": True}}]:
            rows = copy.deepcopy(self.rows)
            rows[index]["observation"]["outcome"]["resolved_identity"] = identity
            report = self.compare(rows)
            self.assertEqual("invalid", report["rows"][index]["root_status"])
            self.assertFalse(report["complete"])

    def test_pending_family_argument_member_and_environment_must_match_source(self):
        index = next(i for i, row in enumerate(self.rows) if row["observation"]["outcome"]["kind"] == "pending")
        original = self.rows[index]["observation"]["outcome"]["resolved_identity"]
        mutations = []
        for field, value in [("member", "Other"), ("unexpected", True)]:
            changed = copy.deepcopy(original)
            changed[field] = value
            mutations.append(changed)
        for path, value in [(["family", 0], "wrong-family"), (["family", 2], 0),
                            (["family", 3], [["invented", primary.builtin("Integer")]]),
                            (["segments"], []), (["segments", 0, "known"], []),
                            (["segments", 0, "known", 0, "constant", "value"], "2"),
                            (["segments", 0, "known", 0, "constant", "kind"], "boolean"),
                            (["segments", 0, "known", 0, "type"], primary.builtin("Boolean"))]:
            changed = copy.deepcopy(original)
            target = changed["receiver"]["pending_application"]
            for part in path[:-1]:
                target = target[part]
            target[path[-1]] = value
            mutations.append(changed)
        for identity in mutations:
            with self.subTest(identity=identity), self.assertRaises(ValueError):
                row = copy.deepcopy(self.rows[index])
                row["observation"]["outcome"]["resolved_identity"] = identity
                primary.native_outcome(row, self.requests[index])

    def test_old_pending_placeholder_is_unavailable_not_a_match(self):
        index = next(i for i, row in enumerate(self.rows) if row["observation"]["outcome"]["kind"] == "pending")
        rows = copy.deepcopy(self.rows)
        rows[index]["observation"]["outcome"]["resolved_identity"] = {
            "member": "Result", "receiver": {"unavailable": "term identity is outside the source adapter"}}
        report = self.compare(rows)
        self.assertEqual("unavailable", report["rows"][index]["root_status"])
        self.assertEqual("unavailable", report["rows"][index]["causal_status"])
        self.assertFalse(report["complete"])

    def test_unsupported_marker_on_a_valid_pending_row_withholds_the_row(self):
        index = next(i for i, row in enumerate(self.rows) if row["observation"]["outcome"]["kind"] == "pending")
        self.assertTrue(self.compare(self.rows)["complete"])
        rows = copy.deepcopy(self.rows)
        rows[index]["unsupported"] = "pending identity was not observed"
        report = self.compare(rows)
        self.assertEqual("unsupported", report["rows"][index]["root_status"])
        self.assertEqual("unsupported", report["rows"][index]["causal_status"])
        self.assertEqual(["pending identity was not observed"], report["rows"][index]["problems"])
        self.assertEqual(1, report["root_counts"]["unsupported"])
        self.assertFalse(report["root_differential_complete"])
        self.assertFalse(report["complete"])

    def test_contradictory_or_blank_availability_markers_are_invalid(self):
        index = next(i for i, row in enumerate(self.rows) if row["observation"]["outcome"]["kind"] == "pending")
        for markers in [{"unsupported": "a", "unavailable": "b"}, {"unsupported": " "}, {"unsupported": True}]:
            with self.subTest(markers=markers):
                rows = copy.deepcopy(self.rows)
                rows[index].update(markers)
                report = self.compare(rows)
                self.assertEqual("invalid", report["rows"][index]["root_status"])
                self.assertEqual("invalid", report["rows"][index]["causal_status"])
                self.assertFalse(report["complete"])

    def test_consistent_but_out_of_source_diagnostic_is_invalid(self):
        for line, column in [(999, 999), (1, 999)]:
            rows = copy.deepcopy(self.rows)
            rows[0]["observation"]["outcome"].update(line=line, column=column)
            rows[0]["diagnostics"][0][3:] = [line, column]
            report = self.compare(rows)
            self.assertEqual("invalid", report["rows"][0]["root_status"])
            self.assertIn("outside", report["rows"][0]["problems"][0])
            self.assertFalse(report["diagnostic_comparison"]["positioned_parity"])

    def test_authored_identity_consistency_is_distinct_from_resolved_identity(self):
        index = next(i for i, row in enumerate(self.rows) if row["observation"]["outcome"]["kind"] == "success")
        rows = copy.deepcopy(self.rows)
        row = rows[index]
        del row["plain_identity_unavailable"]
        row["result"] = ["synthetic authored alias identity", False]
        row["observation"]["outcome"]["identity"] = copy.deepcopy(row["result"])
        self.assertTrue(self.compare(rows)["complete"])
        row["result"][1] = 0
        self.assertEqual("invalid", self.compare(rows)["rows"][index]["root_status"])
        del row["result"]
        self.assertEqual("invalid", self.compare(rows)["rows"][index]["root_status"])
        rows = copy.deepcopy(self.rows)
        rows[0]["result"] = primary.builtin("Integer")
        self.assertEqual("invalid", self.compare(rows)["rows"][0]["root_status"])
        rows = copy.deepcopy(self.rows)
        rows[index]["plain_identity_unavailable"] = 1
        self.assertEqual("invalid", self.compare(rows)["rows"][index]["root_status"])

    def test_causal_failures_and_unsupported_are_separate_from_root_matches(self):
        report = self.compare(self.rows, causal=("unsupported", ["synthetic uncovered route"]))
        self.assertTrue(report["root_differential_complete"])
        self.assertEqual({"unsupported": 164}, report["causal_counts"])
        self.assertFalse(report["complete"])
        with patch.object(primary, "check_causality", side_effect=ValueError("wrong cause")):
            report = primary.compare(self.rows, reference_directory=self.directory, pins=self.pins)
        self.assertTrue(report["root_differential_complete"])
        self.assertEqual({"invalid": 164}, report["causal_counts"])
        self.assertFalse(report["complete"])

    def test_reference_and_approved_map_pins_cannot_be_rewritten(self):
        for name in primary.PINS:
            path = self.directory / name
            previous = path.read_bytes()
            path.write_bytes(previous + b" ")
            with self.assertRaisesRegex(ValueError, "pin differs"):
                primary.load_reference(self.directory, pins=self.pins)
            path.write_bytes(previous)
        rewritten = copy.deepcopy(self.reference)
        rewritten["rows"][0]["outcome"]["reported_codes"] = ["E_OTHER"]
        with self.assertRaisesRegex(ValueError, "bundle was modified"):
            self.compare(self.rows, reference=rewritten)
        rewritten = copy.deepcopy(self.reference)
        rewritten["rows"].pop()
        with self.assertRaises(ValueError):
            self.compare(self.rows, reference=rewritten)

    def test_reviewed_pin_still_requires_exact_source_and_query_order(self):
        path = self.directory / "reference-entry.jsonl"
        rows = [primary.loads(line) for line in path.read_text().splitlines()]
        for field, value in [("query", "Second"), ("session", True), ("index", True)]:
            changed = copy.deepcopy(rows)
            changed[3][field] = value
            path.write_text("".join(json.dumps(row) + "\n" for row in changed))
            pins = {**self.pins, path.name: hashlib.sha256(path.read_bytes()).hexdigest()}
            with self.assertRaisesRegex(ValueError, "population/order"):
                primary.load_reference(self.directory, pins=pins)

    def test_setup_diagnostics_block_completion_and_are_retained(self):
        setup = {"setup": 0, "diagnostics": [["E_SETUP", "synthetic", "file", 1, 1]]}
        report = self.compare(self.rows + [setup])
        self.assertEqual([setup], report["native_setup"])
        self.assertFalse(report["complete"])

    def test_strict_json_rejects_duplicate_keys_nonfinite_values_and_overflow(self):
        path = self.directory / "malformed.jsonl"
        path.write_text('{"index":0,"index":1}\n{"index":NaN}\n{"index":1e999}\nnull\n')
        rows = primary.read_results(path)
        self.assertEqual([1, 2, 3], [row["invalid_line"] for row in rows[:3]])
        report = self.compare(rows)
        self.assertEqual(4, len(report["instrument_errors"]))
        self.assertEqual({"missing": 164}, report["root_counts"])

    def test_cli_preserves_malformed_results_in_a_failure_report(self):
        path, report = self.directory / "bad.jsonl", self.directory / "report.json"
        path.write_text("{broken\n")
        with patch.object(primary, "load_reference", return_value=self.reference):
            self.assertEqual(1, primary.main(["compare", str(path), str(report)]))
        result = primary.loads(report.read_text())
        self.assertEqual(164, result["denominator"])
        self.assertEqual(164, len(result["rows"]))
        self.assertEqual("{broken", result["instrument_errors"][0]["actual"]["raw"])


if __name__ == "__main__":
    unittest.main()
