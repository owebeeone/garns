"""Source-operation observer integrity using a small invented observation."""
import copy
from pathlib import Path
import tempfile
import unittest

from tools import template_contextual as contextual
from tools import template_historical_contexts as historical


def fixture():
    file = "<virtual>/test.garns"
    source = "module F[type T]; specialize module F[Text] {} create F[Text] as ok"
    primary, selected, formal = f"{file}:0:module:F", f"{file}:18:module:F", f"{file}:9:parameter:T"
    argument = ["<builtin>:0:builtin_type:Text", [], False, [], [], None]
    identity = [selected, [], False, [], [argument], None]
    application = [selected, [], False, [[formal, argument]], [argument], None]
    target = {"file": file, "node": ["type_ref", 54, 61], "scope": ["file", file], "purpose": "instantiate"}
    context = {"env": [], "frames": [[f"{file}:47:instance:ok", [], False, [], [], None]], "speculating": False, "opener": None, "openers": []}
    planned = {"files": [{"path": "\\virtual\\test.garns", "stable": file, "source": source}]}
    cause = {"path": [["root", formal]], "facet": "value"}
    candidate = {"candidate": selected, "record_ordinal": 0, "status": "viable", "stage": "viable", "failure": None,
                 "matched": True, "match_reason": None, "reason_available": True,
                 "requires_replay": False, "deferred": [], "captures": [], "matching_causes": [cause], "needed_for_choice": True}
    observation = {"historical_operation": {"schema": "garns-historical-create-target-v1", "operation": "create-target",
                   "executed": "authored-target-resolution-only", "frame_effect": "inert-top-level-instance-proved-by-admitted-source-shape",
                   "history": "cold-registration-then-unique-create-target", "target": target, "context": context},
                   "schema": "garns-source-selection-v1", "execution": "authored-source-entry",
                   "context": {"initial_environment": "empty", "nested_binding_uses": "established-by-source-execution", "historical_context_replay": True},
                   "source": {"files": planned["files"], **{key: copy.deepcopy(target[key]) for key in ("file", "node", "scope")}}, "observer_work_unchanged": True, "records_before": 0, "records_after": 1,
                   "outcome": {"kind": "success", "identity": identity, "resolved_identity": application},
                   "decisions": [{"primary": primary, "application": application, "outcome": {"kind": "selected", "selected": selected}, "candidates": [candidate]}],
                   "retained": {"applications": [{"application": application, "execution_complete": True, "candidates": [{"outcome": "viable", "defaults": [], "obligations": [], "cause": 0}]}],
                                "recipes": [{"kind": "input", **cause}]}}
    retained = observation["retained"]["applications"][0]
    retained.update(reusable=True, contextual_limit=False, failure_cause={"kind": "closed"},
                    requirements={phase: {"phase": phase, "outcome": "absent", "reached": False,
                        "cause": None, "failure": None, "obligations": [],
                        "context": {"source": None, "environment": [[formal, argument]], "scope": {"owner": primary}}}
                        for phase in ("entry", "fallback")})
    retained["candidates"][0].update(candidate=selected, stage="viable", reason="accepted",
        cause_scope="retained-final-cause", needed_for_choice=True, failure=None, supports=[])
    query = {"index": 7, "line": 8, "part": 4, "test": "invented", "program": 5, "program_sha256": "invented",
             "target": copy.deepcopy(target), "context": copy.deepcopy(context), "reference": {"record": {"permission_events": 0}, "events": []}, "expected": {}}
    query["request_sha256"] = contextual.digest({k: v for k, v in query.items() if k not in {"reference", "expected"}})
    return query, {"index": 7, "result": identity, "diagnostics": [], "observation": observation}, planned


