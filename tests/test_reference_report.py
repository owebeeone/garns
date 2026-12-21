"""Selected reference output, with independent historical identity encoding."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from garns import parse_document
from garns._snapshot import snapshots

ROOT = " create App as app build mainBuild {world app}"
DATA = ("module Data[type T] {public record Row {id:T} "
        "public resource Rows of Row {identity(id) supplied}} ")
CALL = ("module Data[type T] {signature Contract {function accept(value:T):T} "
        "requires context worker:Contract}\nworld App {create Data[Text] as one "
        "create Data[Integer] as two operation run() {returns {one.worker.accept(\"x\")}}}" + ROOT)


def analyze(text, name="a", extra=False):
    inputs = {"z": parse_document("module Extra {}", "z")} if extra else {}
    inputs[name] = parse_document(text, name)
    return snapshots(inputs).analyze(name)


class ReferenceReport(unittest.TestCase):
    def validate(self, report):
        self.assertTrue(report["complete"], report["diagnostics"])
        self.assertNotIn("EnvironmentId", json.dumps(report))
        table = report["relation_references"]
        for key, row in table.items():
            identity = {k: row[k] for k in ("declaration", "instance", "surface", "arguments",
                                            "bindings", "role_owner")}
            self.assertEqual(hashlib.sha256(json.dumps(identity, sort_keys=True).encode()).hexdigest(), key)
            self.assertEqual(row["reference_id"], key)
            for ref in [*row["arguments"], *row["bindings"].values(), row["role_owner"]]:
                if ref is not None:
                    self.assertIn(ref, table)
        for edge in report["reference_edges"]:
            for field in ("origin", "target"):
                selection = edge[field]
                row = table[selection["reference_id"]]
                self.assertEqual({k: selection[k] for k in row}, row)

    def test_bound_signature_and_owner(self):
        report = analyze(CALL)
        self.validate(report)
        edge, = report["reference_edges"]
        self.assertEqual(edge["location"]["column"], CALL.splitlines()[1].index(".accept") + 1)
        target = edge["target"]
        self.assertEqual(report["relation_references"][target["role_owner"]]["name"], "worker")
        binding, = edge["bindings"]
        actual = binding["selection"]
        self.assertEqual((binding["parameter"], binding["label"]), ("Data.T", "Text"))
        self.assertEqual(actual["provenance"], [dict(argument="argument Data.T", file="a", line=2)])
        self.assertEqual(target["bindings"], {"a:12:parameter:T": actual["reference_id"]})
        self.assertEqual(edge["signature"], dict(label="accept(value: Text): Text",
                         parameters=[dict(name="value", label="Text", selection=actual)],
                         result=dict(label="Text", selection=actual)))
        group, = report["reference_groups"]
        other, = group["occurrences"]
        self.assertNotEqual(other["selection"]["reference_id"], target["reference_id"])
        self.assertEqual(other["bindings"][0]["label"], "Integer")

    def test_qualified_read_and_stability(self):
        source = DATA + "world App {create Data[\n Text] as d query read() {select {d.Rows}}}" + ROOT
        name = "é😀.garns"
        report = analyze(source, name)
        self.validate(report)
        self.assertEqual(report["reference_edges"], analyze(source, name, True)["reference_edges"])
        edge, = report["reference_edges"]
        self.assertEqual(edge["location"]["column"], source.splitlines()[1].index(".Rows") + 1)
        self.assertEqual(edge["bindings"][0]["selection"]["provenance"],
                         [dict(file=name, line=2, argument="argument Data.T")])

    def test_repeated_access_and_distinct_origins(self):
        source = (DATA[:-2] + ' operation insert() {effects {new Rows {id="a"} new Rows {id="b"}}} '
                  'query q() {select {Rows}}} world App {create Data[Text] as d '
                  'create Data[Text] as e}' + ROOT + ' deployment mainDeployment {world app}')
        report = analyze(source)
        self.validate(report)
        edges = report["reference_edges"]
        self.assertEqual(len(edges), 4)
        self.assertEqual(len({e["origin"]["reference_id"] for e in edges}), 4)
        self.assertEqual(len({e["target"]["reference_id"] for e in edges}), 2)
        for edge in edges:
            if edge["origin"]["name"] == "insert":
                self.assertEqual(edge["location"]["column"], source.index("new Rows") + 5)

    def test_cli_coverage_note(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp, "main.garns")
            path.write_text(CALL)
            run = subprocess.run([sys.executable, "-m", "garns", "analyze", str(path), "--json"],
                                 text=True, capture_output=True)
            self.assertEqual(run.returncode, 1)
            self.assertNotIn("Traceback", run.stderr)
            self.assertIn("Data.T=Integer", run.stderr)
            self.validate(json.loads(run.stdout))

    def test_checked_arguments(self):
        body = (" {public record R {id:Text} public resource Rows of R {identity(id) supplied} "
                "query q(){select {Rows}}} world App {create Data[%s] as d}" + ROOT)
        for formal, actual, label, expected in [
                ("value N:Integer", "12", "<constant>", "constant:('integer', 0xc)"),
                ("value N:Text", '"abc"', "<constant>", "constant:('string', 'abc')"),
                ("type T", "list[Text]", "list<Text>", "<builtin>:0:builtin_type:list"),
                ("...Xs", "Integer, Text", "pack<Integer, Text>", "<builtin>:0:pack")]:
            with self.subTest(actual=actual):
                report = analyze("module Data[" + formal + "]" + body % actual)
                self.validate(report)
                edge, = report["reference_edges"]
                binding, = edge["bindings"]
                self.assertEqual(binding["label"], label)
                self.assertEqual(binding["selection"]["declaration"], expected)

    def test_identity_argument_and_remove_have_separate_sites(self):
        source = (DATA[:-2] + ' operation deleteRow(r:identity[\nRows]) {effects {\nremove r}}} '
                  'world App {create Data[Text] as d}' + ROOT + ' deployment mainDeployment {world app}')
        report = analyze(source)
        self.validate(report)
        edge, = report["reference_edges"]
        self.assertEqual(edge["target"]["provenance"],
                         [dict(file="a", line=2, argument="argument identity.T0")])
        self.assertEqual(edge["location"], dict(file="a", line=3, column=8,
                                                end_line=None, end_column=None))

    def test_projection_blames_relation_prefix(self):
        for qualified in (False, True):
            if qualified:
                source = DATA + 'world App {create Data[Text] as d query read() {select {d.Rows\n.id}}}' + ROOT
                column = source.index(".Rows") + 1
            else:
                source = DATA[:-2] + ' query read() {select {Rows\n.id}}} world App {create Data[Text] as d}' + ROOT
                column = 121
            with self.subTest(qualified=qualified):
                report = analyze(source)
                self.validate(report)
                edge, = report["reference_edges"]
                self.assertEqual(edge["location"], dict(file="a", line=1, column=column,
                                                        end_line=None, end_column=None))

    def test_first_handler_use_across_consumers(self):
        text = ("module Data {requires pure function notify(value:Text):Boolean public record R {id:Text\n"
                " on change {notify(row.id)}\n on create {notify(row.id)}}} world App {create Data as data}")
        report = analyze(text + ROOT + " deployment mainDeployment {world app}")
        self.validate(report)
        edge, = report["reference_edges"]
        self.assertEqual(edge["location"], dict(file="a", line=2, column=13,
                                                end_line=None, end_column=None))
