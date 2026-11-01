"""Synthetic concept root/direct comparison and evidence-integrity regressions."""
import copy
import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from tools import template_concept_contexts as concepts


CORE = {"lookups", "provenance", "files_linked", "ancestry", "bindings", "pack_lookups", "specialization_nodes"}
DEFAULT_REUSE = object()


def hard_anchor(request):
    """Locate authored diagnostic sites without consulting captured results."""
    source, case, alias = request["files"][0]["source"], request["case"], request["alias"]
    if case == "ambient-pending-body":
        position = source.index("MissingBody")
    elif case == "authored-concept-body-error":
        position = source.index("N + 1 > 0")
    elif case == "truth-versus-validity-causes":
        start = (source.index("supports(ValidParent[K].Missing)") if alias == "ValidConsumer"
                 else source.index(f"alias {alias}="))
        position = source.index(".Missing", start)
    else:
        raise AssertionError("source has no reviewed hard diagnostic")
    return {"line": source.count("\n", 0, position) + 1,
            "column": position - source.rfind("\n", 0, position)}


def reference_outcome(wanted, request):
    if wanted["kind"] == "hard":
        return {"kind": "hard", "exception": "StopResolution", "message": "synthetic failure",
                "reported_codes": wanted["codes"]}
    if wanted["kind"] == "pending":
        # A Python success is retained literally; its identity does not imply pending.
        return {"kind": "success", "identity": [request["query"]["entry_alias"], [], False, [], [], None]}
    if "constant" in wanted:
        value = wanted["constant"]["value"]
        return {"kind": "success", "identity": [f"constant:('boolean', {value})", [], False, [], [], None],
                "constant": copy.deepcopy(wanted["constant"])}
    return {"kind": "success", "identity": concepts.builtin(wanted["builtin"])}


class ConceptContextTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)
        self.batch, self.requests = concepts.prepare()
        self.fixtures = {case["name"]: case for case in concepts.cases()}
        self.raw = [{"setup_mode": "link-and-register-only", "reference_commit": "synthetic-test",
                     "python": "synthetic", "reference_files": {}}]
        index, session = 0, 0
        for case in self.fixtures.values():
            self.raw.append({"case": case["name"], "source": case["source"], "rust_test": case["rust_test"],
                             "source_sha256": hashlib.sha256(case["source"].encode()).hexdigest()})
            for order in case["orders"]:
                self.raw.append({"case": case["name"], "session": session, "order": order, "initial_diagnostics": []})
                for alias in order:
                    wanted = case["direct_outcomes"][alias]
                    diagnostics = ([{"code": wanted["codes"][0], "message": "synthetic failure",
                                     "file": "<reference>/fixture.garns", "line": 1, "column": 1}]
                                   if wanted["kind"] == "hard" else [])
                    self.raw.append({"index": index, "session": session, "case": case["name"], "query": alias,
                                     "outcome": reference_outcome(wanted, self.requests[index]),
                                     "diagnostics": diagnostics, "diagnostics_delta": [], "obligations": [],
                                     "new_obligations": 0, "selection_trace": [], "candidate_rejections": []})
                    index += 1
                session += 1
        self.save_reference()
        self.reference = concepts.load_reference(self.directory, pins=self.pins)
        self.rows = [self.native_row(request) for request in self.requests]

    def save_reference(self):
        path = self.directory / "reference-entry.jsonl"
        path.write_text("".join(json.dumps(row) + "\n" for row in self.raw))
        self.pins = {path.name: hashlib.sha256(path.read_bytes()).hexdigest()}

    def native_row(self, request):
        wanted = self.fixtures[request["case"]]["direct_outcomes"][request["alias"]]
        row = {"index": request["query"]["index"]}
        if wanted["kind"] == "pending":
            return {**row, "unavailable": "synthetic pending projection awaiting reviewed native schema"}
        if wanted["kind"] == "hard":
            outcome = {"kind": "hard", "code": wanted["codes"][0], "file": request["query"]["file"],
                       **hard_anchor(request)}
            row.update(raised="StopResolution", diagnostics=[[outcome["code"], "synthetic failure", outcome["file"],
                                                              outcome["line"], outcome["column"]]])
        else:
            identity = ({"constant": copy.deepcopy(wanted["constant"]), "type": concepts.builtin("Boolean")}
                        if "constant" in wanted else concepts.builtin(wanted["builtin"]))
            outcome = {"kind": "success", "resolved_identity": identity}
            row["plain_identity_unavailable"] = True
        row["observation"] = {"schema": "garns-source-selection-v1", "execution": "authored-source-entry",
            "source": {"program": request["program"], "entry_alias": request["query"]["entry_alias"],
                       "file": request["query"]["file"], "files": request["files"],
                       "node": concepts.source_node(request), "scope": None},
            "context": {"initial_environment": "empty", "nested_binding_uses": "established-by-source-execution",
                        "historical_context_replay": False}, "outcome": outcome, "observer_work_unchanged": True,
            "records_before": 0, "records_after": 0,
            "retained": {"applications": [{"execution_complete": True}]},
            "work": {"core": dict.fromkeys(CORE, 0)}}
        return row

    def valid_reuse(self):
        indices = []
        for program in range(8):
            group = [request for request in self.requests if request["program"] == program]
            indices.extend(request["query"]["index"] for request in group[len(group) // 2:])
        return {"denominator": 42, "matched": 42, "scope": "synthetic bounded reuse",
                "rows": [{"index": index, "status": "matched", "reason": None} for index in indices]}

    def compare(self, rows=None, *, causal=("matched", []), reference=None, reuse=DEFAULT_REUSE):
        reuse = self.valid_reuse() if reuse is DEFAULT_REUSE else reuse
        with patch.object(concepts, "check_causality", return_value=causal), patch.object(concepts, "check_reuse", return_value=reuse):
            return concepts.compare(self.rows if rows is None else rows, reference,
                                    reference_directory=self.directory, pins=self.pins)

    def pending_row(self, request):
        """Construct the two measured forms from source ownership and literal input."""
        source, file = request["files"][0]["source"], request["files"][0]["stable"]

        def uid(marker, kind, name, start=0):
            return f"{file}:{source.index(marker, start)}:{kind}:{name}"

        outer = uid("module Outer", "module", "Outer")
        parent = uid("module Parent", "module", "Parent")
        mid = uid("concept Mid", "concept", "Mid")
        flag = uid("value Flag:", "parameter", "Flag")
        n = uid("value N:", "parameter", "N", source.index("concept Mid"))
        value = uid("alias Value=Mid[1]", "name_alias", "Value")
        result = uid("alias Result=Parent[1].Result", "name_alias", "Result")
        one = {"constant": {"kind": "integer", "value": "1"}, "type": concepts.builtin("Integer")}
        row = copy.deepcopy(self.rows[0])
        row.pop("plain_identity_unavailable")
        row["index"] = request["query"]["index"]
        row["observation"]["source"] = {"program": request["program"], "entry_alias": request["query"]["entry_alias"],
            "file": file, "files": request["files"], "node": concepts.source_node(request), "scope": None}
        if request["alias"] == "OpenValue":
            start = source.index("[1]", source.index("alias Value=Mid[1]"))
            visible = sorted([flag, uid("concept Leaf", "concept", "Leaf"), mid, parent, value, result])
            context = {"source": {"file": file, "node": ["postfix_part", start, start + len("[1]")]},
                "environment": [[n, copy.deepcopy(one)]], "environment_layer_order": "inner-to-outer",
                "environment_layers": [{"owner": mid, "bindings": [[n, copy.deepcopy(one)]]},
                                       {"owner": outer, "bindings": []}, {"owner": None, "bindings": []}],
                "scope": {"owner": value, "visible": [], "lineage": [
                    {"role": "owned", "owner": value, "visible": []},
                    {"role": "owned", "owner": outer, "visible": visible},
                    {"role": "file", "owner": file, "visible": sorted([outer, uid("module Test", "module", "Test")])},
                    {"role": "builtins", "owner": None, "visible": []}]}}
            identity, authored = {"pending_value": context}, [value, [], False, [], [], None]
        else:
            self.assertEqual("Open", request["alias"])
            identity = {"member": "Result", "receiver": {"pending_application": {
                "family": [parent, [], False, [], [], None], "segments": [{"known": [one]}]}}}
            authored = [result, [], False, [], [], None]
        row["result"] = copy.deepcopy(authored)
        row["observation"]["outcome"] = {"kind": "pending", "identity": authored, "resolved_identity": identity}
        return row

    def reference_query(self, index=0):
        return next(row for row in self.raw if type(row.get("index")) is int and row["index"] == index)

    def assert_denominators(self, report):
        self.assertEqual(84, report["denominator"])
        self.assertEqual(84, report["direct_denominator"])
        self.assertEqual(84, report["causal_denominator"])
        self.assertEqual(84, len(report["rows"]))
        for key in ("root_counts", "direct_counts", "causal_counts"):
            self.assertEqual(84, sum(report[key].values()))

    def test_fixed_population_and_three_independent_denominators(self):
        report = self.compare()
        self.assertEqual(4, len(self.fixtures))
        self.assertEqual(8, len(self.batch["programs"]))
        self.assert_denominators(report)
        self.assertEqual({"matched": 76, "unavailable": 8}, report["root_counts"])
        self.assertEqual({"matched": 76, "unavailable": 8}, report["direct_counts"])
        self.assertEqual({"matched": 76, "unavailable": 8}, report["causal_counts"])
        self.assertFalse(report["complete"] or report["full_contextual_parity_complete"])
        self.assertEqual({"denominator": 458, "newly_matched": 0}, report["historical_gate_a"])
        self.assertEqual(report, self.compare(list(reversed(self.rows))))

    def test_prefix_aliases_identify_six_distinct_authored_assignments(self):
        expected = {"OpenValue": (459, "Outer.Value"), "YesValue": (495, "Outer[true].Value"),
                    "NoValue": (536, "Outer[false].Value"), "Open": (577, "Outer.Result"),
                    "Yes": (609, "Outer[true].Result"), "No": (646, "Outer[false].Result")}
        for request in self.requests:
            if request["case"] != "ambient-pending-body":
                continue
            alias, file = request["alias"], request["files"][0]["stable"]
            offset, expression = expected[alias]
            self.assertEqual(f"{file}:{offset}:name_alias:{alias}", request["query"]["entry_alias"])
            start = offset + len(f"alias {alias}=")
            self.assertEqual(["boolean_sequence", start, start + len(expression)], concepts.source_node(request))

    def test_python_and_normative_difference_is_reported_without_approval(self):
        self.reference_query()["outcome"]["constant"]["value"] = False
        self.reference_query()["outcome"]["identity"][0] = "constant:('boolean', False)"
        self.save_reference()
        report = self.compare()
        self.assertEqual("different", report["rows"][0]["root_status"])
        self.assertEqual("matched", report["rows"][0]["direct_status"])
        self.assertEqual("matched", report["rows"][0]["causal_status"])
        self.assertNotIn("approved-difference", report["root_counts"])
        self.assertFalse(report["root_complete"] or report["complete"])
        rows = copy.deepcopy(self.rows)
        rows[0]["observation"]["outcome"]["resolved_identity"]["constant"]["value"] = False
        report = self.compare(rows)
        self.assertEqual("matched", report["rows"][0]["root_status"])
        self.assertEqual("different", report["rows"][0]["direct_status"])
        self.assertFalse(report["direct_complete"] or report["complete"])

    def test_true_and_false_values_are_literal_booleans_with_boolean_type(self):
        for index in (0, 1):
            for bad in (0, 1, "false", None):
                rows = copy.deepcopy(self.rows)
                rows[index]["observation"]["outcome"]["resolved_identity"]["constant"]["value"] = bad
                report = self.compare(rows)
                self.assertEqual("invalid", report["rows"][index]["root_status"])
                self.assertFalse(report["complete"])
        for identity in ({}, {"constant": {"kind": "boolean", "value": False}},
                         {"constant": {"kind": "boolean", "value": False}, "type": concepts.builtin("Integer")}):
            rows = copy.deepcopy(self.rows)
            rows[1]["observation"]["outcome"]["resolved_identity"] = identity
            self.assertEqual("invalid", self.compare(rows)["rows"][1]["root_status"])

    def test_reference_booleans_cannot_be_integers_or_partial_identities(self):
        original = copy.deepcopy(self.raw)
        for value in (0, 1, "true", None):
            self.raw = copy.deepcopy(original)
            self.reference_query()["outcome"]["constant"]["value"] = value
            self.save_reference()
            with self.subTest(value=value), self.assertRaises(ValueError):
                concepts.load_reference(self.directory, pins=self.pins)
        for identity in ([], ["constant:('boolean', True)"], ["x", [], 0, [], [], None]):
            self.raw = copy.deepcopy(original)
            self.reference_query()["outcome"]["identity"] = identity
            self.save_reference()
            with self.subTest(identity=identity), self.assertRaises(ValueError):
                concepts.load_reference(self.directory, pins=self.pins)

    def test_python_pending_requires_an_explicit_dependent_reference(self):
        index = next(i for i, request in enumerate(self.requests) if request["alias"] == "OpenValue")
        self.reference_query(index)["outcome"] = {
            "kind": "pending", "identity": ["<reference>/fixture.garns:0:dependent:Flag", [], False, [], [], None]}
        self.save_reference()
        self.assertEqual({"kind": "pending"}, self.compare()["rows"][index]["python_observed"])
        original = copy.deepcopy(self.raw)
        for identity in (["plain-alias", [], False, [], [], None], [], ["x:dependent:Flag", [], 0, [], [], None]):
            self.raw = copy.deepcopy(original)
            self.reference_query(index)["outcome"]["identity"] = identity
            self.save_reference()
            with self.subTest(identity=identity), self.assertRaises(ValueError):
                concepts.load_reference(self.directory, pins=self.pins)

    def test_native_pending_projection_does_not_infer_unknown_or_concrete_values(self):
        index = next(i for i, request in enumerate(self.requests) if request["alias"] == "OpenValue")
        request = self.requests[index]
        source, file = request["files"][0]["source"], request["files"][0]["stable"]
        baseline = copy.deepcopy(self.rows[0])
        baseline["index"] = index
        baseline["observation"]["source"] = {
            "program": request["program"], "entry_alias": request["query"]["entry_alias"], "file": file,
            "files": request["files"], "node": concepts.source_node(request), "scope": None}
        identity = [f"{file}:{source.index('value Flag:')}:parameter:Flag", [], False, [], [], None]
        baseline["observation"]["outcome"] = {"kind": "pending", "resolved_identity": identity}
        rows = copy.deepcopy(self.rows)
        rows[index] = baseline
        report = self.compare(rows)
        self.assertEqual("unavailable", report["rows"][index]["root_status"])
        self.assertEqual("unavailable", report["rows"][index]["direct_status"])
        self.assertEqual("unavailable", report["rows"][index]["causal_status"])
        for value in ({"unavailable": "synthetic unprojected concept"}, {}, concepts.builtin("Boolean"),
                      {"constant": {"kind": "boolean", "value": False}, "type": concepts.builtin("Boolean")}):
            changed = copy.deepcopy(rows)
            changed[index]["observation"]["outcome"]["resolved_identity"] = value
            result = self.compare(changed)
            self.assertEqual("unavailable", result["rows"][index]["root_status"])
            self.assertEqual("unavailable", result["rows"][index]["direct_status"])
            self.assertFalse(result["complete"])

    def test_measured_pending_forms_preserve_root_direct_and_causal_independence(self):
        rows = copy.deepcopy(self.rows)
        for index, request in enumerate(self.requests):
            if request["case"] == "ambient-pending-body" and request["alias"] in ("Open", "OpenValue"):
                rows[index] = self.pending_row(request)
                if request["alias"] == "OpenValue":
                    self.reference_query(index)["outcome"] = {"kind": "pending", "identity": [
                        "<reference>/fixture.garns:0:dependent:Flag", [], False, [], [], None]}
        self.save_reference()
        report = self.compare(rows, causal=("unsupported", ["synthetic causal evidence absent"]))
        self.assertEqual({"matched": 80, "different": 4}, report["root_counts"])
        self.assertEqual({"matched": 84}, report["direct_counts"])
        self.assertEqual({"unsupported": 84}, report["causal_counts"])
        self.assertTrue(report["direct_complete"])
        self.assertFalse(report["causal_complete"] or report["complete"])
        self.assertEqual([], report["approved_differences"])
        missing = ModuleNotFoundError("synthetic missing helper", name="tools.template_concept_invariants")
        with patch.object(concepts.importlib, "import_module", side_effect=missing):
            missing_report = concepts.compare(rows, reference_directory=self.directory, pins=self.pins)
        self.assertEqual({"matched": 84}, missing_report["direct_counts"])
        self.assertEqual({"unsupported": 84}, missing_report["causal_counts"])
        self.assertFalse(missing_report["complete"])

    def test_pending_value_retains_exact_source_bindings_and_lexical_owners(self):
        index = next(i for i, request in enumerate(self.requests) if request["alias"] == "OpenValue")
        request = self.requests[index]
        baseline = self.pending_row(request)
        source, file = request["files"][0]["source"], request["files"][0]["stable"]
        flag = f"{file}:{source.index('value Flag:')}:parameter:Flag"
        mutations = [lambda ctx: ctx["source"]["node"].__setitem__(1, False),
                     lambda ctx: ctx["source"]["node"].__setitem__(2, ctx["source"]["node"][2] + 1),
                     lambda ctx: ctx["source"]["node"].__setitem__(0, "boolean_sequence"),
                     lambda ctx: ctx["environment"].append([flag, {"constant": {"kind": "boolean", "value": True}, "type": concepts.builtin("Boolean")}]),
                     lambda ctx: ctx["environment"][0].__setitem__(0, flag),
                     lambda ctx: ctx["environment"][0][1]["constant"].__setitem__("value", "2"),
                     lambda ctx: ctx["environment"][0][1].__setitem__("type", concepts.builtin("Boolean")),
                     lambda ctx: ctx["environment_layers"][0].__setitem__("owner", ctx["environment_layers"][1]["owner"]),
                     lambda ctx: ctx.__setitem__("environment_layer_order", "outer-to-inner"),
                     lambda ctx: ctx["scope"]["lineage"].pop(1),
                     lambda ctx: ctx["scope"].__setitem__("visible", [flag]),
                     lambda ctx: ctx["scope"]["lineage"][0].__setitem__("visible", [flag])]
        for mutation in mutations:
            rows = copy.deepcopy(self.rows)
            rows[index] = copy.deepcopy(baseline)
            mutation(rows[index]["observation"]["outcome"]["resolved_identity"]["pending_value"])
            with self.subTest(mutation=mutations.index(mutation)):
                report = self.compare(rows)
                self.assertEqual("invalid", report["rows"][index]["root_status"])
                self.assertEqual("invalid", report["rows"][index]["direct_status"])
                self.assertFalse(report["complete"])

    def test_pending_member_receiver_requires_exact_family_segments_and_member(self):
        index = next(i for i, request in enumerate(self.requests) if request["alias"] == "Open")
        baseline = self.pending_row(self.requests[index])
        mutations = [lambda value: value.__setitem__("member", "Missing"),
                     lambda value: value["receiver"]["pending_application"].__setitem__("segments", []),
                     lambda value: value["receiver"]["pending_application"].__setitem__("segments", True),
                     lambda value: value["receiver"]["pending_application"]["segments"][0].__setitem__("known", []),
                     lambda value: value["receiver"]["pending_application"]["family"].__setitem__(0, "wrong-parent")]
        for mutation in mutations:
            rows = copy.deepcopy(self.rows)
            rows[index] = copy.deepcopy(baseline)
            mutation(rows[index]["observation"]["outcome"]["resolved_identity"])
            with self.subTest(mutation=mutations.index(mutation)):
                self.assertEqual("invalid", self.compare(rows)["rows"][index]["root_status"])

    def test_pending_authored_identities_cannot_agree_on_the_wrong_alias(self):
        for alias in ("Open", "OpenValue"):
            index = next(i for i, request in enumerate(self.requests) if request["alias"] == alias)
            rows = copy.deepcopy(self.rows)
            rows[index] = self.pending_row(self.requests[index])
            rows[index]["result"][0] = "wrong:0:name_alias:Value"
            rows[index]["observation"]["outcome"]["identity"] = copy.deepcopy(rows[index]["result"])
            with self.subTest(alias=alias):
                self.assertEqual("invalid", self.compare(rows)["rows"][index]["root_status"])

    def test_plain_identity_unavailability_and_success_agreement_are_explicit(self):
        for mutate in (lambda row: row.pop("plain_identity_unavailable"),
                       lambda row: row.__setitem__("plain_identity_unavailable", 1),
                       lambda row: row.__setitem__("result", concepts.builtin("Integer")),
                       lambda row: row["observation"]["outcome"].__setitem__("identity", concepts.builtin("Boolean"))):
            rows = copy.deepcopy(self.rows)
            mutate(rows[0])
            self.assertEqual("invalid", self.compare(rows)["rows"][0]["root_status"])
        rows = copy.deepcopy(self.rows)
        rows[0].pop("plain_identity_unavailable")
        rows[0]["result"] = {}
        rows[0]["observation"]["outcome"]["identity"] = {}
        self.assertEqual("invalid", self.compare(rows)["rows"][0]["root_status"])

    def test_source_context_observer_and_core_work_are_strict(self):
        mutations = [lambda row: row["observation"]["source"].update(program=False),
                     lambda row: row["observation"]["source"].update(files=[]),
                     lambda row: row["observation"]["source"].update(node=["boolean_sequence", 0, 1]),
                     lambda row: row["observation"]["source"].update(entry_alias=self.requests[1]["query"]["entry_alias"]),
                     lambda row: row["observation"]["context"].update(historical_context_replay=0),
                     lambda row: row["observation"].update(observer_work_unchanged=1),
                     lambda row: row["observation"]["work"]["core"].pop("lookups"),
                     lambda row: row["observation"]["work"]["core"].update(lookups=False),
                     lambda row: row["observation"]["work"]["core"].update(lookups=-1)]
        for mutation in mutations:
            rows = copy.deepcopy(self.rows)
            mutation(rows[0])
            report = self.compare(rows)
            self.assertEqual("invalid", report["rows"][0]["root_status"])
            self.assertFalse(report["complete"])

    def test_hard_diagnostic_consistency_is_separate_from_normative_source_line(self):
        index = next(i for i, row in enumerate(self.rows) if row.get("raised") == "StopResolution")
        rows = copy.deepcopy(self.rows)
        rows[index]["observation"]["outcome"].update(line=1, column=1)
        rows[index]["diagnostics"][0][3:] = [1, 1]
        report = self.compare(rows)
        self.assertEqual("matched", report["rows"][index]["root_status"])
        self.assertEqual("different", report["rows"][index]["direct_status"])
        rows[index]["diagnostics"][0][0] = "E_OTHER"
        self.assertEqual("invalid", self.compare(rows)["rows"][index]["root_status"])

    def test_same_line_cross_caller_column_cannot_match_normative_location(self):
        first = next(i for i, request in enumerate(self.requests) if request["alias"] == "EvalDirect")
        second = next(i for i, request in enumerate(self.requests) if request["alias"] == "ValidDirect")
        left, right = self.rows[first]["observation"]["outcome"], self.rows[second]["observation"]["outcome"]
        self.assertEqual((106, 204), (left["column"], right["column"]))
        self.assertEqual(left["line"], right["line"])
        rows = copy.deepcopy(self.rows)
        rows[first]["observation"]["outcome"]["column"] = right["column"]
        rows[first]["diagnostics"][0][4] = right["column"]
        report = self.compare(rows)
        self.assertEqual("matched", report["rows"][first]["root_status"])
        self.assertEqual("different", report["rows"][first]["direct_status"])
        self.assertEqual("matched", report["rows"][first]["causal_status"])
        self.assertFalse(report["direct_complete"] or report["complete"])

    def test_record_counts_are_nonnegative_literal_integers_in_forward_order(self):
        for field in ("records_before", "records_after"):
            for value in (False, True, -1, 0.0, "0", None):
                rows = copy.deepcopy(self.rows)
                if value is None:
                    rows[0]["observation"].pop(field)
                else:
                    rows[0]["observation"][field] = value
                with self.subTest(field=field, value=value):
                    report = self.compare(rows)
                    self.assertEqual("invalid", report["rows"][0]["root_status"])
                    self.assertEqual("invalid", report["rows"][0]["direct_status"])
                    self.assertFalse(report["complete"])
        rows = copy.deepcopy(self.rows)
        rows[0]["observation"].update(records_before=1, records_after=0)
        self.assertEqual("invalid", self.compare(rows)["rows"][0]["root_status"])

    def test_missing_causal_helper_and_failed_causality_do_not_complete(self):
        missing = ModuleNotFoundError("synthetic missing helper", name="tools.template_concept_invariants")
        with patch.object(concepts.importlib, "import_module", side_effect=missing):
            report = concepts.compare(self.rows, reference_directory=self.directory, pins=self.pins)
        self.assertEqual(76, report["causal_counts"]["unsupported"])
        self.assert_denominators(report)
        self.assertFalse(report["causal_complete"] or report["complete"])
        for causal in (("unsupported", ["synthetic uncovered route"]), ("matched", ["contradictory failure"])):
            report = self.compare(causal=causal)
            self.assertFalse(report["complete"])
        with patch.object(concepts, "check_causality", side_effect=ValueError("wrong concept cause")):
            report = concepts.compare(self.rows, reference_directory=self.directory, pins=self.pins)
        self.assertEqual(76, report["causal_counts"]["invalid"])
        self.assertEqual("matched", report["rows"][0]["root_status"])
        self.assertEqual("matched", report["rows"][0]["direct_status"])

    def test_missing_duplicate_extra_and_bad_indices_keep_every_denominator(self):
        rows = self.rows[1:] + [self.rows[1], None, {"index": False}, {"index": []}, {"index": 84}]
        report = self.compare(rows)
        self.assert_denominators(report)
        self.assertEqual(5, len(report["instrument_errors"]))
        for key in ("root_counts", "direct_counts", "causal_counts"):
            self.assertEqual(1, report[key]["missing"])
        self.assertFalse(report["complete"])

    def test_unavailable_and_incomplete_cannot_be_overridden_by_callback(self):
        for key in ("unavailable", "unsupported"):
            rows = copy.deepcopy(self.rows)
            rows[0][key] = "synthetic observation unavailable"
            report = self.compare(rows)
            self.assertEqual(key, report["rows"][0]["root_status"])
            self.assertEqual(key, report["rows"][0]["direct_status"])
            self.assertEqual(key, report["rows"][0]["causal_status"])
            rows[0][key] = False
            self.assertEqual("invalid", self.compare(rows)["rows"][0]["root_status"])
        rows = copy.deepcopy(self.rows)
        rows[0]["observation"]["retained"]["applications"][0]["execution_complete"] = False
        with patch.object(concepts, "check_causality", return_value=("matched", [])) as callback:
            report = concepts.compare(rows, reference_directory=self.directory, pins=self.pins)
        self.assertEqual(75, callback.call_count)
        self.assertEqual("matched", report["rows"][0]["root_status"])
        self.assertEqual("matched", report["rows"][0]["direct_status"])
        self.assertEqual("unavailable", report["rows"][0]["causal_status"])
        self.assertFalse(report["complete"])

    def test_pins_and_supplied_reference_bundle_cannot_be_rewritten(self):
        path = self.directory / "reference-entry.jsonl"
        original = path.read_bytes()
        path.write_bytes(original + b" ")
        with self.assertRaises(ValueError):
            concepts.load_reference(self.directory, pins=self.pins)
        path.write_bytes(original)
        rewritten = copy.deepcopy(self.reference)
        rewritten["rows"].pop()
        with self.assertRaises(ValueError):
            self.compare(reference=rewritten)
        fixture = self.directory / "fixture.json"
        fixture.write_bytes(concepts.FIXTURES.read_bytes() + b" ")
        with patch.object(concepts, "FIXTURES", fixture), self.assertRaises(ValueError):
            concepts.prepare()

    def test_even_reviewed_pins_require_exact_sources_orders_and_row_types(self):
        original = copy.deepcopy(self.raw)
        for row, field, value in [(1, "source", "concept Changed = evaluate(true)"),
                                  (2, "order", ["Wrong"]), (3, "session", True),
                                  (3, "index", True), (3, "query", "Negative"), (3, "obligations", {})]:
            self.raw = copy.deepcopy(original)
            self.raw[row][field] = value
            self.save_reference()
            with self.subTest(field=field), self.assertRaises(ValueError):
                concepts.load_reference(self.directory, pins=self.pins)

    def test_setup_diagnostics_and_warm_reference_history_are_retained(self):
        setup = {"setup": 0, "diagnostics": [["E_SETUP", "synthetic", "file", 1, 1]]}
        report = self.compare(self.rows + [setup])
        self.assertEqual([setup], report["native_setup"])
        self.assertFalse(report["complete"])
        index = next(i for i, row in enumerate(self.rows) if row.get("raised") == "StopResolution")
        self.assertEqual([], report["rows"][index]["reference"]["diagnostics_delta"])
        self.assertTrue(report["rows"][index]["reference"]["diagnostics"])

    def test_strict_json_preserves_malformed_lines_in_failure_report(self):
        path = self.directory / "malformed.jsonl"
        path.write_text('{"index":0,"index":1}\n{"index":NaN}\n{"index":1e999}\nnull\n{"index":\n')
        rows = concepts.read_results(path)
        self.assertEqual([1, 2, 3, 5], [row["invalid_line"] for row in rows if isinstance(row, dict)])
        report = self.compare(rows)
        self.assert_denominators(report)
        self.assertEqual({"missing": 84}, report["root_counts"])
        self.assertEqual(5, len(report["instrument_errors"]))
        self.assertEqual('{"index":0,"index":1}', report["instrument_errors"][0]["actual"]["raw"])

    def test_reuse_failure_blocks_causal_completion_without_changing_84_row_counts(self):
        rows = [self.pending_row(request) if request["alias"] in ("Open", "OpenValue") else row
                for request, row in zip(self.requests, self.rows)]
        report = self.compare(rows)
        self.assertEqual({"matched": 84}, report["causal_counts"])
        self.assertTrue(report["causal_complete"])
        failed = self.valid_reuse()
        failed["matched"] = 41
        failed["rows"][0].update(status="different-or-unavailable", reason="synthetic warm work increased")
        blocked = self.compare(rows, reuse=failed)
        self.assertEqual(report["root_counts"], blocked["root_counts"])
        self.assertEqual(report["direct_counts"], blocked["direct_counts"])
        self.assertEqual({"matched": 84}, blocked["causal_counts"])
        self.assertEqual(41, blocked["reuse"]["matched"])
        self.assertEqual([], blocked["reuse"]["errors"])
        self.assertFalse(blocked["causal_complete"] or blocked["complete"])

    def test_malformed_reuse_hook_results_never_invent_42_matches(self):
        rows = [self.pending_row(request) if request["alias"] in ("Open", "OpenValue") else row
                for request, row in zip(self.requests, self.rows)]
        mutations = [lambda value: value.update(denominator=True), lambda value: value.update(denominator=41),
                     lambda value: value.update(matched=True), lambda value: value.update(matched=41),
                     lambda value: value["rows"].pop(),
                     lambda value: value["rows"][0].update(index=True),
                     lambda value: value["rows"][0].update(index=value["rows"][1]["index"]),
                     lambda value: value["rows"][0].update(index=84),
                     lambda value: value["rows"][0].update(reason="contradictory match"),
                     lambda value: value["rows"][0].update(status="different-or-unavailable", reason=None),
                     lambda value: value.update(rows={}), lambda value: value.update(scope=False)]
        invalid = [None, {}]
        for mutation in mutations:
            value = self.valid_reuse()
            mutation(value)
            invalid.append(value)
        for value in invalid:
            with self.subTest(reuse=value):
                report = self.compare(rows, reuse=value)
                self.assertEqual(42, report["reuse"]["denominator"])
                self.assertEqual(0, report["reuse"]["matched"])
                self.assertTrue(report["reuse"]["errors"])
                self.assertEqual({"matched": 84}, report["causal_counts"])
                self.assertFalse(report["causal_complete"] or report["complete"])

    def test_missing_or_throwing_reuse_helper_stays_separate_from_row_causality(self):
        rows = [self.pending_row(request) if request["alias"] in ("Open", "OpenValue") else row
                for request, row in zip(self.requests, self.rows)]
        missing = ModuleNotFoundError("synthetic missing reuse helper", name="tools.template_concept_invariants")
        with patch.object(concepts, "check_causality", return_value=("matched", [])), patch.object(concepts.importlib, "import_module", side_effect=missing):
            report = concepts.compare(rows, reference_directory=self.directory, pins=self.pins)
        self.assertEqual(0, report["reuse"]["matched"])
        self.assertEqual([], report["reuse"]["errors"])
        self.assertEqual(42, len(report["reuse"]["rows"]))
        self.assertTrue(all(row["status"] == "unsupported" and row["reason"] for row in report["reuse"]["rows"]))
        self.assertEqual({"matched": 84}, report["causal_counts"])
        self.assertFalse(report["causal_complete"])
        with patch.object(concepts, "check_causality", return_value=("matched", [])), patch.object(concepts, "check_reuse", side_effect=ValueError("synthetic bad helper")):
            report = concepts.compare(rows, reference_directory=self.directory, pins=self.pins)
        self.assertEqual(0, report["reuse"]["matched"])
        self.assertTrue(report["reuse"]["errors"])
        self.assertEqual({"matched": 84}, report["causal_counts"])

    def test_real_reuse_helper_detects_retained_work_changes_and_missing_rows(self):
        from tools.template_concept_invariants import WORK_GROUPS, WORK_SCALARS, check_reuse

        work = {name: 0 for name in WORK_SCALARS}
        work.update({name: dict.fromkeys(fields, 0) for name, fields in WORK_GROUPS.items()})
        work["concepts"] = dict.fromkeys(WORK_GROUPS["concepts"], 1)
        work["tasks"] = 3
        actual = {request["query"]["index"]: {"observation": {
            "work": copy.deepcopy(work),
            "retained": {"concepts": [{"application": f"synthetic-concept-{request['program']}",
                                       "value": {"outcome": "constant", "constant": {"kind": "boolean", "value": True}}}]},
            "records_before": 1, "records_after": 1}} for request in self.requests}
        self.assertEqual(42, check_reuse(self.requests, actual)["matched"])
        warm = self.valid_reuse()["rows"][0]["index"]
        allowed = copy.deepcopy(actual)
        work = allowed[warm]["observation"]["work"]
        work["core"]["lookups"] += 1
        for key in ("causes", "matching", "projections", "recipe_instantiations", "retained_preflight_requests"):
            work[key] += 1
        self.assertEqual(42, check_reuse(self.requests, allowed)["matched"])
        mutations = [lambda rows: rows[warm]["observation"]["work"]["concepts"].update(bodies=2),
                     lambda rows: rows[warm]["observation"]["work"].update(tasks=4),
                     lambda rows: rows[warm]["observation"]["retained"]["concepts"].clear(),
                     lambda rows: rows[warm]["observation"].update(records_after=2),
                     lambda rows: rows.pop(warm)]
        for mutation in mutations:
            changed = copy.deepcopy(actual)
            mutation(changed)
            report = check_reuse(self.requests, changed)
            self.assertEqual(42, report["denominator"])
            self.assertEqual(41, report["matched"])
            self.assertEqual("different-or-unavailable", report["rows"][0]["status"])
            self.assertTrue(report["rows"][0]["reason"])
        actual.pop(warm - 1)  # The first session's completed cold-half baseline.
        self.assertEqual(36, check_reuse(self.requests, actual)["matched"])


if __name__ == "__main__":
    unittest.main()
