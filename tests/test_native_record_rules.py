"""Record rules preserve their meaning through both graph readers."""
import json
import unittest

from garns.resolved_graph import from_graph_json, resolve_application_sources
from garns.resolved_graph.records import dumps_records, loads_records


class RecordRuleGraphs(unittest.TestCase):
    def test_authored_clauses_are_distinct_from_type_requirements(self):
        source = ("world W {record Entry {x:Integer label:Text rule:x>=0 "
                  "rule {length(label)<=20; x<=30}} record Other {id:Text}} "
                  "create W as w build mainBuild {world w}")
        graph = resolve_application_sources({"a": source}, "a")
        text = graph.to_json()
        restored = dumps_records(loads_records(text))
        self.assertEqual(json.loads(restored), json.loads(text))
        for instance in graph, from_graph_json(restored):
            world, = instance.worlds()
            entry = world.find(("Entry",))
            self.assertEqual(len(entry.rules), 2)
            self.assertEqual(entry.requires, ())
            self.assertEqual(world.find(("Other",)).rules, ())
        data = json.loads(text)
        types = {v["name"]: v["details"] for v in data["nodes"].values()
                 if v.get("view") == "type"}
        self.assertNotIn("rules", types["Other"])
        types["Other"]["rules"] = types["Entry"].pop("rules")
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(data))

    def test_rule_owner_order_and_result_types(self):
        source = ("world W {record R {x:Integer label:Text rule:x>=0 rule:false} "
                  "record S {x:Text}} create W as w build mainBuild {world w}")
        text = resolve_application_sources({"a": source}, "a").to_json()
        self.assertEqual(from_graph_json(text).to_json(), text)
        for mutation in ("owner", "order", "comparison", "boolean_sequence"):
            with self.subTest(mutation=mutation):
                nodes = (data := json.loads(text))["nodes"]
                types = {node["name"]: key for key, node in nodes.items()
                         if node.get("view") == "type"}
                rules = nodes[types["R"]]["details"]["rules"]
                items = nodes[rules["ref"]]["representation"]["items"]
                if mutation == "owner":
                    # Move only the constant clause so no field edge exposes the move.
                    items.pop(0)
                    nodes[rules["ref"]]["length"] = "1"
                    nodes[types["S"]]["details"]["rules"] = nodes[types["R"]]["details"].pop("rules")
                elif mutation == "order":
                    items.reverse()
                else:
                    expr = next(v for v in nodes.values() if v.get("syntax_kind") == mutation)
                    expr["result_type"] = {"ref": types["Text"]}
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(data))

    def test_negation_cannot_publish_a_non_boolean_result(self):
        for operand in ("flag", "(x>=0)"):
            with self.subTest(operand=operand):
                source = ("world W {record R {x:Integer flag:Boolean rule:not "
                          + operand + "}} create W as w build mainBuild {world w}")
                text = resolve_application_sources({"a": source}, "a").to_json()
                self.assertEqual(from_graph_json(text).to_json(), text)
                data = json.loads(text)
                nodes = data["nodes"]
                integer = next(k for k, v in nodes.items() if v.get("name") == "Integer")
                expr = next(v for v in nodes.values() if v.get("syntax_kind") == "not_expr")
                expr["result_type"] = {"ref": integer}
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(data))
