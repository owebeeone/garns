"""Synthetic provenance, denominator, projection and availability regressions."""
import copy
import hashlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from tools import template_primary_contexts as primary
from tools import template_supports_contexts as supports


def baseline(case, alias):
    if case == "shared-child-current-caller":
        if alias in ("Hard", "DirectA", "DirectB"):
            return {"kind": "hard", "codes": ["E_TEMPLATE_REQUIREMENT"]}
        name = "Text" if alias in ("Yes", "YesPeer") else "Integer"
    elif case == "pending-child-entry":
        name = "Integer" if alias == "No" else "Text"
    elif case == "child-independent-default":
        if alias != "No":
            return {"kind": "hard", "codes": ["E_NAME"]}
        name = "Integer"
    else:
        if alias == "Direct":
            return {"kind": "hard", "codes": ["E_TEMPLATE_REQUIREMENT"]}
        name = "Integer"
    return {"kind": "success", "identity": primary.builtin(name)}


class SupportsContextTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)
        self.batch, self.requests = supports.prepare()
        records = [{"setup_mode": "link-and-register-only", "reference_commit": "synthetic-test",
                    "python": "synthetic", "reference_files": {}}]
        expectations, index, session = [], 0, 0
        for case in supports.cases():
            records.append({"case": case["name"], "source": case["source"], "rust_test": case.get("rust_test"),
                            "source_sha256": hashlib.sha256(case["source"].encode()).hexdigest()})
            for order in case["orders"]:
                records.append({"case": case["name"], "session": session, "order": order, "initial_diagnostics": []})
                for alias in order:
                    observed = baseline(case["name"], alias)
                    outcome = (dict(kind="hard", exception="StopResolution", message="synthetic failure",
                                    reported_codes=observed["codes"]) if observed["kind"] == "hard" else observed)
                    diag = ([{"code": observed["codes"][0], "message": "synthetic failure",
                              "file": "<reference>/fixture.garns", "line": 1, "column": 1}]
                            if observed["kind"] == "hard" else [])
                    records.append({"index": index, "session": session, "case": case["name"], "query": alias,
                                    "outcome": outcome, "diagnostics": diag, "diagnostics_delta": [],
                                    "obligations": [], "new_obligations": 0, "selection_trace": [], "candidate_rejections": []})
                    rule = self.requests[index]["approved_difference"]
                    expected = ({"kind": "pending"} if rule == "D-20" else
                                {"kind": "hard", "codes": ["E_TEMPLATE_REQUIREMENT"]} if rule == "D-9" else observed)
                    expectations.append({"index": index, "session": session, "case": case["name"], "alias": alias,
                                         "decision": rule, "reference_file": "reference-entry.jsonl",
                                         "expected_comparison": "approved-difference" if rule else "match",
                                         "python_observed": observed, "approved_rust_expected": expected})
                    index += 1
                session += 1
        self.raw = records
        self.map = {"source_count": 4, "root_observations": 64, "fixture_sha256": supports.FIXTURE_SHA,
                    "expected_counts": supports.EXPECTED_COUNTS, "rows": expectations}
        self.save_reference()
        self.reference = supports.load_reference(self.directory, pins=self.pins)
        self.rows = []
        for request, expected in zip(self.requests, expectations):
            wanted = primary.compact_outcome(expected["approved_rust_expected"])
            row = {"index": request["query"]["index"]}
            if wanted["kind"] == "hard":
                anchor = supports.diagnostic_anchor(request)
                outcome = {"kind": "hard", "code": wanted["codes"][0], "file": request["query"]["file"], **anchor}
                row.update(raised="StopResolution", diagnostics=[[outcome["code"], "synthetic failure",
                           outcome["file"], anchor["line"], anchor["column"]]])
            else:
                identity = (primary.builtin(wanted["builtin"]) if wanted["kind"] == "success" else
                            primary.pending_projection(request)["resolved_identity"])
                outcome = {"kind": wanted["kind"], "resolved_identity": identity}
                if wanted["kind"] == "pending":
                    outcome["identity"] = supports.pending_authored_identity(request)
                    row["result"] = copy.deepcopy(outcome["identity"])
                else:
                    row["plain_identity_unavailable"] = True
            row["observation"] = {"schema": "garns-source-selection-v1", "execution": "authored-source-entry",
                "source": {"program": request["program"], "entry_alias": request["query"]["entry_alias"],
                           "file": request["query"]["file"], "files": request["files"],
                           "node": primary.source_node(request), "scope": None},
                "context": {"initial_environment": "empty", "nested_binding_uses": "established-by-source-execution",
                            "historical_context_replay": False}, "outcome": outcome, "observer_work_unchanged": True,
                "retained": {"applications": [{"execution_complete": True}]},
                "work": {"core": dict.fromkeys(supports.CORE_COUNTERS, 0)}}
            self.rows.append(row)

    def save_reference(self):
        path = self.directory / "reference-entry.jsonl"
        path.write_text("".join(json.dumps(row) + "\n" for row in self.raw))
        self.map["reference_sha256"] = hashlib.sha256(path.read_bytes()).hexdigest()
        primary.write_json(self.directory / "approved-expectations.json", self.map)
        self.pins = {name: hashlib.sha256((self.directory / name).read_bytes()).hexdigest() for name in supports.PINS}

    def compare(self, rows, *, causal=("matched", []), reference=None):
        with patch.object(supports, "check_causality", return_value=causal):
            return supports.compare(rows, reference, reference_directory=self.directory, pins=self.pins)

    def test_fixed_population_decisions_and_deterministic_report(self):
        report = self.compare(self.rows)
        self.assertEqual(8, len(self.batch["programs"]))
        self.assertEqual({"matched": 56, "approved-difference": 8}, report["root_counts"])
        self.assertEqual({"D-20": 4, "D-9": 4}, report["approved_difference_counts"])
        self.assertEqual({"matched": 64}, report["causal_counts"])
        self.assertTrue(report["root_complete"] and report["causal_complete"] and report["complete"])
        self.assertEqual(report, self.compare(list(reversed(self.rows))))
        self.assertFalse(report["diagnostic_comparison"]["positioned_parity"])
        self.assertFalse(report["full_contextual_parity_complete"])
        self.assertEqual({"denominator": 458, "newly_matched": 0}, report["historical_gate_a"])

    def test_missing_causal_producer_never_completes_authoritative_report(self):
        missing = ModuleNotFoundError("synthetic missing producer", name="tools.template_supports_invariants")
        with patch.object(supports.importlib, "import_module", side_effect=missing):
            report = supports.compare(self.rows, reference_directory=self.directory, pins=self.pins)
        self.assertTrue(report["root_complete"])
        self.assertEqual({"unsupported": 64}, report["causal_counts"])
        self.assertFalse(report["causal_complete"] or report["complete"])
        self.assertEqual(64, report["causal_denominator"])
        report = self.compare(self.rows, causal=("unsupported", ["synthetic uncovered route"]))
        self.assertFalse(report["complete"])
        report = self.compare(self.rows, causal=("matched", ["contradictory failure"]))
        self.assertEqual({"invalid": 64}, report["causal_counts"])

    def test_missing_duplicate_extra_and_invalid_rows_keep_denominator(self):
        report = self.compare(self.rows[1:] + [self.rows[1], None, {"index": False}, {"index": []}, {"index": 64}])
        self.assertEqual(64, len(report["rows"]))
        self.assertEqual(1, report["root_counts"]["missing"])
        self.assertEqual(1, report["causal_counts"]["missing"])
        self.assertEqual(5, len(report["instrument_errors"]))
        self.assertFalse(report["root_complete"] or report["complete"])

    def test_unavailable_and_unsupported_cannot_be_overridden(self):
        for key in ("unavailable", "unsupported"):
            rows = copy.deepcopy(self.rows)
            rows[0][key] = "synthetic unavailable service"
            report = self.compare(rows)
            self.assertEqual(key, report["rows"][0]["root_status"])
            self.assertEqual(key, report["rows"][0]["causal_status"])
            self.assertFalse(report["complete"])
            rows[0][key] = False
            self.assertEqual("invalid", self.compare(rows)["rows"][0]["root_status"])

    def test_source_context_and_full_core_counter_types_are_strict(self):
        mutations = [lambda row: row["observation"]["source"].update(program=False),
                     lambda row: row["observation"]["source"].update(files=[]),
                     lambda row: row["observation"]["source"].update(node=["boolean_sequence", 0, 1]),
                     lambda row: row["observation"]["source"].update(entry_alias=self.requests[1]["query"]["entry_alias"]),
                     lambda row: row["observation"]["context"].update(historical_context_replay=0),
                     lambda row: row["observation"].update(observer_work_unchanged=1),
                     lambda row: row["observation"]["work"]["core"].pop("lookups"),
                     lambda row: row["observation"]["work"]["core"].update(lookups=False),
                     lambda row: row["observation"]["work"]["core"].update(lookups=-1)]
        for mutate in mutations:
            rows = copy.deepcopy(self.rows)
            mutate(rows[0])
            report = self.compare(rows)
            self.assertEqual("invalid", report["rows"][0]["root_status"])
            self.assertFalse(report["complete"])

    def test_result_identity_is_complete_and_typed(self):
        for identity in [{}, ["<builtin>:0:builtin_type:Text"], primary.builtin("Text")[:2] + [0, [], [], None]]:
            rows = copy.deepcopy(self.rows)
            rows[0]["observation"]["outcome"]["resolved_identity"] = identity
            self.assertEqual("invalid", self.compare(rows)["rows"][0]["root_status"])
        rows = copy.deepcopy(self.rows)
        rows[0]["result"] = primary.builtin("Integer")
        rows[0]["observation"]["outcome"]["identity"] = primary.builtin("Text")
        del rows[0]["plain_identity_unavailable"]
        self.assertEqual("invalid", self.compare(rows)["rows"][0]["root_status"])

    def test_equal_malformed_authored_identities_cannot_agree_their_way_to_a_match(self):
        for index in (0, 28):
            for identity in (None, {}, [], True, "arbitrary", primary.builtin("Text")[:2] + [0, [], [], None]):
                rows = copy.deepcopy(self.rows)
                rows[index].pop("plain_identity_unavailable", None)
                rows[index]["result"] = identity
                rows[index]["observation"]["outcome"]["identity"] = copy.deepcopy(identity)
                report = self.compare(rows)
                self.assertEqual("invalid", report["rows"][index]["root_status"])
                self.assertFalse(report["complete"])

    def test_aborted_or_missing_execution_never_completes_causal_denominator(self):
        for value in (False, 0, None):
            rows = copy.deepcopy(self.rows)
            application = rows[0]["observation"]["retained"]["applications"][0]
            if value is None:
                del application["execution_complete"]
            else:
                application["execution_complete"] = value
            report = self.compare(rows)
            self.assertTrue(report["root_complete"])
            self.assertEqual("unavailable" if value is False else "invalid", report["rows"][0]["causal_status"])
            self.assertFalse(report["complete"])

    def test_aborted_placeholder_facts_cannot_be_overridden_by_causal_callback(self):
        rows = copy.deepcopy(self.rows)
        partial = {"execution_complete": False, "application": {"unavailable": "aborted"},
                   "requirements": {"unavailable": "aborted"}, "candidates": {"unavailable": "aborted"}}
        rows[0]["observation"]["retained"]["applications"] = [partial]
        with patch.object(supports, "check_causality", return_value=("matched", [])) as callback:
            report = supports.compare(rows, reference_directory=self.directory, pins=self.pins)
        self.assertEqual(63, callback.call_count)
        self.assertTrue(report["root_complete"])
        self.assertEqual({"unavailable": 1, "matched": 63}, report["causal_counts"])
        self.assertEqual(64, report["causal_denominator"])
        self.assertEqual([partial], report["rows"][0]["actual"]["observation"]["retained"]["applications"])
        self.assertIn("partial causal facts", report["rows"][0]["problems"][0])
        self.assertFalse(report["causal_complete"] or report["complete"])

    def test_unverified_pending_projection_is_explicitly_unsupported(self):
        index = next(i for i, row in enumerate(self.rows) if row["observation"]["outcome"]["kind"] == "pending")
        for identity in [{}, primary.builtin("Text"), {"member": "Result", "receiver": {}}]:
            rows = copy.deepcopy(self.rows)
            rows[index]["observation"]["outcome"]["resolved_identity"] = identity
            report = self.compare(rows)
            self.assertEqual("unsupported", report["rows"][index]["root_status"])
            self.assertFalse(report["complete"])

    def test_old_pending_placeholder_is_unavailable_and_wrong_family_is_invalid(self):
        index = next(i for i, row in enumerate(self.rows) if row["observation"]["outcome"]["kind"] == "pending")
        rows = copy.deepcopy(self.rows)
        rows[index]["observation"]["outcome"]["resolved_identity"] = {
            "member": "Result", "receiver": {"unavailable": "term identity is outside the source adapter"}}
        report = self.compare(rows)
        self.assertEqual("unavailable", report["rows"][index]["root_status"])
        self.assertEqual("unavailable", report["rows"][index]["causal_status"])
        rows = copy.deepcopy(self.rows)
        rows[index]["observation"]["outcome"]["resolved_identity"]["receiver"]["pending_application"]["family"][0] = "wrong-family"
        report = self.compare(rows)
        self.assertEqual("invalid", report["rows"][index]["root_status"])
        self.assertFalse(report["complete"])

    def test_current_caller_and_authored_anchors_cannot_be_interchanged(self):
        for index in (4, 5, 6, 40, 53, 54):
            rows = copy.deepcopy(self.rows)
            outcome = rows[index]["observation"]["outcome"]
            outcome["column"] -= 1
            rows[index]["diagnostics"][0][4] = outcome["column"]
            report = self.compare(rows)
            self.assertEqual("invalid", report["rows"][index]["root_status"])
            self.assertIn("source anchor", report["rows"][index]["problems"][0])
        rows = copy.deepcopy(self.rows)
        rows[5]["observation"]["outcome"]["line"] = rows[6]["observation"]["outcome"]["line"]
        rows[5]["diagnostics"][0][3] = rows[6]["diagnostics"][0][3]
        self.assertEqual("invalid", self.compare(rows)["rows"][5]["root_status"])

    def test_setup_and_warm_diagnostics_remain_in_report(self):
        setup = {"setup": 0, "diagnostics": [["E_SETUP", "synthetic", "file", 1, 1]]}
        report = self.compare(self.rows + [setup])
        self.assertEqual([setup], report["native_setup"])
        self.assertFalse(report["root_complete"] or report["complete"])
        self.assertEqual([], report["rows"][4]["reference"]["diagnostics_delta"])
        self.assertEqual("E_TEMPLATE_REQUIREMENT", report["rows"][4]["reference"]["diagnostics"][0]["code"])
        self.raw[2]["initial_diagnostics"] = self.raw[7]["diagnostics"]
        self.save_reference()
        self.assertFalse(self.compare(self.rows)["complete"])

    def test_fixture_reference_and_expected_map_pins_are_authoritative(self):
        for name in supports.PINS:
            path = self.directory / name
            original = path.read_bytes()
            path.write_bytes(original + b" ")
            with self.assertRaisesRegex(ValueError, "pin differs"):
                supports.load_reference(self.directory, pins=self.pins)
            path.write_bytes(original)
        wrong_fixture = self.directory / "fixture.json"
        wrong_fixture.write_bytes(supports.FIXTURES.read_bytes() + b" ")
        with patch.object(supports, "FIXTURES", wrong_fixture), self.assertRaisesRegex(ValueError, "fixture was modified"):
            supports.prepare()
        rewritten = copy.deepcopy(self.reference)
        rewritten["rows"].pop()
        with self.assertRaisesRegex(ValueError, "bundle was modified"):
            self.compare(self.rows, reference=rewritten)

    def test_reviewed_pins_do_not_allow_source_order_type_or_decision_rewrites(self):
        original = copy.deepcopy(self.raw)
        for index, field, value in [(1, "source", "module Changed {}"), (2, "order", ["Wrong"]),
                                    (3, "session", True), (3, "index", True), (3, "query", "YesPeer"),
                                    (3, "obligations", {})]:
            self.raw = copy.deepcopy(original)
            self.raw[index][field] = value
            self.save_reference()
            with self.assertRaises(ValueError):
                supports.load_reference(self.directory, pins=self.pins)
        self.raw = original
        self.map["rows"][30]["decision"] = "D-20"  # The inherited Flag=false result is an ordinary match.
        self.save_reference()
        with self.assertRaisesRegex(ValueError, "different request"):
            supports.load_reference(self.directory, pins=self.pins)

    def test_strict_json_and_cli_preserve_malformed_observations(self):
        path, report_path = self.directory / "bad.jsonl", self.directory / "report.json"
        path.write_text('{"index":0,"index":1}\n{"index":NaN}\n{"index":1e999}\nnull\n{"index":\n')
        rows = supports.read_results(path)
        self.assertEqual([1, 2, 3, 5], [row["invalid_line"] for row in rows if isinstance(row, dict)])
        with patch.object(supports, "load_reference", return_value=self.reference), patch("sys.stdout", new_callable=io.StringIO):
            self.assertEqual(1, supports.main(["compare", str(path), str(report_path)]))
        report = supports.loads(report_path.read_text())
        self.assertEqual({"missing": 64}, report["root_counts"])
        self.assertEqual(5, len(report["instrument_errors"]))
        self.assertEqual('{"index":0,"index":1}', report["instrument_errors"][0]["actual"]["raw"])


if __name__ == "__main__":
    unittest.main()
