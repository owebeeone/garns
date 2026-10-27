"""Candidate explanations share the compiler's human/JSONL diagnostic records."""

import json
from pathlib import Path
import unittest

from garns import make_parser, parse_text, tree_document
from garns.diagnostics import DiagnosticFormat
from garns.frontend.creation_diagnostics import diagnostic_records, provenance_graph
from garns.frontend.module_collector import collect_modules
from garns.frontend.module_creation import create_components


class CreationDiagnosticTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = make_parser()

    def result(self, source):
        path = Path("synthetic-reports.garns").resolve()
        collection = collect_modules(
            {path: tree_document(parse_text(source, self.parser), source, str(path))}
        )
        self.assertTrue(collection.passed)
        return create_components(collection)

    def test_human_and_machine_reports_explain_every_rejected_candidate(self):
        result = self.result(
            "module Provider {} module Choose<component C,type R>;\n"
            "specialize<component X> module Choose<X,X.First> {}\n"
            "specialize<component X> module Choose<X,X.Second> {}\n"
            "create Provider as provider create Choose<provider,Text> as chosen"
        )
        human = result.format_diagnostics()
        machine = [
            json.loads(line)
            for line in result.format_diagnostics(DiagnosticFormat.JSONL).splitlines()
        ]
        error = next(row for row in machine if row["severity"] == "error")
        self.assertEqual(error["schema"], "garns.diagnostic.v1")
        self.assertEqual(len(error["candidates"]), 2)
        for candidate in error["candidates"]:
            self.assertIn(candidate["reason"], human)
            self.assertEqual(candidate["substitution_kind"], "missing_member")
        self.assertIn("candidate 1:", human)
        self.assertIn("candidate 2:", human)
        self.assertIn("chosen", human)
        graph = error["provenance"]
        identities = {node["id"] for node in graph["nodes"]}
        self.assertIn(graph["root"], identities)
        self.assertTrue(
            all(
                cause in identities
                for node in graph["nodes"]
                for cause in node["causes"]
            )
        )
        self.assertEqual(
            result.format_diagnostics(DiagnosticFormat.JSONL),
            result.format_diagnostics(DiagnosticFormat.JSONL),
        )

    def test_same_source_creation_under_two_parents_does_not_mix_candidates(self):
        result = self.result(
            "module Provider {} module Choose<component C,type R>; "
            "specialize<component X> module Choose<X,X.Item> {} "
            "module Parent<component P> {create Choose<P,Text> as child} "
            "create Provider as provider create Parent<provider> as first "
            "create Parent<provider> as second"
        )
        errors = [r for r in diagnostic_records(result) if r["severity"] == "error"]
        self.assertEqual(len(errors), 2)
        self.assertTrue(all(len(r["candidates"]) == 1 for r in errors))
        labels = [{n["label"] for n in r["provenance"]["nodes"]} for r in errors]
        self.assertIn("first", labels[0])
        self.assertNotIn("second", labels[0])
        self.assertIn("second", labels[1])

    def test_successful_fallback_does_not_report_rejected_candidate_as_error(self):
        result = self.result(
            "module Provider {} module Choose<component C,type R> {} "
            "specialize<component X> module Choose<X,X.Item> {} "
            "create Provider as provider create Choose<provider,Text> as chosen"
        )
        records = list(diagnostic_records(result))
        self.assertTrue(result.candidate_rejections)
        self.assertFalse(any(r["severity"] == "error" for r in records))
        self.assertTrue(all(not r["candidates"] for r in records))


if __name__ == "__main__":
    unittest.main()