class HistoricalInstrumentTests(unittest.TestCase):
    def test_context_digest_is_derived_after_verification(self):
        query, row, planned = fixture()
        result = historical.project(query, row, planned)
        self.assertEqual(query["request_sha256"], result["request_sha256"])
        self.assertEqual("source-operation", result["execution"])
        query["request_sha256"] = "must-not-be-echoed"
        self.assertNotEqual(query["request_sha256"], historical.project(query, row, planned)["request_sha256"])

    def test_target_scope_purpose_and_caller_mutations_are_refused(self):
        for field, value in [("node", ["type_ref", 55, 61]), ("scope", ["members", "wrong"]), ("purpose", "type"), ("file", "wrong")]:
            query, row, planned = fixture()
            row["observation"]["historical_operation"]["target"][field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                historical.project(query, row, planned)
        for field, value in [("frames", []), ("frames", [["wrong", [], False, [], [], None]]),
                             ("env", {}), ("env", [["T", "binding"]]), ("speculating", 0),
                             ("opener", ["select"]), ("openers", ["select"])]:
            query, row, planned = fixture()
            row["observation"]["historical_operation"]["context"][field] = value
            with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                historical.project(query, row, planned)

    def test_permission_event_is_never_equated_with_no_permission(self):
        for count, events in [(1, [{}]), (0, [{}]), (1, []), (False, [])]:
            query, row, planned = fixture()
            query["reference"] = {"record": {"permission_events": count}, "events": events}
            with self.subTest(count=count, events=events), self.assertRaises(ValueError):
                historical.project(query, row, planned)

    def test_source_history_and_observer_work_mutations_are_refused(self):
        for field, value in [("records_before", 1), ("records_before", False), ("records_after", 2), ("records_after", True), ("observer_work_unchanged", False),
                             ("source", {"files": []}), ("decisions", [])]:
            query, row, planned = fixture()
            row["observation"][field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                historical.project(query, row, planned)

    def test_contradictory_rows_and_parallel_context_fields_are_refused(self):
        for field, value in [("unavailable", "unsupported"), ("unsupported", True), ("raised", "StopResolution")]:
            query, row, planned = fixture()
            row[field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                historical.project(query, row, planned)
        for route, field, value in [("source", "node", ["type_ref", 0, 1]), ("context", "initial_environment", "nonempty"), ("context", "historical_context_replay", False)]:
            query, row, planned = fixture()
            row["observation"][route][field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                historical.project(query, row, planned)

    def test_causal_input_and_retained_recipe_changes_are_detected_separately(self):
        _, row, planned = fixture()
        self.assertEqual({"matching": "matched", "retained": "matched"}, historical.causal_check(row["observation"], planned))
        for route in ["matching", "retained"]:
            _, row, planned = fixture()
            if route == "matching":
                row["observation"]["decisions"][0]["candidates"][0]["matching_causes"] = []
            else:
                row["observation"]["retained"]["recipes"][0]["facet"] = "kind"
            with self.subTest(route=route), self.assertRaises(ValueError):
                historical.causal_check(row["observation"], planned)

    def test_missing_and_incomplete_retained_records_are_not_empty_success(self):
        _, row, planned = fixture()
        row["observation"]["retained"]["applications"] = []
        self.assertEqual("unavailable", historical.causal_check(row["observation"], planned)["retained"])
        _, row, planned = fixture()
        row["observation"]["retained"]["applications"][0]["execution_complete"] = False
        with self.assertRaises(ValueError):
            historical.causal_check(row["observation"], planned)

    def test_semantic_body_bindings_and_retained_identity_cannot_disappear(self):
        query, row, planned = fixture()
        row["observation"]["decisions"][0]["application"][3] = []
        with self.assertRaisesRegex(ValueError, "body bindings"):
            historical.project(query, row, planned)
        _, row, planned = fixture()
        row["observation"]["retained"]["applications"][0]["application"] = "wrong"
        with self.assertRaisesRegex(ValueError, "application identity"):
            historical.causal_check(row["observation"], planned)

    def test_retained_identity_status_and_extra_effects_are_not_accepted(self):
        for field, value in [("candidate", "wrong"), ("failure", {"code": "E_NAME"}),
                             ("needed_for_choice", False), ("cause_scope", "unavailable"),
                             ("supports", [{"unavailable": "unsupported"}]), ("stage", "guard")]:
            _, row, planned = fixture()
            row["observation"]["retained"]["applications"][0]["candidates"][0][field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                historical.causal_check(row["observation"], planned)
        for field, value in [("contextual_limit", True), ("reusable", False),
                             ("failure_cause", {"kind": "unavailable"})]:
            _, row, planned = fixture()
            row["observation"]["retained"]["applications"][0][field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                historical.causal_check(row["observation"], planned)
        _, row, planned = fixture()
        row["observation"]["retained"]["applications"][0]["requirements"]["entry"]["outcome"] = "pending"
        with self.assertRaises(ValueError):
            historical.causal_check(row["observation"], planned)
        for value in ({}, ""):
            _, row, planned = fixture()
            row["observation"]["retained"]["applications"] = value
            with self.subTest(value=value), self.assertRaises(ValueError):
                historical.causal_check(row["observation"], planned)

    def test_recipe_sharing_and_cycle_validation(self):
        _, row, planned = fixture()
        recipes = row["observation"]["retained"]["recipes"]
        recipes.append({"kind": "join", "left": 0, "right": 0})
        row["observation"]["retained"]["applications"][0]["candidates"][0]["cause"] = 1
        self.assertEqual("matched", historical.causal_check(row["observation"], planned)["retained"])
        recipes[1]["right"] = 1
        with self.assertRaisesRegex(ValueError, "cyclic"):
            historical.causal_check(row["observation"], planned)

    def test_source_aliases_are_derived_from_capture_path(self):
        self.assertEqual("<virtual>/test.garns", historical.source_path("\\virtual\\test.garns"))
        self.assertEqual("<root>/a.garns", historical.source_path("D:\\projects\\limbo\\garns-ref-capture\\a.garns"))
        with self.assertRaises(ValueError):
            historical.source_path("elsewhere/a.garns")

    def test_malformed_and_duplicate_key_json_retains_raw_input(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "rows.jsonl"
            path.write_text('{invalid\n{"index":1,"index":2}\n')
            rows = historical.read_results(path)
        self.assertEqual([1, 2], [row["invalid_line"] for row in rows])
        self.assertEqual('{invalid', rows[0]["raw"])
        self.assertEqual('{"index":1,"index":2}', rows[1]["raw"])


if __name__ == "__main__":
    unittest.main()
