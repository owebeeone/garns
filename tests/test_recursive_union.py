"""Recursive declarations use real collection children and finite graph links."""
import copy
import json
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


class RecursiveUnion(unittest.TestCase):
    def check(self, body, code=None, publish=False):
        source = "world App {" + body + "} create App as app build mainBuild {world app}"
        docs = snapshots({"a": parse_document(source, "a")})
        for result in docs.check(), docs.analyze("a"), docs.check():
            with self.subTest(body=body, mode=result["mode"]):
                codes = [d["code"] for d in result["diagnostics"]]
                if code:
                    self.assertIn(code, codes)
                    self.assertNotEqual(result["exit_code"], 0)
                else:
                    self.assertEqual(codes, [])
                    self.assertEqual(result["exit_code"], 0)
        if publish:
            wire = docs.checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
            return json.loads(wire)

    def test_guarded(self):
        for body in ("type J = list[J]", "type J = object[Text,J]",
                     "type J = list[list[J]]", "type J = list[Text | J]",
                     "type A = B | Text type B = list[A]",
                     "type B = list[A] type A = B | Text",
                     "type J = Text | list[J] record R {x:J}"):
            self.check(body, publish=True)

    def test_unguarded(self):
        for body in ("type J = J", "type J = optional[J]", "type J = J | Integer",
                     "type A = B type B = A", "type J = list[J] | J",
                     "type A = list[B] type B = A | B", "type J = list[J] | optional[J]"):
            self.check(body, "E_ALIAS_CYCLE")

    def test_other_alternatives(self):
        for rhs in ("Missing | list[J]", "list[J] | Missing"):
            self.check("type J = " + rhs, "E_NAME")
        self.check("type J = list[J] | 5", "E_ARGUMENT_KIND")

    def test_same_binding(self):
        self.check("type J[type T] = T | list[J[T]] record R {x:J[Text] y:J[Integer]}")

    def test_graph_identity_and_order(self):
        for kind in ("type", "value"):
            data = self.check(kind + " J = null | Boolean | Text | list[J] | object[Text,J]",
                              publish=True)
            nodes = data["nodes"]
            (identity,) = [i for i, n in nodes.items() if n.get("name") == "J"]

            def items(ref):
                return nodes[ref["ref"]]["representation"]["items"]

            def arguments(ref):
                return items(nodes[ref["ref"]]["arguments"])

            base = nodes[identity]["details"]["base_type"]
            (pack,) = arguments(base)
            branches = items(pack)
            self.assertEqual([nodes[ref["ref"]]["name"] for ref in branches],
                             ["null", "Boolean", "Text", "list", "object"])
            self.assertEqual(arguments(branches[3]), [{"ref": identity}])
            self.assertEqual(arguments(branches[4])[-1], {"ref": identity})
            for malformed in (identity, "n-0000000000000000"):
                branches[0] = {"ref": malformed}
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(data))

    def test_packs_cannot_hide_cycles(self):
        for rhs, null_index in (("list[J] | null", 1), ("null | list[J]", 0)):
            graph = self.check("type J = " + rhs, publish=True)
            nodes = graph["nodes"]
            (identity,) = [i for i, n in nodes.items() if n.get("name") == "J"]
            union = nodes[nodes[identity]["details"]["base_type"]["ref"]]
            args = nodes[union["arguments"]["ref"]]
            items = args["representation"]["items"]
            (pack,) = items
            branches = nodes[pack["ref"]]["representation"]["items"]
            listing = nodes[branches[1 - null_index]["ref"]]
            branches[null_index] = {"ref": identity}
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT.*unguarded"):
                from_graph_json(json.dumps(graph))
            items.append(pack)
            args["length"] = "2"
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT.*alternatives pack"):
                from_graph_json(json.dumps(graph))
            args["length"] = "1"
            items[:] = [{"ref": identity}]
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))
            items[:] = [pack]
            # The one-element sequence can also be the world's inventory.
            # Mutate only the list slot, preserving that shared sequence.
            slot = copy.deepcopy(nodes[listing["arguments"]["ref"]])
            slot["representation"]["items"][:] = [pack]
            nodes["n-0123456789abcdef"] = slot
            listing["arguments"] = {"ref": "n-0123456789abcdef"}
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT.*unexpected pack"):
                from_graph_json(json.dumps(graph))
