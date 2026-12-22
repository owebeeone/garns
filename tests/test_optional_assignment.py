"""Generic type definitions, concrete uses and directional runtime assignment."""
import json
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


def documents(body):
    source = "world W {" + body + "} create W as w build mainBuild {world w}"
    return snapshots({"a": parse_document(source, "a")})


class OptionalAssignment(unittest.TestCase):
    def verify(self, body, error=None, *, generic=False, publish=True):
        docs = documents(body)
        for report in docs.check(), docs.analyze("a"), docs.check(), docs.analyze("a"):
            with self.subTest(body=body, mode=report["mode"]):
                self.assertEqual(report["exit_code"], int(bool(error)), report["diagnostics"])
                if error:
                    self.assertIn(error, [d["code"] for d in report["diagnostics"]])
                if report["mode"] == "analysis":
                    self.assertEqual(report["dependent_obligations"], [])
                elif generic:
                    self.assertTrue(report["dependent_obligations"])
        if publish and not error:
            live = docs.checked_graph("a")
            wire = live.to_json()
            imported = from_graph_json(wire)
            self.assertEqual(imported.to_json(), wire)
            return live, imported

    def test_inventory(self):
        for ty in ("optional[T]", "list[T]", "optional[list[T]]", "object[Text,T]"):
            prefix = "type A[type T]=" + ty + " "
            self.verify(prefix, generic=True)
            self.verify(prefix + "record R {x:A[Text]}", generic=True)
        self.verify("type A[type T]=optional[T] type B[type U]=A[U] record R {x:B[Text]}", generic=True)
        self.verify("type A[type T]=Missing", "E_NAME")

    def test_arguments(self):
        prefix = "type A[type T]=optional[T] record R {x:"
        for arg, error in (("A[Missing]", "E_NAME"), ("A[1]", "E_ARGUMENT_KIND"), ("A", "E_TYPE")):
            self.verify(prefix + arg + "}", error)
        for default in ("0.1", "null"):
            self.verify(prefix + "A[Float64] default " + default + "}", generic=True, publish=False)
        self.verify(prefix + "A[Float64] default false}", "E_CONSTRAINT")

    def test_predicates(self):
        prefix = "predicate p(x:optional Float64)=true predicate q(y:Float64)="
        for arg in ("y", "null", "(null)", "x=null"):
            self.verify(prefix + "p(" + arg + ")")
        self.verify(prefix + "p(false)", "E_ARGUMENT_KIND")
        self.verify(prefix + "length(null)>1", "E_ARGUMENT_KIND")
        self.verify("predicate p(x:optional Float64)=true predicate q(y:optional Float64)=p(y)")
        self.verify("type A[type T]=optional[T] predicate p(x:A[Float64])=true predicate q(y:Float64)=p(y)", generic=True)

    def test_reverse_needs_proof(self):
        prefix = "predicate p(x:Float64)=true predicate q(y:optional Float64,z:optional Float64)="
        for body in ("y!=null and p(y)", "y==null or p(y)"):
            self.verify(prefix + body)
        for body in ("p(null)", "p(y)", "y!=null and p(z)", "y==null and p(y)"):
            self.verify(prefix + body, "E_ARGUMENT_KIND")

    def test_derived(self):
        self.verify("record R {x:Float64 derived y:optional[Float64]=x}")
        self.verify("record R {x:optional[Float64] derived y:Float64=x}", "E_TYPE")
        self.verify("record R {x:Float64 derived y:optional[Float64]=null}")
        self.verify("record R {x:Float64 derived y:Float64=null}", "E_TYPE")

    def test_bound_targets(self):
        for left, right in (("Float64", "Text"), ("Text", "Float64")):
            body = f"type A[type T]=optional[T] record R {{x:A[{left}] y:A[{right}]}}"
            for graph in self.verify(body, generic=True):
                fields = graph.world("W").find(("R",)).fields()
                for field, name in zip(fields, (left, right), strict=True):
                    alias = field.declared_type
                    self.assertEqual(alias.arguments[0].name, name)
                    self.assertEqual(alias.base_type.name, "optional")
                    self.assertEqual(alias.base_type.arguments[0].name, name)

    def test_null_import_requires_optional(self):
        graph = documents("record R {x:Float64 derived y:optional[Float64]=null}").checked_graph("a")
        data = json.loads(graph.to_json())
        nodes = data["nodes"]
        scalar = next(key for key, node in nodes.items() if node.get("name") == "Float64")
        for node in nodes.values():
            if node.get("tag") == "expression":
                node["result_type"] = {"ref": scalar}
        with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
            from_graph_json(json.dumps(data))

    def test_nominal_payload(self):
        prefix = "type I=Integer requires $>0 predicate p(x:optional[I])=true "
        self.verify(prefix + "predicate q(y:Integer)=p(y)", "E_ARGUMENT_KIND")
        self.verify(prefix + "predicate q(y:I)=p(y)", publish=False)

    def test_guarded_nominal(self):
        for target in ("I", "optional[I]", "Integer", "optional[Integer]"):
            prefix = ("type I=Integer requires $>0 predicate p(x:" + target +
                      ")=true predicate q(y:optional[I])=")
            for guard in ("y!=null and ", "y==null or "):
                error = "E_ARGUMENT_KIND" if "Integer" in target else None
                self.verify(prefix + guard + "p((y))", error, publish=False)
            if target != "optional[I]":
                self.verify(prefix + "p(y)", "E_ARGUMENT_KIND")

    def test_comparison_carrier(self):
        for body in ("y>0", "y==0", "y+1>0"):
            self.verify("type I=Integer requires $>0 predicate q(y:I)=" + body)

    def test_requirement_shorthand(self):
        for call in ("p", "p($)"):
            prefix = "predicate p(x:optional[Integer])=true type I="
            self.verify(prefix + "Integer requires " + call, publish=False)
            self.verify(prefix + "Text requires " + call, "E_ARGUMENT_KIND")

    def test_nested_guard_scope(self):
        prefix = ("type I=Integer requires $>0 predicate p(x:I)=true "
                  "predicate q(y:optional[optional[I]])=")
        guarded = "y!=null and (y!=null and p(y))"
        self.verify(prefix + guarded, publish=False)
        self.verify(prefix + "y!=null and p(y)", "E_ARGUMENT_KIND")
        self.verify(prefix + "(" + guarded + ") and p(y)", "E_ARGUMENT_KIND")
