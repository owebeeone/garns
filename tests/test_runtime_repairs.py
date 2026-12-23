"""Application validation slots, marker inventory and checked query paths."""
import json
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


class RuntimeRepairs(unittest.TestCase):
    def verify(self, body, error=None):
        source = "world W {" + body + "} create W as w build mainBuild {world w}"
        docs = snapshots({"a": parse_document(source, "a")})
        for report in docs.analyze("a"), docs.check(), docs.check(), docs.analyze("a"):
            codes = [d["code"] for d in report["diagnostics"]]
            if error:
                self.assertIn(error, codes)
            else:
                self.assertEqual(codes, [])
                self.assertFalse(report["dependent_obligations"])
        return docs

    def test_computed_identity_arguments_in_both_modes(self):
        body = ("alias Id[value n:Integer]=Text record R {id:Text} "
                "resource Rows of R {identity Id[ARG]}")
        for arg, code in [("(1+1)*2", None), ("Missing", "E_NAME"),
                          ('"str"', "E_CONSTANT_OPERAND_TYPE"), ("1/1", "E_CONSTANT_UNSUPPORTED")]:
            self.verify(body.replace("ARG", arg), code)

    def test_context(self):
        body = ("signature V {function test(value:Text):Boolean} requires context v:V "
                "intent X:Text requires v.test($)")
        report = self.verify(body).analyze("a")
        self.assertEqual(report["exit_code"], 0)
        self.assertEqual([e["target"]["name"] for e in report["reference_edges"]], ["test"])
        self.verify("record Boolean {x:Text} " + body, "E_TYPE")
        for before, after, code in (
            ("v.test", "v.absent", "E_MEMBER"),
            ("Boolean", "Text", "E_TYPE"),
            ("Boolean", "Boolean throws Text", "E_TYPE"),
            ("value:Text", "value:Integer", "E_ARGUMENT_KIND"),
            ("test($)", "test()", "E_ARGUMENT_KIND"),
        ):
            self.verify(body.replace(before, after), code)

    def test_predicate(self):
        body = "requires pure function test(x:Text):Boolean predicate X(v:Text) = test(v)"
        report = self.verify(body).analyze("a")
        self.assertEqual([(e["origin"]["name"], e["target"]["name"])
                          for e in report["reference_edges"]], [("X", "test")])
        self.verify("record Boolean {x:Text} " + body, "E_TYPE")
        self.verify(body.replace("v:Text", "v:Integer"), "E_ARGUMENT_KIND")
        self.verify(body.replace("v:Text", "test:Text").replace("test(v)", "test(test)"), "E_TYPE")

    def test_marker(self):
        self.assertEqual(self.verify("trait Marker {}").analyze("a")["exit_code"], 0)
        self.verify("trait Marker {x:Missing}", "E_NAME")
        self.verify("trait Marker {x:Text}")

    def test_assignment_inputs(self):
        body = ("signature Generator {function make(value:Text):Integer function read():Text} "
                "requires context generator:Generator requires context value:Text "
                "intent Label:Text requires length($) > 0 "
                "record R {id:Label x:Integer assigned generator.make(INPUT) on insert}")
        for value in ("id", "value", "generator.read()"):
            wire = self.verify(body.replace("INPUT", value)).checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
        for value, code in (("Missing", "E_NAME"), ("generator.missing()", "E_MEMBER"),
                            ("generator.make(id)", "E_TYPE")):
            self.verify(body.replace("INPUT", value), code)

    def test_trait_field_inventory(self):
        for member in ("id:A", "use A as id", "use list[A] as id"):
            body = "trait T[type A] {" + member + "}"
            wire = self.verify(body).checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
            self.verify(body.replace(member, member.replace("A", "Missing")), "E_NAME")

    def test_use_requires_boolean_predicate(self):
        for declaration in ("record R {use Text as x requires EXPR}",
                            "trait A {use Text as x requires EXPR}",
                            "record R {id:Text} resource Rows of R {identity(id) supplied use Text as x requires EXPR}"):
            for expr in ("true", "false", "evaluate(true)", "1==1"):
                wire = self.verify(declaration.replace("EXPR", expr)).checked_graph("a").to_json()
                self.assertEqual(from_graph_json(wire).to_json(), wire)
            self.verify(declaration.replace("EXPR", "1"), "E_TYPE")
            self.verify(declaration.replace("EXPR", "Missing"), "E_NAME")

    def test_field_policy_branches_and_typed_items(self):
        for role in ("default EXPR", "assigned EXPR on insert"):
            template = "record R {id:Text tags:set[Text] " + role + "}"
            for condition in ("true", "false"):
                value = condition + ' ? {"a","b"} : {"c"}'
                body = template.replace("EXPR", value)
                wire = self.verify(body).checked_graph("a").to_json()
                self.assertEqual(from_graph_json(wire).to_json(), wire)
                self.verify(body.replace('"b"', 'Missing'), "E_NAME")
                self.verify(body.replace('"c"', '1'), "E_CONSTANT_OPERAND_TYPE")

    def test_field_policy_callback_coverage(self):
        body = ("signature Clock {function next(id:Text):Text function make():Text} "
                "requires context clock:Clock record R {id:Text x:Text EXPR} "
                "resource Rows of R {identity(id) supplied unique(id)} query q(){select {Rows}}")
        for expr in ('default clock.next(clock.make())',
                     'assigned clock.make() ++ clock.next(id) on insert',
                     'default true?clock.next(id):clock.make()'):
            docs = self.verify(body.replace("EXPR", expr))
            report = docs.analyze("a")
            self.assertEqual(report["exit_code"], 0)
            self.assertEqual(sorted(e["target"]["name"] for e in report["reference_edges"]),
                             ["Rows", "make", "next"])
            wire = docs.checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
        for expr, code in [('assigned clock.missing(id) ++ "x" on insert', "E_MEMBER"),
                           ('default clock.next(Missing) ++ "x"', "E_NAME"),
                           ('assigned clock.next(id) ++ 1 on insert', "E_TYPE")]:
            self.verify(body.replace("EXPR", expr), code)
        self.verify(body.replace("EXPR", "default clock.next(id)").replace("next(id:Text)", "next(id:Integer)"),
                    "E_ARGUMENT_KIND")

    query = ("record R {id:Text} resource Rows of R {identity(id) supplied} "
             "record S {id:Integer parent:identity[Rows]} resource Links of S {identity(id) supplied} "
             "query q(owner:Text) {from Links as edge where edge.parent.id==owner show edge}")

    def test_projection(self):
        for body in (self.query, self.query.replace("owner:Text", "owner:identity[Links]")
                     .replace("==owner", "==owner.parent.id")):
            docs = self.verify(body)
            report = docs.analyze("a")
            self.assertEqual(report["exit_code"], 0)
            self.assertEqual({e["target"]["name"] for e in report["reference_edges"]}, {"Links", "Rows"})
            wire = docs.checked_graph("a").to_json()
            self.assertEqual(from_graph_json(wire).to_json(), wire)
            graph = json.loads(wire)
            parts = [n for n in graph["nodes"].values()
                     if n.get("syntax_kind") == "postfix_part" and n.get("view") == "name"]
            self.assertGreaterEqual(len(parts), 2)
            result = next(n["result_type"] for n in graph["nodes"].values() if n.get("view") == "projection")
            hop = next(n for n in parts if graph["nodes"][n["name_details"]["referenced_declaration"]["ref"]]["name"] == "parent")
            hop["result_type"] = result
            with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                from_graph_json(json.dumps(graph))
            hop["result_type"] = None
            for part in parts:
                link = part.pop("name_details")
                part["view"] = "structural"
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(graph))
                part.update(name_details=link, view="name")

    def test_projection_rejections(self):
        self.verify(self.query.replace("parent.id", "parent.missing"), "E_MEMBER")
        self.verify(self.query.replace("owner:Text", "owner:Integer"), "E_TYPE")
        self.verify(self.query.replace("parent:identity", "parent:optional identity"), "E_NATIVE_REPORT_UNSUPPORTED")

    def test_required_relationship_query(self):
        body = self.query.replace("parent:identity[Rows]", "identity parent:Rows { deletion cascade }").replace(
            "owner:Text", "owner:identity[Rows]").replace("parent.id", "parent")
        for declaration in ("identity parent:Rows { deletion cascade }", "parent:identity[Rows]"):
            source = body.replace("identity parent:Rows { deletion cascade }", declaration)
            for expr in ("edge.parent==owner", "owner==edge.parent", "edge.parent==edge.parent"):
                docs = self.verify(source.replace("edge.parent==owner", expr))
                wire = docs.checked_graph("a").to_json()
                self.assertEqual(from_graph_json(wire).to_json(), wire)
            self.verify(source.replace("owner:identity[Rows]", "owner:identity[Links]"), "E_TYPE")
            self.verify(source.replace("owner:identity[Rows]", "owner:Text"), "E_TYPE")

    def test_relationship_modifier_scope(self):
        for ty in ("Rows", "identity[Rows]"):
            field = "identity parent:" + ty + " { deletion policy.optional }"
            path = self.query.replace("parent:identity[Rows]", field)
            direct = path.replace("owner:Text", "owner:identity[Rows]").replace("parent.id", "parent")
            for source in (direct, path):
                wire = self.verify(source).checked_graph("a").to_json()
                self.assertEqual(from_graph_json(wire).to_json(), wire)
            self.verify(path.replace("deletion", "optional deletion"), "E_NATIVE_REPORT_UNSUPPORTED")
        self.verify(self.query.replace("parent:identity[Rows]", "identity parent:Rows {optional}")
                    .replace("owner:Text", "owner:identity[Rows]").replace("parent.id", "parent"), "E_TYPE")
