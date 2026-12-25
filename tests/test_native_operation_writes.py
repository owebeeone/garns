"""Operation writes preserve selected identities across graph import."""
import json
import unittest

from garns.resolved_graph import from_graph_json, resolve_application_sources
from garns.resolved_graph.records import dumps_records, loads_records


SOURCE = """
module Ledger {
 public record Account { id: Text n: Integer }
 public resource Accounts of Account {identity(id) supplied}
 public resource Others of Account {identity(id) supplied}
 public record Entry { id: Text account: identity[Accounts] }
 public resource Entries of Entry {identity(id) supplied}
 public resource More of Entry {identity(id) supplied}
 public operation post(x: Text, e: identity[Entries]) {
   effects {
     set e.account {n = e.account.n + 1}
     let fresh = new Accounts {id = x, n = 2}
     new Entries {id = x, account = fresh}
   }
 }
}
world W { public create Ledger as ledger }
create W as w build mainBuild {world w}
"""


class WriteGraph(unittest.TestCase):
    def test_round_trip(self):
        for source in [SOURCE, SOURCE.replace("let fresh", "if true {let fresh")
                       .replace("account = fresh}", "account = fresh}}")]:
            text = resolve_application_sources({"a": source}, "a").to_json()
            self.assertEqual(from_graph_json(dumps_records(loads_records(text))).to_json(), text)

    def test_nested_destination(self):
        source = SOURCE.replace("set e.account {n = e.account.n + 1}", "").replace(
            "account: identity[Accounts]", "detail: Detail } public record Detail { account: identity[Accounts]"
        ).replace("account = fresh", "detail.account = fresh")
        text = resolve_application_sources({"a": source}, "a").to_json()
        self.assertEqual(from_graph_json(text).to_json(), text)

    def test_replay_destinations(self):
        text = resolve_application_sources({"a": SOURCE}, "a").to_json()
        for damage in ("redirect", "label", "collision"):
            graph = json.loads(text)
            nodes = graph["nodes"]
            ids = {n.get("name"): {"ref": key} for key, n in nodes.items()}
            if damage == "redirect":
                constructor, = [n for n in nodes.values() if n.get("syntax_kind") == "path"
                                and n.get("name_details", {}).get("referenced_declaration") == ids["Entries"]]
                constructor["name_details"]["referenced_declaration"] = ids["More"]
            elif damage == "label":
                position = SOURCE.index("n = e.account")
                label, = [n for n in nodes.values() if n.get("text") == "n"
                          and n["origin"]["start"] == position]
                label["text"] = "z"
            else:
                for token in nodes.values():
                    if token.get("text") == "fresh":
                        token["text"] = "Others"
            with self.subTest(damage=damage), self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))

    def test_identity_edges(self):
        text = resolve_application_sources({"a": SOURCE}, "a").to_json()
        for damage in ("receiver", "use", "binding", "constructor", "type"):
            graph = json.loads(text)
            nodes = graph["nodes"]
            ids = {n.get("name"): {"ref": key} for key, n in nodes.items()}
            paths = [n for n in nodes.values() if n.get("syntax_kind") == "path"]
            names = [n for n in nodes.values() if n.get("syntax_kind") == "name"]
            def references(items):
                return [n for n in items if n.get("name_details", {}).get(
                    "referenced_declaration") == ids["Accounts"]]
            declaration, use = references(names)
            self.assertIsNotNone(declaration["result_type"])
            self.assertEqual(declaration["result_type"], use["result_type"])
            local, = [p for p in references(paths) if p["result_type"]]
            constructor, = [p for p in references(paths) if not p["result_type"]]
            projections = [p for p in paths if "projection" in p]
            self.assertEqual(len(projections), 2)
            if damage == "receiver":
                projections[0]["projection"]["receiver"] = ids["Others"]
            elif damage == "type":
                local["result_type"] = None
            else:
                target = {"binding": declaration, "use": local, "constructor": constructor}[damage]
                target["name_details"]["referenced_declaration"] = ids["Others"]
            with self.subTest(damage=damage), self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))
