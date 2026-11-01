"""Adversarial checks for requirement reachability, causes and lexical context."""
import copy
import json
from pathlib import Path
import unittest

from tools import template_primary_invariants as checks


class PrimaryInvariantTests(unittest.TestCase):
    def setUp(self):
        cases = json.loads((Path(__file__).parent / "fixtures/template_primary_cases.json").read_text())
        source = next(case["source"] for case in cases if case["name"] == "primary-only-false")
        self.request = {"case": "primary-only-false", "alias": "First", "files": [{"stable": "<fixture>/p.garns", "source": source}]}
        expected = checks.model(self.request)
        lineage = [{"role": role, "owner": owner, "visible": expected["visible"] if i == 0 else []}
                   for i, (role, owner) in enumerate(expected["scope_owners"])]
        context = {"source": None, "environment": expected["environment"],
                   "environment_layer_order": "inner-to-outer", "environment_layers": expected["layers"],
                   "scope": {"owner": expected["owner"], "visible": expected["visible"], "lineage": lineage}}
        entry = {"phase": "entry", "outcome": "absent", "reached": False, "cause": None,
                 "failure": None, "obligations": [], "context": context, "cause_scope": "retained-requirement-cause"}
        fallback = copy.deepcopy(entry)
        fallback.update(phase="fallback", outcome="false", reached=True, cause=0)
        fallback["context"]["source"] = expected["clauses"]["fallback"]["source"]
        self.observation = {"retained": {"recipes": [{"kind": "closed"}], "applications": [{
            "application": {"family": expected["family"], "arguments": expected["inputs"]}, "candidates": [],
            "requirements": {"entry": entry, "fallback": fallback}, "failure_cause": {"kind": "primary-requirement"}}]},
            "work": {"entry_requirements": 0, "fallback_requirements": 1,
                     "core": {name: 0 for name in ("lookups", "provenance", "files_linked", "ancestry", "bindings", "pack_lookups", "specialization_nodes")}},
            "observer_work_unchanged": True}

    def record(self, observation, phase="fallback"):
        return observation["retained"]["applications"][0]["requirements"][phase]

    def test_independent_false_requirement_has_a_closed_cause(self):
        self.assertEqual(("matched", []), checks.check(self.request, self.observation))
        changed = copy.deepcopy(self.observation)
        uid = checks.model(self.request)["formals"]["N"]
        changed["retained"]["recipes"][0] = {"kind": "input", "path": [["root", uid]], "facet": "value"}
        with self.assertRaises(ValueError):
            checks.check(self.request, changed)

    def test_absent_unreached_and_false_cannot_be_interchanged(self):
        for field, value in [("outcome", "true"), ("outcome", "unreached"), ("reached", False), ("reached", 1), ("cause", None)]:
            changed = copy.deepcopy(self.observation)
            self.record(changed)[field] = value
            with self.assertRaises(ValueError):
                checks.check(self.request, changed)
        changed = copy.deepcopy(self.observation)
        self.record(changed, "entry")["cause"] = 0
        with self.assertRaises(ValueError):
            checks.check(self.request, changed)

    def test_owner_bindings_source_and_failure_attribution_remain_distinct(self):
        for kind in ("bindings", "owner", "source", "failure"):
            changed = copy.deepcopy(self.observation)
            context = self.record(changed)["context"]
            if kind == "bindings":
                context["environment"] = []
            elif kind == "owner":
                context["environment_layers"][0]["owner"] = "wrong-owner"
            elif kind == "source":
                context["source"]["node"][1] += 1
            else:
                changed["retained"]["applications"][0]["failure_cause"]["kind"] = "entry-requirement"
            with self.assertRaises(ValueError):
                checks.check(self.request, changed)

    def test_extra_evaluation_missing_records_and_observer_work_are_not_accepted(self):
        for kind in ("work", "record", "observer", "candidates", "obligations", "core"):
            changed = copy.deepcopy(self.observation)
            if kind == "work":
                changed["work"]["fallback_requirements"] = 2
            elif kind == "record":
                changed["retained"]["applications"] = []
            elif kind == "candidates":
                changed["retained"]["applications"][0]["candidates"] = {}
            elif kind == "obligations":
                self.record(changed)["obligations"] = {}
            elif kind == "core":
                changed["work"]["core"].pop("provenance")
            else:
                changed["observer_work_unchanged"] = False
            with self.assertRaises(ValueError):
                checks.check(self.request, changed)

    def test_application_family_cannot_be_dropped_or_changed(self):
        for family in (None, "wrong-family", ["wrong-family", [], False, [], [], None]):
            changed = copy.deepcopy(self.observation)
            application = changed["retained"]["applications"][0]["application"]
            if family is None:
                del application["family"]
            else:
                application["family"] = family
            with self.assertRaises(ValueError):
                checks.check(self.request, changed)

    def test_rejected_candidate_cause_and_identity_are_required(self):
        cases = json.loads((Path(__file__).parent / "fixtures/template_primary_cases.json").read_text())
        source = next(case["source"] for case in cases if case["name"] == "exhausted-primary-false")
        expected = checks.model({"case": "exhausted-primary-false", "alias": "First",
                                 "files": [{"stable": "<fixture>/p.garns", "source": source}]})
        nodes = [{"kind": "input", "path": [["root", expected["formals"]["N"]]], "facet": "value"},
                 {"kind": "closed"}]
        candidate = {"candidate": expected["candidates"][0]["uid"], "cause": 0, "failure": None,
                     "outcome": "rejected", "stage": "guard", "reason": "guard-false",
                     "needed_for_choice": True, "obligations": [], "defaults": [], "cause_scope": "retained-final-cause"}
        checks.check_candidates([candidate], 1, nodes, expected)
        for field, value in [("cause", None), ("cause", 1), ("candidate", "wrong-candidate"),
                             ("stage", "viable"), ("needed_for_choice", 1), ("defaults", {}),
                             ("obligations", {}), ("cause_scope", "unavailable")]:
            changed = dict(candidate, **{field: value})
            with self.assertRaises(ValueError):
                checks.check_candidates([changed], 1, nodes, expected)

    def test_hard_candidate_failure_must_keep_its_authored_location(self):
        cases = json.loads((Path(__file__).parent / "fixtures/template_primary_cases.json").read_text())
        source = next(case["source"] for case in cases if case["name"] == "unknown-entry-hard-default")
        expected = checks.model({"case": "unknown-entry-hard-default", "alias": "Open",
                                 "files": [{"stable": "<fixture>/p.garns", "source": source}]})
        candidate = {"candidate": expected["candidates"][0]["uid"], "cause": 0,
                     "failure": {"code": "E_NAME", "origin": "authored", "file": "<fixture>/p.garns", "line": 3, "column": 62},
                     "outcome": "hard", "stage": "admission-or-default", "reason": "E_NAME",
                     "needed_for_choice": True, "obligations": [], "defaults": [], "cause_scope": "retained-final-cause"}
        nodes = [{"kind": "closed"}]
        checks.check_candidates([candidate], 1, nodes, expected)
        for field, value in [("origin", "current-caller"), ("file", "wrong-file"), ("line", 999), ("column", 999)]:
            changed = copy.deepcopy(candidate)
            changed["failure"][field] = value
            with self.assertRaises(ValueError):
                checks.check_candidates([changed], 1, nodes, expected)

    def test_legacy_projection_cannot_discard_a_bound_outer_flag(self):
        cases = json.loads((Path(__file__).parent / "fixtures/template_primary_cases.json").read_text())
        source = next(case["source"] for case in cases if case["name"] == "unknown-entry-viable")
        expected = checks.model({"case": "unknown-entry-viable", "alias": "Yes",
                                 "files": [{"stable": "<fixture>/p.garns", "source": source}]})
        checks.check_application({"family": expected["family"], "arguments": expected["inputs"]}, expected)
        incorrect = [expected["owner"], [], False, expected["primary_bindings"], expected["inputs"], None]
        with self.assertRaises(ValueError):
            checks.check_application(incorrect, expected)


if __name__ == "__main__":
    unittest.main()
