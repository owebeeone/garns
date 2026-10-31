"""Synthetic adversarial checks for retained support evidence and child edges."""
import copy
import json
from pathlib import Path
import unittest

from tools import template_supports_invariants as checks


FACETS = ["value", "kind", "type", "validity", "shape", "member"]
CORE = ["lookups", "provenance", "files_linked", "ancestry", "bindings",
        "pack_lookups", "specialization_nodes"]
REQUIREMENT_SCOPE = "retained-requirement-cause"
SUPPORT_SCOPE = "retained-support-cause"
FAILURE_SCOPE = "actual preparation or child diagnostic before support classification"
PENDING_SCOPE = "known-prerequisites; unresolved operations are separate obligations"
SUPPORT_PENDING_SCOPE = "known-prerequisites; unresolved operation is in candidate obligations"


def builtin(name):
    return [f"<builtin>:0:builtin_type:{name}", [], False, [], [], None]


def scalar(value):
    return {"constant": {"kind": "integer", "value": str(value)}, "type": builtin("Integer")}


def synthetic_yes():
    """Build one authored Yes observation; no captured result or checker model is used."""
    fixtures = json.loads((Path(__file__).parent / "fixtures/template_supports_cases.json").read_text())
    source = next(case["source"] for case in fixtures if case["name"] == "shared-child-current-caller")
    file = "<supports>/shared-child-current-caller-0.garns"
    request = {"case": "shared-child-current-caller", "alias": "Yes", "program": 0,
               "approved_difference": None,
               "query": {"index": 0, "file": file,
                         "entry_alias": f"{file}:{source.index('alias Yes')}:name_alias:Yes"},
               "files": [{"path": file, "stable": file, "source": source}]}

    def uid(text, kind, name, start=0):
        return f"{file}:{source.index(text, start)}:{kind}:{name}"

    child = uid("module Child", "module", "Child")
    parent = uid("module Parent", "module", "Parent")
    literal = uid("module Literal", "module", "Literal")
    test = uid("module Test", "module", "Test")
    candidate_start = source.index("specialize[")
    candidate = f"{file}:{candidate_start}:module:Parent"
    n = uid("value N:", "parameter", "N")
    x = uid("value X:", "parameter", "X")
    tag = uid("value Tag:", "parameter", "Tag")
    captured_x = uid("value X:", "parameter", "X", candidate_start)
    captured_tag = uid("value Tag:", "parameter", "Tag", candidate_start)
    parent_result = uid("alias Result", "name_alias", "Result")
    candidate_result = uid("alias Result", "name_alias", "Result", candidate_start)
    parent_bindings = sorted([[x, scalar(1)], [tag, scalar(0)]])
    child_bindings = [[n, scalar(1)]]
    captures = sorted([[captured_x, scalar(1)], [captured_tag, scalar(0)]])
    file_visible = sorted([child, parent, literal, test])

    def anchor(text):
        start = source.index(text)
        return {"file": file, "node": ["boolean_sequence", start, start + len(text)]}

    def context(owner, visible, layers, at=None):
        environment = sorted(binding for layer in layers for binding in layer["bindings"])
        return {"source": at, "environment": environment,
                "environment_layer_order": "inner-to-outer",
                "environment_layers": copy.deepcopy(layers) + [{"owner": None, "bindings": []}],
                "scope": {"owner": owner, "visible": sorted(visible), "lineage": [
                    {"role": "owned", "owner": owner, "visible": sorted(visible)},
                    {"role": "file", "owner": file, "visible": file_visible},
                    {"role": "builtins", "owner": None, "visible": []}]}}

    parent_context = context(parent, [x, tag, parent_result], [{"owner": parent, "bindings": parent_bindings}])
    child_context = context(child, [n], [{"owner": child, "bindings": child_bindings}])
    support_context = context(candidate, [captured_x, captured_tag, candidate_result], [
        {"owner": candidate, "bindings": captures}, {"owner": parent, "bindings": parent_bindings}], anchor("Child[X]"))

    def requirement(phase, current, outcome="absent", cause=None):
        return {"phase": phase, "outcome": outcome, "reached": outcome not in ("absent", "unreached"),
                "cause": cause, "failure": None, "obligations": [], "context": copy.deepcopy(current),
                "cause_scope": REQUIREMENT_SCOPE}

    def application(owner, arguments):
        return {"family": [owner, [], False, [], [], None], "arguments": arguments}

    nodes = [{"kind": "closed"}]

    def leaf(symbol, facet):
        nodes.append({"kind": "input", "path": [["root", symbol]], "facet": facet})
        return len(nodes) - 1

    def join(left, right):
        nodes.append({"kind": "join", "left": left, "right": right})
        return len(nodes) - 1

    child_cause = leaf(n, "value")
    support_cause = leaf(x, "value")
    candidate_cause = support_cause
    for symbol, facet in [(x, "kind"), (x, "type"), (tag, "kind"), (tag, "type")]:
        candidate_cause = join(candidate_cause, leaf(symbol, facet))
    child_entry = requirement("entry", child_context, "true", child_cause)
    child_entry["context"]["source"] = anchor("evaluate(N > 0)")
    child_app = application(child, [scalar(1)])
    support = {"operation_ordinal": 0, "outcome": "true", "context": support_context,
               "child": {"application": copy.deepcopy(child_app), "primary": child,
                         "environment": child_bindings, "selection_index": 0, "selection_availability": "retained"},
               "child_failure": None, "cause": support_cause,
               "cause_scope": SUPPORT_SCOPE, "failure_scope": FAILURE_SCOPE}
    candidate_record = {"candidate": candidate, "outcome": "viable", "stage": "viable", "reason": "accepted",
                        "failure": None, "cause": candidate_cause, "defaults": [], "obligations": [],
                        "supports": [support], "needed_for_choice": True, "cause_scope": "retained-final-cause"}
    child_record = {"application": child_app, "execution_complete": True, "candidates": [],
                    "requirements": {"entry": child_entry, "fallback": requirement("fallback", child_context)},
                    "failure_cause": {"kind": "closed"}}
    parent_record = {"application": application(parent, [scalar(1), scalar(0)]), "execution_complete": True,
                     "candidates": [candidate_record],
                     "requirements": {phase: requirement(phase, parent_context) for phase in ("entry", "fallback")},
                     "failure_cause": {"kind": "closed"}}
    observation = {"retained": {"applications": [child_record, parent_record], "recipes": nodes, "facet_order": FACETS},
                   "observer_work_unchanged": True,
                   "work": {"entry_requirements": 1, "fallback_requirements": 0, "retained_supports": 1,
                            "core": {name: 0 for name in CORE}}}
    return request, observation


