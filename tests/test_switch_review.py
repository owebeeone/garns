"""Phase 5 review reproductions through the public integration boundary."""
from contextlib import redirect_stdout, redirect_stderr
from decimal import Decimal
import io
import json
from pathlib import Path
import tempfile
import unittest

from garns import _commands, parse_document
from garns._snapshot import load, snapshots
from garns.resolved_graph import from_documents, from_graph_json


ROOT = " create App as app build mainBuild {world app}"
VIEW = ("world App {record R {id:Text} resource S of R {identity(id) supplied unique(id)} "
        "view V of R {key(id) select {from S show id=row.id}} query q(){select {V}}}" + ROOT)


class SwitchReview(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.path = Path(temp.name).resolve() / "app.garns"

    def both(self, text, passed):
        batch = snapshots({"a": parse_document(text, "a")})
        for report in (batch.check(), batch.analyze("a")):
            self.assertEqual(report["exit_code"] == 0, passed, report["diagnostics"])

    def test_checked_construction(self):
        for clause, valid in [("", True), ("from Missing selecting missing with", False)]:
            self.both("world App {record R {x:Integer} operation P() {effects {new R "
                      + clause + " {x=1}}}}" + ROOT, valid)

    def test_body_checks(self):
        self.both("world App {record R {id:Text rule:missing==id}}" + ROOT, False)
        self.both("world App {}" + ROOT + " deployment mainDeployment {authority missing for app}", False)
        self.both(VIEW, True)
        self.both(VIEW.replace("from S", "from S as row"), True)
        self.both(VIEW.replace("from S", "from V"), False)

    def test_graph_constraints(self):
        source = "world App {record R {id:Text} resource S of R {identity(id) supplied unique(id)}}" + ROOT
        live = from_documents({"a": parse_document(source, "a")}, "a")
        def constraints(graph):
            resource, = graph.world("App").resources()
            clause, = resource.constraints()
            self.assertEqual(clause["node"], "unique_clause")
            self.assertEqual(clause["span"]["file"], "a")
            self.assertEqual(clause["children"][2]["node"], "path_list")
            return clause
        self.assertEqual(constraints(live), constraints(from_graph_json(live.to_json())))

    def test_exact_integer(self):
        digits = "9" * 5000
        self.path.write_text("alias A=" + digits)
        actual = load([self.path]).check()["declarations"][0]["value"]
        self.assertIs(type(actual), int)
        self.assertEqual(actual, 10**5000 - 1)
        output = io.StringIO()
        with redirect_stdout(output), redirect_stderr(io.StringIO()):
            self.assertEqual(_commands.main(["check", str(self.path), "--json"]), 0)
        report = json.loads(output.getvalue(), parse_int=Decimal)
        self.assertEqual(report["declarations"][0]["value"], Decimal(digits))

    def test_cache_payload_damage(self):
        self.path.write_text("world A {} create B as app build mainBuild {world app}")
        cache = self.path.parent / "cache"
        def analyze():
            return load([self.path], cache).analyze(str(self.path))
        original = analyze()
        self.assertEqual(original["exit_code"], 1)
        entry, = cache.iterdir()
        before = entry.read_bytes()
        after = before.replace(b'"B"', b'"A"')
        self.assertNotEqual(before, after)
        entry.write_bytes(after)
        self.assertEqual(analyze(), original)

    def test_import_location(self):
        self.path.write_text('\nimport "bad.garns" as bad')
        for exists in (False, True):
            if exists:
                self.path.with_name("bad.garns").write_bytes(b"\xff")
            with self.assertRaises(ValueError) as failure:
                load([self.path])
            self.assertEqual(failure.exception.code, "E_IMPORT_LOAD")
            origin = failure.exception.origin
            self.assertEqual((origin["file"], origin["line"]), (str(self.path), 2))

    def test_operation_signatures(self):
        for params, valid in [("r:R", True), ('r:Text default "ok"', True),
                              ("r:R,r:R", False), ("r:Text default missing", False),
                              ("r:Text {default missing}", False), ("r:Text {default 1}", False),
                              ('r:Text {default "ok"}', True), ("r:Text default 1", False)]:
            with self.subTest(params=params):
                self.both("world App {record R {x:Integer} operation P(" + params
                          + ") {effects {new R {x=1}}}}" + ROOT, valid)

    def test_constraint_order(self):
        source = ("world App {record R {id:Text x:Text} resource S of R "
                  "{identity(id) supplied unique(id) unique(x)}}" + ROOT)
        live = from_documents({"a": parse_document(source, "a")}, "a")
        for graph in (live, from_graph_json(live.to_json())):
            resource, = graph.world("App").resources()
            first, second = resource.constraints()
            self.assertLess(first["span"]["column"], second["span"]["column"])
        document = json.loads(live.to_json())
        nodes = document["nodes"]
        resource = next(n for n in nodes.values() if n.get("view") == "resource")
        sequence = nodes[resource["details"]["constraints"]["ref"]]
        sequence["representation"]["items"].reverse()
        with self.assertRaisesRegex(ValueError, "reversed resource constraints"):
            from_graph_json(json.dumps(document))

    def test_constraint_shape(self):
        source = ("world App {record R {id:Text x:Text} resource S of R "
                  "{identity(id) supplied unique U(id,x) when row.x==row.id absence equal "
                  "rule:true and false or row.id!=row.x}}" + ROOT)
        live = from_documents({"a": parse_document(source, "a")}, "a")
        resource, = from_graph_json(live.to_json()).world("App").resources()
        self.assertEqual([c["node"] for c in resource.constraints()], ["unique_clause", "rule_decl"])
        for old, new in [("path_list", "unique_clause"), ("comparison", "path"),
                         ("boolean_operator", "name"), ("KW_UNIQUE", "KW_RULE")]:
            with self.subTest(old=old):
                document = json.loads(live.to_json())
                node = next(n for n in document["nodes"].values()
                            if n["tag"] == "syntax" and n["kind"] == old)
                node["kind"] = new
                with self.assertRaisesRegex(ValueError, "expected resource constraint syntax"):
                    from_graph_json(json.dumps(document))
