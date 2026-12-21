"""Public wire expectations derived from the written selections and consumers."""
from contextlib import redirect_stderr, redirect_stdout
from copy import deepcopy
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from garns import _commands, parse_document
from garns._reports import dump_report, validate_report
from garns._snapshot import snapshots


APP = """module Data[type T=Text] {}
specialize module Data[Text] {}
world App {
 create Data as d
 record R {id:Integer}
 resource Rows of R {identity(id) supplied}
 view V of R {key(id) select {from Rows as r show id=r.id}}
 query read(){select {V}}
}
create App as app
"""
BUILD = "build mainBuild {world app}"
DEPLOY = "deployment mainDeployment {world app}"


def document(text):
    return snapshots({"a": parse_document(text, "a")})


class FrontendV2(unittest.TestCase):
    def report(self, text, selected=False, strict=False):
        def run(doc):
            return doc.analyze("a") if selected else doc.check(strict)
        doc = document(text)
        result = run(doc)
        self.assertEqual(result, run(doc))
        self.assertEqual(result, run(document(text)))
        self.assertEqual(result, json.loads(dump_report(result)))
        self.assertEqual(result["schema"], "garns.frontend.v2")
        validate_report(result, "analysis" if selected else "library")
        return result

    def test_concrete_default_and_transitive_read(self):
        for roots in ([BUILD], [DEPLOY], [BUILD, DEPLOY]):
            text = APP + " ".join(roots)
            for selected in (False, True):
                report = self.report(text, selected)
                self.assertEqual(report["exit_code"], 0, report["diagnostics"])
                if selected:
                    self.assertEqual(len(report["analysis_targets"]), len(roots))
                    self.assertTrue(report["coverage_complete"])
                choices = [a for a in report["template_applications"]
                           if a["family"]["name"] == "Data"]
                self.assertEqual(len(choices), 1 if selected else 2)
                for app in choices:
                    self.assertEqual((app["line"], app["family"]["line"], app["selected"]["line"]),
                                     (4, 1, 2))
                    self.assertNotEqual(app["family"]["id"], app["selected"]["id"])
                    binding, = app["primary_bindings"]
                    self.assertEqual((binding["name"], binding["selection"]["name"]), ("T", "Text"))
                    self.assertEqual(app["bindings"], [])
                reads = report["read_dependencies"]
                self.assertEqual(len(reads), 1 if selected else 2)
                for read in reads:
                    self.assertTrue(read["fully_instantiated"])
                    self.assertEqual(read["read"]["name"], "read")
                    self.assertEqual([r["name"] for r in read["direct_dependencies"]], ["V"])
                    self.assertEqual([r["name"] for r in read["dependency_closure"]], ["V", "Rows"])
                    self.assertEqual(read["asserted_dependencies"], [])
                    for dep in read["dependency_closure"]:
                        self.assertEqual(dep["instance"], read["read"]["instance"])
                self.assertTrue(any(r["keys"] for r in report["relation_checks"]))

    def test_unused_open_read_and_concrete_creations(self):
        text = ("module Data[type T] {public record Row {id:T} "
                "public resource Rows of Row {identity(id) supplied} query read(){select {Rows}}} "
                "create Data[Text] as d create Data[Text] as e")
        reads = self.report(text)["read_dependencies"]
        self.assertEqual([r["fully_instantiated"] for r in reads], [False, True, True])
        self.assertEqual(len({r["direct_dependencies"][0]["reference_id"] for r in reads}), 3)

    def test_receiver_and_nested_argument(self):
        report = self.report("module M[type T] {public type Item=T} module Use {type B=M[Text].Item} "
                             "module X[module A] {} create X[M[Integer]] as x")
        self.assertCountEqual([(a["role"], a["bindings"][0]["selection"]["name"])
                               for a in report["template_applications"] if a["family"]["name"] == "M"],
                              [("receiver", "Text"), ("argument", "Integer")])

    def test_rejected_candidate_and_invalid_argument(self):
        source = ("module F[type T] {} specialize module F[Integer] requires evaluate(false) {} "
                  "world App {create F[Integer] as f} create App as app " + BUILD)
        for selected in (False, True):
            report = self.report(source, selected)
            choices = [a for a in report["template_applications"] if a["family"]["name"] == "F"]
            self.assertTrue(choices)
            for choice in choices:
                self.assertEqual(choice["family"], choice["selected"])
            bad = self.report(source.replace("create F[Integer]", "create F[5]"), selected)
            self.assertEqual(bad["exit_code"], 1)
            self.assertEqual(bad["diagnostics"][0]["code"], "E_ARGUMENT_KIND")
            self.assertTrue(bad["diagnostics"][0]["related"])
            self.assertFalse(any(a["family"]["name"] == "F" for a in bad["template_applications"]))

    def test_pending_and_blocked(self):
        for strict in (False, True):
            r = self.report("module M[type T] {type A=T.Missing}", strict=strict)
            self.assertEqual((r["passed"], r["complete"], r["exit_code"]),
                             (True, False, 3 if strict else 0))
            self.assertEqual(r["dependent_obligations"][0]["member"], "Missing")
        r = self.report(APP.replace("select {V}", "select {Missing}") + BUILD, True)
        self.assertEqual(r["exit_code"], 1)
        self.assertEqual(r["coverage_status"], "blocked_by_incomplete_analysis")
        self.assertEqual(r["reference_groups"], [])
        self.assertFalse(r["read_dependencies"][0]["fully_instantiated"])

    def test_mismatch_before_writing(self):
        report = self.report(APP + BUILD, True)
        with tempfile.TemporaryDirectory() as folder, patch("garns._commands._snapshot.load") as load, \
                patch("garns.renamers.writer.write_proposals") as write:
            path = Path(folder, "main.garns")
            path.write_text(APP + BUILD)
            for field, value in [("schema", None), ("schema", "garns.frontend.v1"),
                                 ("schema", 2), ("analysis_targets", None),
                                 ("selection_trace", []), ("relation_references", {}),
                                 ("read_dependencies", [{}]), ("template_applications", [{}])]:
                bad = deepcopy(report)
                if value is None:
                    del bad[field]
                else:
                    bad[field] = value
                load.return_value.analyze.return_value = bad
                with redirect_stdout(io.StringIO()) as out, redirect_stderr(io.StringIO()) as err:
                    status = _commands.main(["analyze", str(path), "--write-renamer-proposals", "--json"])
                self.assertEqual(status, 2, field)
                self.assertIn("garns.frontend.v2", err.getvalue())
                self.assertEqual(out.getvalue(), "")
                write.assert_not_called()

    def test_receiver_winner(self):
        for formal in ("type T", "type T=Text"):
            text = (f"module M[{formal}] {{public type Item=T}}\n"
                    "specialize module M[Text] {public type Item=Integer}\n"
                    "module X[module A] {public type Item=A.Item}\n"
                    "world App {type B=X[M[Text]].Item}\ncreate App as app " + BUILD)
            for selected in (False, True):
                r = self.report(text, selected)
                self.assertEqual(r["exit_code"], 0, r["diagnostics"])
                choices = [a for a in r["template_applications"] if a["family"]["name"] == "M"]
                self.assertTrue(choices)
                for app in choices:
                    self.assertEqual((app["file"], app["line"], app["selected"]["line"]), ("a", 4, 2))
                    self.assertNotEqual(app["family"]["id"], app["selected"]["id"])
                    binding, = app["primary_bindings"]
                    self.assertEqual((binding["name"], binding["selection"]["name"]), ("T", "Text"))

    def test_created_consumers(self):
        source = Path(__file__).with_name("analysis_fixtures").joinpath("main.garns").read_text()
        r = self.report(source, True)
        self.assertEqual(r["exit_code"], 0)
        for target in r["analysis_targets"]:
            app, = [a for a in r["template_applications"]
                    if a["result"]["reference_id"] == target["selection"]["reference_id"]]
            self.assertEqual(app["selected"]["name"], target["selection"]["name"])
            self.assertEqual(app["primary_bindings"][0]["selection"]["name"], "Text")

    def test_malformed_analysis_before_writing(self):
        good = self.report(APP + BUILD, True)
        invalid = []
        for value in (None, False, [{}], [{"role": "placement", "owner": {}, "selection": {}}]):
            bad = deepcopy(good)
            target = bad["analysis_targets"][0]
            if value is None:
                del target["configuration"]
            else:
                target["configuration"] = value
            invalid.append(bad)
        bad = deepcopy(good)
        bad["reference_inventory"][0]["selection"] = {}
        invalid.append(bad)
        bad = self.report(APP.replace("select {V}", "select {Missing}") + BUILD, True)
        bad.update(coverage_status="checked", coverage_complete=True)
        invalid.append(bad)
        with patch("garns._commands._snapshot.load") as load, \
                patch("garns.renamers.writer.write_proposals") as write:
            for bad in invalid:
                load.return_value.analyze.return_value = bad
                with redirect_stdout(io.StringIO()) as out, redirect_stderr(io.StringIO()) as err:
                    status = _commands.main(["analyze", __file__, "--write-renamer-proposals", "--json"])
                self.assertEqual(status, 2)
                self.assertIn("garns.frontend.v2", err.getvalue())
                self.assertEqual(out.getvalue(), "")
                write.assert_not_called()
