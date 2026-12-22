"""External resource types in declaration, use and target admission."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


def documents(source):
    return snapshots({"a": parse_document(source, "a")})


class ExternalTypes(unittest.TestCase):
    def test_slots_and_consumers(self):
        source = ("world W {signature S {function f(x:external resource):optional[external\nresource]} "
                  "requires context c:S record R {id:Text x:external resource "
                  "derived y:optional[external resource]=c.f(x)} resource Rows of R {identity(id) supplied} "
                  "query q(z:external resource) {from Rows as r show r.id}} "
                  "create W as w build mainBuild {world w}")
        for old, new, code in [("", "", None), ("f(x)", "f(id)", "E_ARGUMENT_KIND"),
                               ("f(x)", "f()", "E_ARGUMENT_KIND"), ("r.id", "r.bad", "E_MEMBER"),
                               ("optional[external\nresource]", "Text", "E_TYPE")]:
            with self.subTest(new=new):
                d = documents(source.replace(old, new))
                for r in d.check(), d.analyze("a"), d.check():
                    self.assertEqual([x["code"] for x in r["diagnostics"]], [code] if code else [])
                    self.assertEqual([x["name"] for x in r["external_bindings"]], ["c"])

    def test_target_constraint(self):
        prefix = ("module M {public extern resource Blob {identity Text} public record R {id:Text} "
                  "public resource Rows of R {identity(id) supplied}} create M as m "
                  "module Need[target X:external resource] {} ")
        self.assertEqual(documents(prefix+"create Need[m.Blob] as n").check()["exit_code"], 0)
        for value, code in [("m.Rows", "E_CONSTRAINT"), ("1", "E_ARGUMENT_KIND"), ("missing", "E_NAME")]:
            self.assertEqual(documents(prefix+"create Need["+value+"] as n").check()["diagnostics"][0]["code"], code)
        prefix += "module Outer[target Y] {create Need[Y] as n} "
        d = documents(prefix)
        self.assertTrue(d.check()["dependent_obligations"])
        self.assertEqual(d.check(True)["exit_code"], 3)
        good, bad = "create Outer[m.Blob] as a ", "create Outer[m.Rows] as b "
        self.assertEqual(documents(prefix+good).check()["exit_code"], 0)
        for uses in good+bad, bad+good:
            self.assertEqual([x["code"] for x in documents(prefix+uses).check()["diagnostics"]], ["E_CONSTRAINT"])

    def test_associated_target_and_graph(self):
        d = documents("module P {public signature S {associated target X:external resource "
                      "function get(x:identity[X]):Bytes}}")
        self.assertEqual(d.check()["diagnostics"], [])
        d = documents("world W {record R {x:optional[external resource]}} "
                      "create W as w build mainBuild {world w}")
        field = next(x for x in d.check()["declarations"] if x["name"] == "x")
        self.assertEqual(field["resolved"]["arguments"][0]["name"], "external resource")
        raw = d.checked_graph("a").to_json()
        self.assertIn("external resource", raw)
        self.assertEqual(from_graph_json(raw).to_json(), raw)

    def test_runtime_input_still_not_a_constant(self):
        for arg, code in [('"constant"', None), ("n", "E_CONSTANT_OPERAND_TYPE"), ("missing", "E_NAME")]:
            d = documents("module M[value P:Text] {} world W {requires value n:Text create M["+arg+"] as m} "
                          "create W as w build mainBuild {world w}")
            for r in d.check(), d.analyze("a"):
                self.assertEqual([x["code"] for x in r["diagnostics"]], [code] if code else [])
