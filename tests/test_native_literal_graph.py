"""Exact runtime literal API over imported Rust graphs; no Python semantics."""
import copy
import json
import unittest
from decimal import Decimal, InvalidOperation, localcontext

from garns.resolved_graph import LiteralExpression
from garns.resolved_graph.native import from_graph_json
from test_native_expression_graph import _golden, _ref


def _fixture(coefficient="150", exponent="-2", spelling="1.50", *, null=False):
    document = _golden()
    document["version"] = 2
    nodes = document["nodes"]
    for node in nodes.values():
        if node["tag"] == "declaration":
            node.update(owner=None, component_view=None)
    world = nodes["n-0000000000000003"]
    definition = copy.deepcopy(world)
    definition.update(view="declaration", path=["App"], details={}, component_view=None)
    nodes["n-0000000000000014"] = definition
    world["component_view"] = _ref(21)
    world["details"].update(primary_view=_ref(21), lookups=_ref(22))
    nodes["n-0000000000000004"].update(owner=_ref(3), component_view=_ref(21))
    nodes["n-0000000000000015"] = dict(tag="component_view", role="created_primary", component=_ref(3), facade=_ref(3), definition=_ref(20), bindings=_ref(1), members=_ref(2), edges=_ref(1), lexical_scopes=[])
    nodes["n-0000000000000016"] = dict(tag="sequence", length="1", representation=dict(kind="items", items=[_ref(23)]))
    nodes["n-0000000000000017"] = dict(tag="lookup", root_world=_ref(3), context_view=_ref(21), mode="initial", path=["answer"], outcome="found", selected_source=_ref(4), target=_ref(4), continuation_view=None, candidates=_ref(1), unavailable_reason=None)
    if null:
        nodes["n-0000000000000008"] = dict(tag="value", kind="null_literal", value={})
        nodes["n-0000000000000006"].update(view="declaration", kind="null", name="null", path=["null"], details={})
        nodes["n-0000000000000005"]["syntax_kind"] = "null"
        nodes["n-0000000000000007"]["kind"] = "null"
        nodes["n-000000000000000a"].update(kind="KW_NULL", text="null")
    else:
        nodes["n-0000000000000008"] = dict(tag="value", kind="decimal_literal", value=dict(sign="positive", coefficient=coefficient, exponent=exponent))
        nodes["n-000000000000000a"]["text"] = spelling
    return document


def _literal(graph):
    return graph.world("App").callables()[0].body


class NativeLiteralGraphTests(unittest.TestCase):
    def test_exact_decimal_python_tuple_and_roundtrip(self):
        for token, coefficient, exponent in (
                ("1", "1", "0"), ("1.50", "150", "-2"),
                ("0.00", "0", "-2"), ("1.2300e4", "12300", "0"),
                ("1e-1000000", "1", "-1000000")):
            graph = from_graph_json(json.dumps(_fixture(coefficient, exponent, token)))
            for current in (graph, from_graph_json(graph.to_json())):
                literal = _literal(current)
                self.assertIsInstance(literal, LiteralExpression)
                self.assertIs(type(literal.value), Decimal)
                self.assertEqual(literal.value.as_tuple(), Decimal(token).as_tuple())
                self.assertEqual(literal.syntax["children"][0]["text"], token)
                self.assertEqual(literal.result_type.name, "Integer")

    def test_arbitrary_digits_and_lazy_extreme_exponent_failure(self):
        coefficient = "1234567890" * 1000
        graph = from_graph_json(json.dumps(_fixture(coefficient, "-2", coefficient + "e-2")))
        self.assertEqual(_literal(graph).value.as_tuple(), Decimal(coefficient + "e-2").as_tuple())
        exponent = "9999999999999999999999999999999999999999"
        token = "1e" + exponent
        graph = from_graph_json(json.dumps(_fixture("1", exponent, token)))
        restored = from_graph_json(graph.to_json())
        with localcontext() as context:
            context.traps[InvalidOperation] = True
            with self.assertRaises(InvalidOperation):
                Decimal(token)
            for current in (graph, restored):
                with self.assertRaises(InvalidOperation):
                    _literal(current).value
        payload = next(node for node in json.loads(graph.to_json())["nodes"].values() if node.get("kind") == "decimal_literal")
        self.assertEqual(payload["value"]["exponent"], exponent)

    def test_null_is_present_literal_value_with_genuine_runtime_null_type(self):
        graph = from_graph_json(json.dumps(_fixture(null=True)))
        for current in (graph, from_graph_json(graph.to_json())):
            literal = _literal(current)
            self.assertIsInstance(literal, LiteralExpression)
            self.assertIsNone(literal.value)
            self.assertEqual(literal.result_type.kind, "null")
            self.assertEqual(literal.result_type.name, "null")
            self.assertEqual(literal.result_type.path, ("null",))
            self.assertIsNone(literal.result_type.origin)


if __name__ == "__main__":
    unittest.main()
