"""Instrument integrity, using invented programs and capture records only."""
import copy
import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from tools import template_contextual as contextual


def identity(kind="builtin_type", name="Integer"):
    return [f"<virtual>/test.garns:0:{kind}:{name}", [], False, [], [], None]


def record(index=0):
    return {"program": index, "file": "<virtual>/test.garns", "node": ["type_ref", 0, 1],
            "scope": ["file", "<virtual>/test.garns"], "purpose": "type", "test": f"test_{index}",
            "env": [], "frames": [identity("module", "Caller")], "speculating": False,
            "opener": None, "openers": [], "permission_events": 0, "touched": ["select"],
            "result": identity(), "diagnostics": [], "selection_trace": [], "candidate_rejections": []}


class ContextualInstrumentTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        root = self.root = Path(self.directory.name)
        records = [record(0), record(1), record(2)]
        records[2]["result"] = identity("parameter", "T")
        programs = {"programs": [{"index": i, "files": [{"path": "/virtual/test.garns",
                     "source": "module Example {}"}]} for i in range(3)]}
        (root / "capture-programs.json").write_text(json.dumps(programs))
        (root / "capture-records.jsonl").write_text("".join(json.dumps(r) + "\n" for r in records))
        (root / "capture-events.jsonl").write_text("")
        (root / "gate-a-population.tsv").write_text("line\tpart\ttest\n1\t4\ttest_0\n3\t3\ttest_2\n")
        self.pins = {name: hashlib.sha256((root / name).read_bytes()).hexdigest() for name in contextual.PINS}
        self.batch = contextual.prepare(root, self.pins)
        self.results = [{"index": q["index"], "request_sha256": q["request_sha256"],
                         "execution": "source-operation", "observed": copy.deepcopy(q["expected"])}
                        for q in self.batch["queries"]]

    def compare(self, batch, results, amendments=()):
        return contextual.compare(batch, results, amendments, capture=self.root, pins=self.pins)

    def test_manifest_lines_are_one_based_and_keep_sparse_indices(self):
        self.assertEqual([0, 2], [q["index"] for q in self.batch["queries"]])
        self.assertEqual([0, 2], [p["index"] for p in self.batch["programs"]])
        self.assertEqual("pending", self.batch["queries"][1]["expected"]["outcome"]["kind"])
        self.assertEqual(self.batch, contextual.prepare(self.root, self.pins))

    def test_capture_modification_is_rejected_before_preparation(self):
        with (self.root / "capture-events.jsonl").open("a") as target:
            target.write("{}\n")
        with self.assertRaisesRegex(ValueError, "hash differs"):
            contextual.prepare(self.root, self.pins)

    def test_manifest_duplicate_and_test_identity_are_checked(self):
        for manifest in ("line\tpart\ttest\n1\t4\ttest_0\n1\t4\ttest_0\n",
                         "line\tpart\ttest\n1\t4\twrong_test\n"):
            (self.root / "gate-a-population.tsv").write_text(manifest)
            pins = {**self.pins, "gate-a-population.tsv": hashlib.sha256(manifest.encode()).hexdigest()}
            with self.assertRaises(ValueError):
                contextual.prepare(self.root, pins)

    def test_result_order_does_not_change_comparison(self):
        first = self.compare(self.batch, self.results)
        second = self.compare(self.batch, list(reversed(self.results)))
        self.assertEqual(first, second)
        self.assertEqual({"matched": 2}, first["counts"])
        self.assertTrue(first["complete"])

    def test_dropped_result_is_not_removed_from_denominator(self):
        report = self.compare(self.batch, self.results[:1])
        self.assertEqual(2, report["denominator"])
        self.assertEqual({"matched": 1, "missing": 1}, report["counts"])
        self.assertFalse(report["complete"])

    def test_unavailable_is_never_a_match(self):
        row = {key: self.results[0][key] for key in ("index", "request_sha256")}
        row["unavailable"] = "binding-use observer unavailable"
        report = self.compare(self.batch, [row, self.results[1]])
        self.assertEqual(1, report["counts"]["unavailable"])
        self.assertFalse(report["complete"])

    def test_duplicate_or_extra_result_is_an_instrument_error(self):
        for extra in (self.results[0], {"index": 100}):
            report = self.compare(self.batch, self.results + [extra])
            self.assertFalse(report["complete"])
            self.assertEqual(1, len(report["instrument_errors"]))

    def test_empty_environment_replay_is_not_accepted_as_contextual(self):
        self.results[0]["execution"] = "plain-node"
        report = self.compare(self.batch, self.results)
        self.assertEqual(1, report["counts"]["invalid"])
        self.assertFalse(report["complete"])

    def test_absent_observation_fields_differ_from_empty_lists(self):
        del self.results[0]["observed"]["rejections"]
        report = self.compare(self.batch, self.results)
        self.assertEqual(["rejections"], report["rows"][0]["differences"])
        self.assertFalse(report["complete"])

    def test_changed_outcome_candidate_reason_permission_and_diagnostic_are_detected(self):
        replacements = {"outcome": {"kind": "hard", "exception": "StopResolution"}, "selections": [{"selected": "Other"}],
                        "rejections": [{"stage": "admission", "reason": "wrong"}],
                        "permissions": [{"decision": True}], "diagnostics": [{"code": "E_MEMBER"}]}
        for key, changed in replacements.items():
            with self.subTest(key=key):
                results = copy.deepcopy(self.results)
                results[0]["observed"][key] = changed
                report = self.compare(self.batch, results)
                self.assertIn(key, report["rows"][0]["differences"])
                self.assertFalse(report["complete"])

    def test_stale_context_digest_and_edited_batch_are_rejected(self):
        self.results[0]["request_sha256"] = "another caller"
        self.assertFalse(self.compare(self.batch, self.results)["complete"])
        for field in ("expected", "context"):
            batch = copy.deepcopy(self.batch)
            batch["queries"][0][field] = {}
            with self.assertRaisesRegex(ValueError, "modified"):
                self.compare(batch, self.results)

    def test_deleted_population_and_self_consistent_reference_rewrite_are_rejected(self):
        batch = copy.deepcopy(self.batch)
        batch["queries"] = []
        with self.assertRaisesRegex(ValueError, "modified"):
            self.compare(batch, [])
        batch = copy.deepcopy(self.batch)
        query = batch["queries"][0]
        query["reference"]["record"]["result"] = None
        query["expected"] = contextual.normalize(query["reference"]["record"], [])
        self.results[0]["observed"] = query["expected"]
        with self.assertRaisesRegex(ValueError, "modified"):
            self.compare(batch, self.results)

    def test_unknown_deferral_service_and_null_expected_fields_are_rejected(self):
        amendment = self.amendment("D-26")
        amendment["deferred"] = {"phase": 5, "service": "anything", "row": "not-a-ledger-row"}
        with self.assertRaisesRegex(ValueError, "later-phase"):
            self.compare(self.batch, self.results[1:], [amendment])
        amendment = self.amendment()
        amendment["expected"] = dict.fromkeys(self.results[0]["observed"])
        self.results[0]["observed"] = amendment["expected"]
        with self.assertRaisesRegex(ValueError, "invalid expected"):
            self.compare(self.batch, self.results, [amendment])

    def test_reference_default_reason_does_not_distinguish_admission_and_replay(self):
        entry = {"kind": "substitution", "reason": "substituted candidate requirement does not match",
                 "family": "Family", "candidate": "Candidate"}
        self.assertEqual("substitution", contextual.rejection(entry, [])["stage"])

    def test_nonpermitting_frame_does_not_claim_a_body_boundary(self):
        event = {"frames": [[False, "current"]], "dependence": [], "candidate": None,
                 "decision": False, "code": "E_MEMBER", "failure": None, "tokens": 1,
                 "speculating": True, "openers": ["select"]}
        self.assertEqual("non-permitting", contextual.permission(event)["boundary"])

    def test_malformed_rows_keep_the_denominator_and_report_instrument_errors(self):
        report = self.compare(self.batch, [None, [], {"index": []}, {"index": True}])
        self.assertEqual(2, report["denominator"])
        self.assertEqual({"missing": 2}, report["counts"])
        self.assertEqual(4, len(report["instrument_errors"]))
        self.assertFalse(report["complete"])
        path = self.root / "malformed-results.jsonl"
        path.write_text("{broken\nnull\n")
        self.assertEqual([{"invalid_line": 1}, None], contextual.read_rows(path, strict=False))

    def test_unknown_exception_and_null_result_cannot_be_accepted_observations(self):
        for replacement in ({"kind": "exception", "exception": "RuntimeError"},
                            {"kind": "hard", "exception": "RuntimeError"},
                            {"kind": []},
                            {"kind": "success", "identity": ["recursive"]},
                            {"kind": "success", "identity": None}):
            self.results[0]["observed"]["outcome"] = replacement
            report = self.compare(self.batch, self.results)
            self.assertEqual(1, report["counts"]["invalid"])
            self.assertFalse(report["complete"])

    def test_constant_payload_is_not_mistaken_for_a_parameter_symbol(self):
        value = identity()
        value[0] = "constant:('text', 'something:parameter:x')"
        self.assertFalse(contextual.dependent(value))

    def amendment(self, decision="D-20"):
        query = self.batch["queries"][0]
        return {"index": 0, "request_sha256": query["request_sha256"], "decision": decision,
                "reason": "unknown guard may change the winner", "evidence": "synthetic pending-guard case"}

    def test_approved_expectation_does_not_overwrite_reference_or_bless_actual(self):
        amendment = self.amendment()
        amendment["expected"] = copy.deepcopy(self.results[0]["observed"])
        amendment["expected"]["outcome"] = {"kind": "pending", "identity": identity("parameter", "T")}
        before = copy.deepcopy(self.batch)
        self.assertFalse(self.compare(self.batch, self.results, [amendment])["complete"])
        self.results[0]["observed"] = copy.deepcopy(amendment["expected"])
        report = self.compare(self.batch, self.results, [amendment])
        self.assertEqual({"approved-difference": 1, "matched": 1}, report["counts"])
        self.assertEqual(before, self.batch)

    def test_deferral_retains_actual_missing_state_and_denominator(self):
        amendment = self.amendment("D-26")
        amendment["deferred"] = {"phase": 5, "service": "inherited-ambiguity", "row": "P3-203"}
        report = self.compare(self.batch, self.results[1:], [amendment])
        self.assertEqual(2, report["denominator"])
        self.assertEqual({"deferred": 1, "matched": 1}, report["counts"])
        self.assertEqual("missing", report["rows"][0]["status"])
        self.results[0]["request_sha256"] = "stale"
        self.assertFalse(self.compare(self.batch, self.results, [amendment])["complete"])

    def test_unknown_decision_and_partial_expected_override_are_rejected(self):
        amendment = self.amendment("D-999")
        amendment["expected"] = self.results[0]["observed"]
        with self.assertRaises(ValueError):
            self.compare(self.batch, self.results, [amendment])
        amendment.update(decision="D-20", expected={})
        with self.assertRaises(ValueError):
            self.compare(self.batch, self.results, [amendment])

    def test_setup_diagnostics_are_separate_and_never_waived(self):
        setup = {"program": 0, "setup": [{"code": "E_DUPLICATE_SPECIALIZATION"}]}
        report = self.compare(self.batch, [setup] + self.results)
        self.assertEqual([setup], report["setup_diagnostics"])
        self.assertIn("not been waived", report["setup_acceptance"])
        self.assertEqual(2, report["denominator"])

    def test_malformed_permission_boundary_is_retained_as_invalid(self):
        permission = {"decision": False, "code": "E_MEMBER", "failure": "missing",
                      "boundary": [], "dependence": False, "frames": [], "tokens": 0,
                      "speculating": False, "candidate": None, "openers": []}
        self.results[0]["observed"]["permissions"] = [permission]
        report = self.compare(self.batch, self.results)
        self.assertEqual(2, report["denominator"])
        self.assertEqual("invalid", report["rows"][0]["status"])
        self.assertEqual(permission, report["rows"][0]["actual"]["observed"]["permissions"][0])

    def test_json_booleans_cannot_be_replaced_by_equal_python_integers(self):
        batch = copy.deepcopy(self.batch)
        batch["queries"][0]["context"]["speculating"] = 0
        with self.assertRaises(ValueError):
            self.compare(batch, self.results)
        self.results[0]["observed"]["outcome"]["identity"][2] = 0
        report = self.compare(self.batch, self.results)
        self.assertEqual("invalid", report["rows"][0]["status"])


if __name__ == "__main__":
    unittest.main()
