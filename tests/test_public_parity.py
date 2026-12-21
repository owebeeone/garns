"""Synthetic parity cases for declaration bodies and single-resource reads."""
import json
import unittest

from garns import parse_document
from garns._snapshot import snapshots
from garns.resolved_graph import from_graph_json


def documents(source):
    return snapshots({"a": parse_document(source, "a")})


def read(body):
    return documents(
        "world App {record Row {id:Text active:Boolean} "
        "resource Rows of Row {identity(id) supplied} "
        "query q(x:Text) {" + body + "}} create App as app build mainBuild {world app}"
    )


class PublicParity(unittest.TestCase):
    def test_host_and_metadata_references(self):
        result = documents(
            "module M {signature S {function f(x:Text):Integer} requires context c:S "
            "requires pure function next(x:optional Text):optional Integer "
            "requires value a:Text record R {id:Integer} requires task go(r:R) unique_active(r.id) "
            "primitive Unix {unit millisecond epoch unix} format F:Text {canonical Text}}"
        ).check()
        self.assertEqual(result["diagnostics"], [])
        self.assertCountEqual([b["name"] for b in result["external_bindings"]],
                              ["c", "next", "a", "go"])

    def test_invalid_declarations(self):
        for body, code in [
            ("primitive P {base Missing}", "E_NAME"),
            ("format F:Text {canonical Missing}", "E_NAME"),
            ("signature S {function f(x:Text):Text throws Missing}", "E_NAME"),
            ("requires pure function f(x:Missing):Text", "E_NAME"),
            ("record R {id:Integer} requires task go(r:R) unique_active(r.bad)", "E_MEMBER"),
            ("record R {a:optional[Text] default 1}", "E_CONSTANT_OPERAND_TYPE"),
            ("record R {identity a:optional[Integer]}", "E_TYPE"),
        ]:
            with self.subTest(body=body):
                result = documents("module M {" + body + "}").check()
                self.assertIn(code, [d["code"] for d in result["diagnostics"]])

    def test_optional_forms(self):
        result = documents(
            "module M {record R {id:Integer} resource Rows of R {identity(id) supplied} "
            "record B {identity a:optional identity[Rows] identity b:identity[Rows] "
            "x:optional Text default null y:optional[Integer] default 4}}"
        ).check()
        self.assertEqual(result["diagnostics"], [])

    def test_clause_graph(self):
        for body in (
            "from Rows as r where r.id == x and r.active show x=r.id order r.id ascending bounded 10",
            "select {from Rows as r where r.id == x show r}",
        ):
            with self.subTest(body=body):
                docs = read(body)
                for report in docs.check(), docs.analyze("a"):
                    self.assertEqual(report["exit_code"], 0, report["diagnostics"])
                wire = docs.checked_graph("a").to_json()
                self.assertEqual(from_graph_json(wire).to_json(), wire)
                graph = json.loads(wire)
                source = next(n for n in graph["nodes"].values()
                              if n.get("syntax_kind") == "path" and n["view"] == "name"
                              and n["result_type"] is None)
                source.pop("name_details")
                source["view"] = "structural"
                with self.assertRaisesRegex(ValueError, "E_GRAPH_FORMAT"):
                    from_graph_json(json.dumps(graph))

    def test_invalid_clause(self):
        for expr, code in [("where r.id", "E_TYPE"), ("show r.bad", "E_MEMBER"),
                           ("where r.id == 5", "E_TYPE"), ("order r.bad ascending", "E_MEMBER")]:
            with self.subTest(expr=expr):
                docs = read("from Rows as r " + expr)
                for report in docs.check(), docs.analyze("a"):
                    self.assertIn(code, [d["code"] for d in report["diagnostics"]])

    def test_query_admission_precedes_publication(self):
        for name, expr, code in [
            ("Rows", "where r.id == Rows", "E_MEMBER"),
            ("Rows", "", "E_MEMBER"),
            ("x", "where length(r.id) == 4", "E_NATIVE_REPORT_UNSUPPORTED"),
        ]:
            with self.subTest(expr=expr):
                docs = documents(
                    "world App {record Row {id:Text} resource Rows of Row {identity(id) supplied} "
                    f"query q({name}:Text) {{from Rows as r {expr} show r.id}}}} "
                    "create App as app build mainBuild {world app}"
                )
                for report in docs.check(), docs.analyze("a"):
                    self.assertIn(code, [d["code"] for d in report["diagnostics"]])
                with self.assertRaisesRegex(ValueError, code):
                    docs.checked_graph("a")

    def test_whole_row_cannot_switch_resource(self):
        docs = documents(
            "world App {record Row {id:Text} resource Rows of Row {identity(id) supplied} "
            "resource Others of Row {identity(id) supplied} query q() {from Rows as r show r}} "
            "create App as app build mainBuild {world app}"
        )
        wire = docs.checked_graph("a").to_json()
        self.assertEqual(from_graph_json(wire).to_json(), wire)
        graph = json.loads(wire)
        nodes = graph["nodes"]
        other = next(k for k, n in nodes.items() if n.get("name") == "Others")
        operand = max((n for n in nodes.values() if n.get("syntax_kind") == "path"),
                      key=lambda n: nodes[n["syntax"]["ref"]]["origin"]["start"])
        operand["name_details"]["referenced_declaration"]["ref"] = other
        with self.assertRaisesRegex(ValueError, "query operand refers to another resource"):
            from_graph_json(json.dumps(graph))
