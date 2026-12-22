"""Inverse roles and closed object shapes in the native checker."""
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


JSON = "value J=null|Text|Boolean|ExactNumber|list[J]|object[Text,J] "


class ShapeRules(unittest.TestCase):
    def both(self, body, error=None):
        source = "world W {" + body + "} create W as w build mainBuild {world w}"
        docs = snapshots({"a": parse_document(source, "a")})
        for report in docs.check(), docs.analyze("a"), docs.analyze("a"), docs.check():
            errors = [d["code"] for d in report["diagnostics"]]
            if error:
                self.assertIn(error, errors, body)
                self.assertEqual(report["exit_code"], 1)
            else:
                self.assertFalse(errors, (body, errors))
                self.assertTrue(report["complete"], body)
        return docs

    def test_inverse_role(self):
        for ty in ("Integer", "optional[Text]", "list[Integer]"):
            self.both("record R {x:" + ty + " inverse items}", "E_INVERSE_ROLE")
        self.both("record R {inverse:Text x:Text default \"inverse\"}")
        prefix = ("record P {id:Text} resource Rows of P {identity(id) supplied} "
                  "type Ref=identity[Rows] ")
        for ty in ("identity[Rows]", "optional[identity[Rows]]", "Ref"):
            self.both(prefix + "record R {x:" + ty + " inverse items}")

    def test_inverse_wire(self):
        docs = self.both("record P {id:Text} resource Rows of P {identity(id) supplied} "
                         "record R {id:Text x:identity[Rows] inverse items} "
                         "resource Items of R {identity(id) supplied}")
        wire = docs.checked_graph("a").to_json()
        self.assertEqual(from_graph_json(wire).to_json(), wire)

    def test_shape_before_json(self):
        for ty in ("J|S", "S|J", "S", "optional[S]"):
            body = JSON + "record S {enabled:Boolean} record R {x:" + ty + " default {enabled=%s}}"
            self.both(body % "true")
            self.both(body % '"yes"', "E_CONSTANT_OPERAND_TYPE")
            self.both(body % "missing", "E_NAME")
            self.both(body % "null", "E_CONSTRAINT")
            self.both(body % "true,enabled=false", "E_DUPLICATE")
        self.both(JSON + 'record R {x:J default {enabled="yes"}}')

    def test_nested(self):
        body = (JSON + "intent Positive:Integer requires $>0 record Inner {n:Positive} "
                "record Outer {child:Inner flags:list[Boolean]} "
                "record R {x:J|Outer default {flags=[true],child={n=2}}}")
        self.both(body)
        self.both(body.replace("n=2", "n=0"), "E_CONSTRAINT")
        self.both(body.replace("child=", "other="), "E_TYPE")
        self.both(body.replace("flags=[true],", ""), "E_CONSTRAINT")
        self.both(body.replace("[true]", '["yes"]'), "E_CONSTANT_OPERAND_TYPE")

    def test_competing_records(self):
        self.both(JSON + "record A {flag:Boolean} record B {flag:Text} "
                  "record R {x:J|A|B default {flag=true}}", "E_NAME")

    def test_bound_shape(self):
        body = (JSON + "record S[type T] {enabled:T} "
                'record R {x:J|S[Text] default {enabled="yes"} y:S[Boolean] default {enabled=true}}')
        self.both(body)
        self.both(body.replace("S[Text]", "S[Boolean]"), "E_CONSTANT_OPERAND_TYPE")

    def test_block_role(self):
        self.both("record R {use Integer as x {inverse items}}", "E_INVERSE_ROLE")
        self.both("record P {id:Text} resource Rows of P {identity(id) supplied} "
                  "record R {use identity[Rows] as x {inverse items}}")

    def test_generic_role(self):
        for ty in ("T", "optional[T]", "list[T]", "optional[list[T]]"):
            source = "module M[type T] {record R {x:" + ty + " inverse items}}"
            report = snapshots({"a": parse_document(source, "a")}).check()
            errors = [d["code"] for d in report["diagnostics"]]
            if "list" in ty:
                self.assertIn("E_INVERSE_ROLE", errors, ty)
            else:
                self.assertFalse(errors, ty)
                self.assertTrue(report["dependent_obligations"], ty)

    def test_union_constraint(self):
        for ty in ("Positive|Text", "Text|Positive"):
            body = (JSON + "intent Positive:Integer requires $>0 record S {n:" + ty +
                    "} record R {x:J|S default {n=%s}}")
            self.both(body % "0", "E_CONSTRAINT")
            self.both(body % "1")
            self.both(body % '"abc"')
            self.both((body % "0").replace(ty, "Positive|Integer"))
