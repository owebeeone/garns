"""Source-only identity, scope and demand controls; no captured observations."""
import copy
import json
import unittest

from tools import template_concept_model as model


def requests():
    result, index = [], 0
    for number, case in enumerate(json.loads(model.FIXTURES.read_text())):
        for order_number, order in enumerate(case["orders"]):
            file = f"<concepts>/{case['name']}-{order_number}.garns"
            for alias in order:
                result.append({"case": case["name"], "alias": alias, "program": number * 2 + order_number,
                               "query": {"index": index}, "files": [{"stable": file, "source": case["source"]}]})
                index += 1
    return result


def source(case):
    return model.Source(next(r for r in requests() if r["case"] == case))


class ConceptSourceModelTests(unittest.TestCase):
    def test_scalars_and_demand_keys_keep_boolean_integer_domains_separate(self):
        self.assertNotEqual(model.scalar(False), model.scalar(0))
        self.assertNotEqual(model.scalar(True), model.scalar(1))
        self.assertEqual(4, len({model.key("X", x) for x in (False, 0, True, 1)}))
        for value in (False, 0, True, 1, -3):
            name, actual, flag = model.unkey(model.key("X", value, False))
            self.assertEqual((name, flag), ("X", False))
            self.assertIs(type(actual), type(value))
            self.assertEqual(actual, value)
        for value in (None, "1", 1.0):
            with self.subTest(value=value), self.assertRaises(ValueError):
                model.scalar(value)
        for flag in (0, 1, "true"):
            with self.subTest(flag=flag), self.assertRaises(ValueError):
                model.key("X", 1, flag)

    def test_source_and_target_case_are_pinned(self):
        request = requests()[0]
        for field, change in [("case", "unknown"), ("source", request["files"][0]["source"] + " ")]:
            bad = copy.deepcopy(request)
            if field == "source":
                bad["files"][0][field] = change
            else:
                bad[field] = change
            with self.subTest(field=field), self.assertRaises(ValueError):
                model.Source(bad)

    def test_full_specialization_identity_starts_at_specialize(self):
        s = source("nested-values-and-validity")
        selected = s.selected("Choose", 2)
        self.assertEqual(s.uid(s.text.index("specialize concept Choose[2]"), "concept", "Choose"), selected["uid"])
        self.assertEqual({}, selected["parameters"])
        self.assertEqual(s.primary["Choose"], s.selected("Choose", 1))
        body = s.body("Choose", 2)
        self.assertEqual("evaluate(false)", s.text[body["node"][1]:body["node"][2]])
        self.assertEqual("boolean_sequence", body["node"][0])
        frames = s.frames("Choose", 2)
        self.assertEqual([selected["uid"], s.primary["Choose"]["uid"], None], [r["owner"] for r in frames])
        self.assertEqual([], frames[0]["bindings"])
        self.assertEqual([[s.primary["Choose"]["parameters"]["N"], model.scalar(2)]], frames[1]["bindings"])

    def test_exact_formal_and_body_source_offsets(self):
        s = source("nested-values-and-validity")
        formal = s.primary["Choose"]["parameters"]["N"]
        self.assertEqual(s.uid(s.text.index("value N:Integer=1"), "parameter", "N"), formal)
        self.assertEqual(1, s.primary["Choose"]["defaults"]["N"])
        body = s.body("Leaf", 1)
        self.assertEqual("evaluate(N>0)", s.text[body["node"][1]:body["node"][2]])

    def test_lexical_visibility_and_lineage_are_authored(self):
        s = source("ambient-pending-body")
        outer, leaf = s.primary["Outer"], s.primary["Leaf"]
        self.assertIs(outer, leaf["parent"])
        self.assertEqual([leaf["parameters"]["N"]], leaf["visible"])
        expected = [outer["parameters"]["Flag"], s.primary["Leaf"]["uid"], s.primary["Mid"]["uid"],
                    s.primary["Parent"]["uid"], s.aliases["Value"][0]["uid"],
                    s.uid(s.text.index("alias Result=Parent[1].Result"), "name_alias", "Result")]
        self.assertEqual(sorted(expected), outer["visible"])
        lineage = s.lineage(leaf)
        self.assertEqual(["owned", "owned", "file", "builtins"], [r["role"] for r in lineage])
        self.assertEqual([leaf["uid"], outer["uid"], s.file, None], [r["owner"] for r in lineage])
        self.assertEqual(sorted([outer["uid"], s.primary["Test"]["uid"]]), s.file_visible)
        self.assertNotIn(s.special["Parent"]["uid"], outer["visible"])

    def test_ambient_open_and_bound_frames_do_not_fabricate_flag_bindings(self):
        s = source("ambient-pending-body")
        outer, mid = s.primary["Outer"], s.primary["Mid"]
        for flag in (None, True, False):
            frames = s.frames("Mid", 1, flag)
            self.assertEqual([mid["uid"], outer["uid"], None], [r["owner"] for r in frames])
            bindings = [] if flag is None else [[outer["parameters"]["Flag"], model.scalar(flag)]]
            self.assertEqual(bindings, frames[1]["bindings"])
            family = s.application("Mid", 1, flag)["family"]
            self.assertEqual({"symbol": mid["uid"], "environment": bindings} if bindings else
                             [mid["uid"], [], False, [], [], None], family)

    def test_candidate_bindings_keep_primary_and_capture_owners(self):
        s = source("truth-versus-validity-causes")
        frames = s.frames("EvalParent", 1, candidate=True)
        self.assertEqual([s.special["EvalParent"]["uid"], s.primary["EvalParent"]["uid"], None], [r["owner"] for r in frames])
        self.assertEqual([[s.special["EvalParent"]["parameters"]["K"], model.scalar(1)]], frames[0]["bindings"])
        self.assertEqual(2, len(s.bindings("EvalParent", 1, candidate=True)))

    def test_demands_respect_selected_false_defaults_and_validity(self):
        s = source("nested-values-and-validity")
        positive = {model.key(name, 1) for name in ("Choose", "Mid", "Leaf")}
        self.assertEqual(positive, s.demanded("Positive"))
        self.assertEqual(positive, s.demanded("Default"))
        self.assertEqual(positive | {model.key("Bare", 99)}, s.demanded("Implicit"))
        self.assertEqual({model.key("Choose", 2)}, s.demanded("SelectedFalse"))
        self.assertEqual({model.key("Valid", 2), model.key("Choose", 2)}, s.demanded("ValidFalse"))
        self.assertEqual({model.key(name, 0) for name in ("Choose", "Mid", "Leaf")}, s.demanded("Negative"))

    def test_all_query_prefixes_preserve_cumulative_population_and_warm_reuse(self):
        previous = {}
        for request in requests():
            s = model.Source(request)
            current = s.cumulative()
            self.assertTrue(s.demanded(request["alias"]) <= current)
            self.assertTrue(previous.get(request["program"], set()) <= current)
            previous[request["program"]] = current
        self.assertEqual([9, 9, 6, 6, 1, 1, 2, 2], [len(previous[i]) for i in range(8)])
        for case in json.loads(model.FIXTURES.read_text()):
            s = source(case["name"])
            for order in case["orders"]:
                self.assertEqual(s.prefix_demands(order[:len(order)//2]), s.prefix_demands(order))

    def test_prefix_address_corruption_cannot_hide_missing_records(self):
        for change in ({"program": 3}, {"alias": "Negative"}, {"query": {"index": True}}, {"query": {"index": -1}}):
            request = copy.deepcopy(requests()[0])
            request.update(change)
            with self.subTest(change=change), self.assertRaises(ValueError):
                model.Source(request).cumulative()

    def assert_first_demand(self, index, name, argument, flag, kind, span, owner):
        s = model.Source(requests()[index])
        actual = s.first_demand(name, argument, flag)
        self.assertEqual({"file": s.file, "node": [kind, *span]}, actual["source"])
        self.assertEqual(s.file + ":" + owner, actual["scope_lineage"][0]["owner"])
        self.assertEqual(["file", "builtins"], [layer["role"] for layer in actual["scope_lineage"][-2:]])
        return actual

    def test_first_demand_tracks_argument_and_first_default_or_validity_route(self):
        # Positive and Negative share the concept name but demand different
        # applications. Later Default/Implicit calls do not move Positive's site.
        for index in (0, 1, 5, 11):
            self.assert_first_demand(index, "Choose", 1, None, "postfix_part", (386, 389), "365:name_alias:Positive")
        self.assert_first_demand(1, "Choose", 0, None, "postfix_part", (419, 422), "398:name_alias:Negative")
        self.assert_first_demand(2, "Choose", 2, None, "postfix_part", (457, 460), "431:name_alias:SelectedFalse")
        # Reverse order first reaches Choose[2] through supports, and Choose[1]
        # through Bare's implicit default, before either direct alias is read.
        for index in (12, 13, 23):
            self.assert_first_demand(index, "Choose", 2, None, "postfix_part", (332, 335), "284:concept:Valid")
        for index in (13, 14, 23):
            self.assert_first_demand(index, "Choose", 1, None, "path", (268, 274), "227:concept:Bare")
        self.assert_first_demand(13, "Bare", 99, None, "postfix_part", (519, 523), "500:name_alias:Implicit")
        self.assert_first_demand(12, "Valid", 2, None, "postfix_part", (554, 557), "532:name_alias:ValidFalse")
        self.assert_first_demand(0, "Mid", 1, None, "postfix_part", (159, 162), "111:concept:Choose")
        self.assert_first_demand(0, "Leaf", 1, None, "postfix_part", (98, 101), "54:concept:Mid")

    def test_first_demand_distinguishes_ambient_value_and_parent_guard_routes(self):
        for index, flag in ((24, None), (25, True), (26, False)):
            self.assert_first_demand(index, "Mid", 1, flag, "postfix_part", (380, 383), "365:name_alias:Value")
            self.assert_first_demand(index, "Leaf", 1, flag, "postfix_part", (156, 159), "112:concept:Mid")
        for index, flag in ((36, False), (37, True), (38, None)):
            self.assert_first_demand(index, "Mid", 1, flag, "postfix_part", (311, 314), "245:module:Parent")
            self.assert_first_demand(index, "Leaf", 1, flag, "postfix_part", (156, 159), "112:concept:Mid")

    def test_first_demand_uses_final_brackets_and_distinct_evaluate_supports_scopes(self):
        self.assert_first_demand(48, "Leaf", 1, None, "postfix_part", (199, 202), "128:module:EvalParent")
        self.assert_first_demand(56, "Leaf", 1, None, "postfix_part", (362, 365), "290:module:ValidParent")
        self.assert_first_demand(64, "Add", False, None, "postfix_part", (570, 577), "554:name_alias:Direct")
        self.assert_first_demand(68, "Add", 1, None, "postfix_part", (174, 177), "114:module:Evaluate")
        self.assert_first_demand(74, "Add", 1, None, "postfix_part", (174, 177), "114:module:Evaluate")
        self.assert_first_demand(75, "Add", False, None, "postfix_part", (490, 497), "432:module:Closed")

    def test_first_demand_cannot_borrow_a_future_query_or_another_typed_binding(self):
        for index, name, argument, flag in ((0, "Choose", 0, None), (0, "Choose", 2, None),
                                             (24, "Mid", 1, False), (36, "Mid", 1, None),
                                             (64, "Add", 0, None), (64, "Add", 1, None)):
            with self.subTest(index=index, name=name, argument=argument, flag=flag), self.assertRaisesRegex(ValueError, "not been demanded"):
                model.Source(requests()[index]).first_demand(name, argument, flag)

    def test_first_demand_is_immutable_across_all_cold_and_warm_prefixes(self):
        first = {}
        for request in requests():
            s = model.Source(request)
            for demand in s.cumulative():
                actual = s.first_demand(*model.unkey(demand))
                address = request["program"], demand
                if address in first:
                    self.assertEqual(first[address], actual)
                else:
                    first[address] = actual
        self.assertEqual(36, len(first))

    def test_normative_values_are_separate_from_demands_and_reference_truth(self):
        s = source("nested-values-and-validity")
        self.assertEqual(False, s.expected("Choose", 2)["constant"]["value"])
        self.assertEqual(True, s.expected("Valid", 2)["constant"]["value"])
        s = source("ambient-pending-body")
        self.assertEqual({"outcome": "pending", "constant": None}, s.expected("Leaf", 1))
        self.assertEqual(False, s.expected("Mid", 1, False)["constant"]["value"])
        s = source("authored-concept-body-error")
        self.assertEqual("E_CONSTANT_OPERAND_TYPE", s.expected("Add", False)["code"])
        self.assertEqual(True, s.expected("Add", 1)["constant"]["value"])


if __name__ == "__main__":
    unittest.main()
