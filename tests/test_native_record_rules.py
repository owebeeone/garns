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
