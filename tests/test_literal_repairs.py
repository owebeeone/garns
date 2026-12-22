"""Enum construction, unambiguous object defaults and derived conditionals."""
import json
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


class LiteralRepairs(unittest.TestCase):
    def both(self, body, error=None):
        source = "world W {" + body + "} create W as w build mainBuild {world w}"
        docs = snapshots({"a": parse_document(source, "a")})
        for report in docs.check(), docs.analyze("a"), docs.check(), docs.analyze("a"):
            self.assertEqual(report["exit_code"], int(bool(error)), report["diagnostics"])
            if error:
                self.assertIn(error, [d["code"] for d in report["diagnostics"]])
        return docs

    def test_enum(self):
        body = "enum E {a,b} enum F {a,b} record R {x:E} operation p(){effects {new R {x=E.a}}}"
        self.both(body)
        self.both(body.replace("E.a", "F.a"), "E_CONSTRAINT")
        self.both(body.replace("E.a", "E.z"), "E_MEMBER")

    def test_object(self):
        body = "type K=Text record R {x:object[K,Integer] default {a=1,b=2}}"
        self.both(body)
        for value, error in (("a=2", "E_DUPLICATE"), ("b.c=2", "E_TYPE"), ("b=null", "E_CONSTRAINT"),
                             ("b=missing", "E_NAME"), ('b="x"', "E_CONSTANT_OPERAND_TYPE")):
            self.both(body.replace("b=2", value), error)
        self.both("record R {x:object[Text,object[Text,Integer]] default {a={b=2}}}")
        tree = "value J=null|Text|Boolean|ExactNumber|list[J]|object[Text,J] "
        self.both(tree + 'record R {x:J default {a=true,b={name="t",n=123,d=0.2}}}')
        self.both(tree + 'record R {x:J default {a={name=missing}}}', "E_NAME")

        self.both(tree + 'record R {x:J default {a=[true],b=[],c=[{a=[1, false]}]}}')
        self.both(tree + 'record R {x:J default {a=[true,missing]}}', "E_NAME")
        for arms in ("ExactNumber|Float64", "Float64|ExactNumber"):
            self.both("record R {x:object[Text," + arms + "] default {a=0.2}}", "E_CONSTANT_UNSUPPORTED")

    def test_transparent_branches(self):
        for body in ("type T=Boolean record R {x:T derived z=x ? 1 : 2}",
                     'type T=Text record R {x:T derived z=true ? x : "a"}',
                     'type T=Text record R {x:T derived z=true ? "a" : x}'):
            wire = self.both(body).checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
        self.both("type T=Text record R {x:T derived z=x ? 1 : 2}", "E_TYPE")

    def test_conditional(self):
        body = 'record R {x:Text derived log = x=="dev" ? "DEBUG" : x=="test" ? "TEST" : "INFO"}'
        wire = self.both(body).checked_graph("a").to_json()
        self.assertEqual(from_graph_json(wire).to_json(), wire)
        nodes = json.loads(wire)
        values = list(nodes["nodes"].values())
        choice = next(n for n in values if n.get("syntax_kind") == "conditional")
        choice["result_type"] = next(n["result_type"] for n in values if n.get("syntax_kind") == "comparison")
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(nodes))
        self.both(body.replace('x=="dev"', 'x'), "E_TYPE")
        self.both(body.replace('"INFO"', "1"), "E_TYPE")
        self.both(body.replace('x=="dev"', 'true').replace('"INFO"', 'missing'), "E_MEMBER")
