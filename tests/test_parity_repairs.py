"""Cross-mode checks for the first application parity repairs."""
import json
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


class ApplicationRepairs(unittest.TestCase):
    def verify(self, body, error=None, prefix="", publish=False):
        source = prefix + " world W {" + body + "} create W as w build mainBuild {world w}"
        docs = snapshots({"a": parse_document(source, "a")})
        for report in docs.check(), docs.analyze("a"), docs.check(), docs.analyze("a"):
            self.assertEqual(report["exit_code"], int(bool(error)), report["diagnostics"])
            if error:
                self.assertIn(error, [d["code"] for d in report["diagnostics"]])
            if report["mode"] == "analysis":
                self.assertFalse(report["dependent_obligations"])
        if publish:
            wire = docs.checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
            return json.loads(wire)

    def test_relationship(self):
        rows = "record R {id:Text} resource Rows of R {identity(id) supplied} query q(){select {Rows}}"
        for ty in ("optional Rows", "optional[Rows]", "optional[identity[Rows]]"):
            doc = self.verify("record Child {identity parent:" + ty +
                              " {inverse kids deletion detach}} " + rows, publish=True)
            self.assertIn("kids", json.dumps(doc))
        self.verify("record Child {parent:optional Rows} " + rows, "E_ARGUMENT_KIND")

    def test_variants(self):
        for field, error in (("E default E.a", None), ("optional[E] default E.a", None),
                             ("E|Text default E.a", None), ("list[E] default [E.a,E.b]", None),
                             ("list[E] default [E.a,F.b]", "E_CONSTRAINT"),
                             ("E default F.a", "E_CONSTRAINT"), ("E default E.c", "E_MEMBER")):
            self.verify("enum E {a,b} enum F {a,b} record R {x:" + field + "}", error)
        self.verify("create V as v record R {x:v.E default v.E.a}", prefix="module V {public enum E {a,b}}")

    def test_component_constraints(self):
        for slot in ("component P: V", "module P: V.Surface"):
            self.verify("create V as v create Use[v] as u", None,
                        "module V {} module Use[" + slot + "] {}", True)
        self.verify("create U as v create Use[v] as u", "E_CONSTRAINT",
                    "module V {} module U {} module Use[component P: V] {}")
        generic = "module V[public type T] {} module Use[component P: V[Integer]] {}"
        self.verify("create V[Integer] as v create Use[v] as u", None, generic, True)
        self.verify("create V[Text] as v create Use[v] as u", "E_CONSTRAINT", generic)
        self.verify("create V[Integer] as v create Use[v] as u", None,
                    "module V[public type T] {} module Use[public module P] {public create P as fresh}", True)

    def test_guard(self):
        guard = 'record R {x:optional[Text] rule:x==null or x=="a" or x=='
        self.verify(guard + '"b"}')
        self.verify(guard + "1}", "E_COLLECTION_TYPE")

    def test_key(self):
        for ty, literal, malformed in (
            ("Boolean", "true", "bad"), ("Integer", "0", "01"), ("Integer", "11", "01"),
            ("Text", '""', ' "a" '), ("Text", '"ab"', ' "a"'), ("optional Text", "null", "bad"),
        ):
            body = "record R {x:" + ty + " id:Integer} resource Rows of R {identity(id) supplied " + (
                "unique(id) when row.x==" + literal + "} query q(){select {Rows}}")
            doc = self.verify(body, publish=True)
            leaf = next(n for n in doc["nodes"].values() if n.get("text") == literal and n.get("tag") == "syntax")
            leaf["text"] = malformed
            with self.assertRaisesRegex(Exception, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(doc))
        self.verify(body.replace("optional Text", "Boolean").replace("==null", "==1"), "E_COLLECTION_TYPE")

    def test_remove(self):
        body = ("value Gone {id:Integer} record R {id:Integer on Gone(id) {remove Rows for id}} "
                "resource Rows of R {identity(id) supplied}")
        self.verify(body)
        self.verify(body.replace("Integer", "Text", 1), "E_TYPE")
        self.verify(body.replace("for id", "for other"), "E_TYPE")

    def test_validation(self):
        body = "requires pure function test(x:Text):Boolean intent X:Text requires test($)"
        self.verify(body, publish=True)
        self.verify(body.replace("x:Text", "x:Integer"), "E_ARGUMENT_KIND")
        self.verify(body.replace("Boolean", "Text"), "E_TYPE")
        self.verify(body.replace("test($)", "test()"), "E_ARGUMENT_KIND")