def synthetic_pending():
    """Model an unbound outer Flag and its two distinct pending operations."""
    fixtures = json.loads((Path(__file__).parent / "fixtures/template_supports_cases.json").read_text())
    source = next(case["source"] for case in fixtures if case["name"] == "pending-child-entry")
    file = "<supports>/pending-child-entry-0.garns"
    request = {"case": "pending-child-entry", "alias": "Open", "program": 2, "approved_difference": "D-20",
               "query": {"index": 28, "file": file,
                         "entry_alias": f"{file}:{source.index('alias Open')}:name_alias:Open"},
               "files": [{"path": file, "stable": file, "source": source}]}

    def uid(text, kind, name, start=0):
        return f"{file}:{source.index(text, start)}:{kind}:{name}"

    outer = uid("module Outer", "module", "Outer")
    child = uid("module Child", "module", "Child")
    parent = uid("module Parent", "module", "Parent")
    test = uid("module Test", "module", "Test")
    flag = uid("value Flag:", "parameter", "Flag")
    n = uid("value N:", "parameter", "N")
    x = uid("value X:", "parameter", "X")
    candidate_start = source.index("specialize[")
    candidate = f"{file}:{candidate_start}:module:Parent"
    captured_x = uid("value X:", "parameter", "X", candidate_start)
    parent_result = uid("alias Result", "name_alias", "Result")
    candidate_result = uid("alias Result", "name_alias", "Result", candidate_start)
    outer_result = uid("alias Result", "name_alias", "Result", source.index("public alias Result = Parent"))
    outer_visible = sorted([flag, child, parent, outer_result])

    def anchor(text):
        start = source.index(text)
        return {"file": file, "node": ["boolean_sequence", start, start + len(text)]}

    def context(owner, visible, layers, at=None):
        return {"source": at, "environment": sorted(binding for layer in layers for binding in layer["bindings"]),
                "environment_layer_order": "inner-to-outer", "environment_layers": copy.deepcopy(layers) + [
                    {"owner": outer, "bindings": []}, {"owner": None, "bindings": []}],
                "scope": {"owner": owner, "visible": sorted(visible), "lineage": [
                    {"role": "owned", "owner": owner, "visible": sorted(visible)},
                    {"role": "owned", "owner": outer, "visible": outer_visible},
                    {"role": "file", "owner": file, "visible": sorted([outer, test])},
                    {"role": "builtins", "owner": None, "visible": []}]}}

    parent_frame = {"owner": parent, "bindings": [[x, scalar(1)]]}
    child_context = context(child, [n], [{"owner": child, "bindings": [[n, scalar(1)]]}])
    parent_context = context(parent, [x, parent_result], [parent_frame])
    support_context = context(candidate, [captured_x, candidate_result], [
        {"owner": candidate, "bindings": [[captured_x, scalar(1)]]}, parent_frame], anchor("Child[X]"))

    def requirement(phase, current, pending=False):
        return {"phase": phase, "outcome": "pending" if pending else "absent", "reached": pending,
                "cause": 0 if pending else None, "failure": None, "context": copy.deepcopy(current),
                "obligations": [{**copy.deepcopy(current), "stage": "guard"}] if pending else [],
                "cause_scope": PENDING_SCOPE if pending else REQUIREMENT_SCOPE}

    def application(owner):
        return {"family": [owner, [], False, [], [], None], "arguments": [scalar(1)]}

    child_entry_context = copy.deepcopy(child_context)
    child_entry_context["source"] = anchor("evaluate(Flag)")
    child_record = {"application": application(child), "execution_complete": True, "candidates": [],
                    "requirements": {"entry": requirement("entry", child_entry_context, True),
                                     "fallback": requirement("fallback", child_context)}, "failure_cause": {"kind": "closed"}}
    support = {"operation_ordinal": 0, "outcome": "pending", "context": support_context,
               "child": {"application": application(child), "primary": child, "environment": [[n, scalar(1)]],
                         "selection_index": 0, "selection_availability": "retained"},
               "child_failure": None, "cause": 0, "cause_scope": SUPPORT_PENDING_SCOPE, "failure_scope": FAILURE_SCOPE}
    candidate_record = {"candidate": candidate, "outcome": "pending", "stage": "pending", "reason": "unresolved",
                        "failure": None, "cause": 3, "defaults": [], "needed_for_choice": True,
                        "obligations": [{**copy.deepcopy(support_context), "stage": "guard"}],
                        "supports": [support], "cause_scope": PENDING_SCOPE}
    parent_record = {"application": application(parent), "execution_complete": True, "candidates": [candidate_record],
                     "requirements": {phase: requirement(phase, parent_context) for phase in ("entry", "fallback")},
                     "failure_cause": {"kind": "closed"}}
    nodes = [{"kind": "closed"}, {"kind": "input", "path": [["root", x]], "facet": "kind"},
             {"kind": "input", "path": [["root", x]], "facet": "type"}, {"kind": "join", "left": 1, "right": 2}]
    observation = {"retained": {"applications": [child_record, parent_record], "recipes": nodes, "facet_order": FACETS},
                   "observer_work_unchanged": True,
                   "work": {"entry_requirements": 1, "fallback_requirements": 0, "retained_supports": 1,
                            "core": {name: 0 for name in CORE}}}
    return request, observation


class SupportsInvariantTests(unittest.TestCase):
    def setUp(self):
        self.request, self.observation = synthetic_yes()

    @staticmethod
    def parent(observation):
        return observation["retained"]["applications"][1]

    @classmethod
    def candidate(cls, observation):
        return cls.parent(observation)["candidates"][0]

    @classmethod
    def support(cls, observation):
        return cls.candidate(observation)["supports"][0]

    def invalid(self, mutation):
        changed = copy.deepcopy(self.observation)
        mutation(changed)
        with self.assertRaises(ValueError):
            checks.check(self.request, changed)

    def test_source_derived_child_and_parent_causes_match(self):
        self.assertEqual(("matched", []), checks.check(self.request, self.observation))

    def test_application_family_arguments_and_constant_types_are_required(self):
        mutations = [
            lambda row: self.parent(row)["application"].pop("family"),
            lambda row: self.parent(row)["application"]["family"].__setitem__(0, "wrong-family"),
            lambda row: self.parent(row)["application"].__setitem__("arguments", []),
            lambda row: self.parent(row)["application"]["arguments"][0].__setitem__("type", builtin("Boolean")),
            lambda row: self.parent(row)["application"]["arguments"][0]["constant"].__setitem__("value", 1),
            lambda row: self.parent(row)["application"]["family"].__setitem__(2, 0),
        ]
        for mutation in mutations:
            with self.subTest(mutation=mutations.index(mutation)):
                self.invalid(mutation)

    def test_missing_fields_and_object_substitutes_cannot_match(self):
        for field in ("application", "execution_complete", "requirements", "failure_cause", "candidates"):
            with self.subTest(field=field):
                self.invalid(lambda row: self.parent(row).pop(field))
        for field in ("defaults", "obligations", "supports"):
            with self.subTest(array=field):
                self.invalid(lambda row: self.candidate(row).__setitem__(field, {}))
        for field in ("recipes", "applications"):
            with self.subTest(snapshot=field):
                self.invalid(lambda row: row["retained"].__setitem__(field, {}))

    def test_support_context_keeps_source_scope_and_lexical_owner_boundaries(self):
        mutations = [
            lambda row: self.support(row)["context"]["source"]["node"].__setitem__(1, 0),
            lambda row: self.support(row)["context"]["source"].__setitem__("file", "wrong-file"),
            lambda row: self.support(row)["context"]["scope"].__setitem__("owner", "wrong-owner"),
            lambda row: self.support(row)["context"]["scope"].__setitem__("visible", []),
            lambda row: self.support(row)["context"]["scope"]["lineage"].pop(1),
            lambda row: self.support(row)["context"]["scope"]["lineage"][1].__setitem__("visible", []),
            lambda row: self.support(row)["context"].__setitem__("environment", []),
            lambda row: self.support(row)["context"]["environment_layers"][0].__setitem__("owner", None),
            lambda row: self.support(row)["context"].__setitem__("environment_layer_order", "outer-to-inner"),
        ]
        for mutation in mutations:
            with self.subTest(mutation=mutations.index(mutation)):
                self.invalid(mutation)

    def test_support_outcome_and_cause_cannot_borrow_an_unrelated_tag(self):
        for field, value in [("outcome", "false"), ("outcome", "pending"), ("outcome", "hard"),
                             ("cause", None), ("cause_scope", "unavailable"), ("child_failure", {})]:
            with self.subTest(field=field, value=value):
                self.invalid(lambda row: self.support(row).__setitem__(field, value))

        def pollute(row):
            nodes = row["retained"]["recipes"]
            bindings = self.parent(row)["requirements"]["entry"]["context"]["environment"]
            tag = next(symbol for symbol, _ in bindings if symbol.endswith(":parameter:Tag"))
            nodes.append({"kind": "input", "path": [["root", tag]], "facet": "value"})
            nodes.append({"kind": "join", "left": self.support(row)["cause"], "right": len(nodes) - 1})
            self.support(row)["cause"] = len(nodes) - 1

        self.invalid(pollute)

    def test_candidate_and_child_requirement_causes_are_separately_required(self):
        self.invalid(lambda row: self.candidate(row).__setitem__("cause", self.support(row)["cause"]))
        self.invalid(lambda row: self.candidate(row).__setitem__("needed_for_choice", 1))
        self.invalid(lambda row: row["retained"]["applications"][0]["requirements"]["entry"].__setitem__("cause", 0))
        self.invalid(lambda row: row["retained"]["applications"][0]["requirements"]["entry"].__setitem__("outcome", "false"))
        self.invalid(lambda row: row["retained"]["applications"][0]["requirements"]["entry"].__setitem__("reached", 1))

    def test_child_edge_requires_the_existing_primary_environment_and_ordinal(self):
        for field, value in [("selection_index", 1), ("selection_index", True), ("selection_index", 99),
                             ("primary", "wrong-primary"), ("environment", []), ("application", {}),
                             ("selection_availability", "not-retained; no child execution inferred")]:
            with self.subTest(field=field, value=value):
                self.invalid(lambda row: self.support(row)["child"].__setitem__(field, value))
        self.invalid(lambda row: self.support(row).__setitem__("operation_ordinal", 1))
        self.invalid(lambda row: self.support(row).__setitem__("operation_ordinal", False))
        self.invalid(lambda row: self.candidate(row)["supports"].append(copy.deepcopy(self.support(row))))

    def test_uncovered_preparation_route_cannot_claim_a_match(self):
        changed = copy.deepcopy(self.observation)
        self.support(changed)["child"] = None
        status, reasons = checks.check(self.request, changed)
        self.assertEqual("unsupported", status)
        self.assertTrue(reasons)
        self.assertTrue(all(isinstance(reason, str) and reason for reason in reasons))

    def test_duplicate_canonical_child_or_missing_retained_child_cannot_match(self):
        self.invalid(lambda row: row["retained"]["applications"].append(copy.deepcopy(row["retained"]["applications"][0])))
        self.invalid(lambda row: row["retained"]["applications"].__setitem__(0, copy.deepcopy(self.parent(row))))

    def test_distinct_parent_contexts_can_share_one_canonical_child(self):
        request, changed = copy.deepcopy((self.request, self.observation))
        request["alias"] = "YesPeer"
        source = request["files"][0]["source"]
        file = request["files"][0]["stable"]
        request["query"].update(index=1, entry_alias=f"{file}:{source.index('alias YesPeer')}:name_alias:YesPeer")
        peer = copy.deepcopy(self.parent(changed))
        peer["application"]["arguments"][1] = scalar(1)
        contexts = [peer["requirements"][phase]["context"] for phase in ("entry", "fallback")]
        contexts.append(peer["candidates"][0]["supports"][0]["context"])
        for context in contexts:
            binding_groups = [context["environment"], *(layer["bindings"] for layer in context["environment_layers"])]
            for bindings in binding_groups:
                for binding in bindings:
                    if binding[0].endswith(":parameter:Tag"):
                        binding[1] = scalar(1)
        changed["retained"]["applications"].append(peer)
        changed["work"]["retained_supports"] = 2
        self.assertEqual(("matched", []), checks.check(request, changed))
        self.assertEqual([0, 0], [app["candidates"][0]["supports"][0]["child"]["selection_index"]
                                  for app in changed["retained"]["applications"][1:]])

    def test_recipe_graph_rejects_cycles_wrong_facets_and_missing_causes(self):
        self.invalid(lambda row: row["retained"]["recipes"].__setitem__(1, {"kind": "join", "left": 1, "right": 0}))
        self.invalid(lambda row: row["retained"]["recipes"][1].__setitem__("facet", "unknown"))
        self.invalid(lambda row: self.support(row).pop("cause"))
        self.invalid(lambda row: row["retained"].__setitem__("facet_order", list(reversed(FACETS))))

    def test_alternative_shared_join_shape_preserves_the_same_cause(self):
        changed = copy.deepcopy(self.observation)
        nodes = changed["retained"]["recipes"]
        root = self.support(changed)["cause"]
        nodes.append({"kind": "join", "left": root, "right": 0})
        self.support(changed)["cause"] = len(nodes) - 1
        self.assertEqual(("matched", []), checks.check(self.request, changed))

    def test_ownerless_layer_splitting_preserves_the_same_owned_bindings(self):
        changed = copy.deepcopy(self.observation)
        layers = self.support(changed)["context"]["environment_layers"]
        moved = layers[0]["bindings"].pop()
        layers.insert(0, {"owner": None, "bindings": [moved]})
        self.assertEqual(("matched", []), checks.check(self.request, changed))

    def test_observer_core_and_actual_operation_counts_cannot_be_missing_or_mistyped(self):
        self.invalid(lambda row: row.__setitem__("observer_work_unchanged", False))
        self.invalid(lambda row: row.__setitem__("observer_work_unchanged", 1))
        for name in CORE:
            with self.subTest(core=name):
                self.invalid(lambda row: row["work"]["core"].pop(name))
                self.invalid(lambda row: row["work"]["core"].__setitem__(name, True))
        for name in ("retained_supports", "entry_requirements", "fallback_requirements"):
            with self.subTest(work=name):
                self.invalid(lambda row: row["work"].__setitem__(name, row["work"][name] + 1))
                self.invalid(lambda row: row["work"].__setitem__(name, True))
                self.invalid(lambda row: row["work"].pop(name))

    def test_explicit_incomplete_selection_is_unsupported_and_does_not_fabricate_reachability(self):
        changed = copy.deepcopy(self.observation)
        child = changed["retained"]["applications"][0]
        child.update(execution_complete=False,
                     candidates={"unavailable": "execution aborted before complete candidate trace"},
                     requirements={"unavailable": "execution aborted; placeholder metadata does not establish reachability"},
                     failure_cause={"kind": "unavailable"},
                     failure={"code": "E_INTERNAL", "origin": "current-caller", "file": "", "line": 0, "column": 0, "source": None})
        status, details = checks.check(self.request, changed)
        self.assertEqual("unsupported", status)
        self.assertTrue(details)
        self.assertTrue(all(isinstance(reason, str) and reason for reason in details))
        for field in ("code", "origin", "file", "line", "column", "source"):
            missing = copy.deepcopy(changed)
            missing["retained"]["applications"][0]["failure"].pop(field)
            with self.subTest(missing_failure_field=field), self.assertRaises(ValueError):
                checks.check(self.request, missing)
        for failure in ({}, None, {"code": "E_INTERNAL"}):
            missing = copy.deepcopy(changed)
            missing["retained"]["applications"][0]["failure"] = failure
            with self.subTest(invalid_failure=failure), self.assertRaises(ValueError):
                checks.check(self.request, missing)
        for field, value in (("origin", "unknown"), ("file", "stale-caller"), ("line", 1), ("column", False)):
            malformed = copy.deepcopy(changed)
            malformed["retained"]["applications"][0]["failure"][field] = value
            with self.subTest(failure_field=field), self.assertRaises(ValueError):
                checks.check(self.request, malformed)
        invented = copy.deepcopy(changed)
        invented["retained"]["applications"][0]["requirements"] = self.observation["retained"]["applications"][0]["requirements"]
        with self.assertRaises(ValueError):
            checks.check(self.request, invented)
        changed["retained"]["applications"][0]["execution_complete"] = True
        with self.assertRaises(ValueError):
            checks.check(self.request, changed)

    def test_pending_child_and_parent_keep_distinct_actual_obligations(self):
        request, observation = synthetic_pending()
        self.assertEqual(("matched", []), checks.check(request, observation))
        child = observation["retained"]["applications"][0]["requirements"]["entry"]
        parent = self.candidate(observation)
        self.assertNotEqual(child["obligations"][0]["source"], parent["obligations"][0]["source"])
        for role in ("parent", "child"):
            for replacement in ([], {}, child["obligations"] if role == "parent" else parent["obligations"]):
                changed = copy.deepcopy(observation)
                record = self.candidate(changed) if role == "parent" else changed["retained"]["applications"][0]["requirements"]["entry"]
                record["obligations"] = copy.deepcopy(replacement)
                with self.subTest(role=role, replacement=replacement), self.assertRaises(ValueError):
                    checks.check(request, changed)

    def test_pending_causes_cannot_invent_a_flag_value_or_drop_known_admission(self):
        request, observation = synthetic_pending()
        self.assertEqual(("matched", []), checks.check(request, observation))
        source, file = request["files"][0]["source"], request["files"][0]["stable"]
        flag = f"{file}:{source.index('value Flag:')}:parameter:Flag"
        for role in ("support", "candidate", "child-entry"):
            changed = copy.deepcopy(observation)
            nodes = changed["retained"]["recipes"]
            nodes.append({"kind": "input", "path": [["root", flag]], "facet": "value"})
            record = (self.support(changed) if role == "support" else self.candidate(changed) if role == "candidate"
                      else changed["retained"]["applications"][0]["requirements"]["entry"])
            nodes.append({"kind": "join", "left": record["cause"], "right": len(nodes) - 1})
            record["cause"] = len(nodes) - 1
            with self.subTest(role=role), self.assertRaises(ValueError):
                checks.check(request, changed)
        changed = copy.deepcopy(observation)
        self.candidate(changed)["cause"] = 0
        with self.assertRaises(ValueError):
            checks.check(request, changed)


if __name__ == "__main__":
    unittest.main()
