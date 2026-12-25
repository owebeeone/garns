"""Transport bindings without Python resolver semantics or an installed Taut runtime."""

import json
from pathlib import Path
import tempfile
import unittest
import subprocess
import sys

from garns.resolved_graph import records
from garns.resolved_graph.generated.api import GraphDocument


GOLDEN = Path(__file__).resolve().parents[1] / "native/resolver/tests/data/resolved_graph/shared_type.resolved.garns.json"


class RecordBindingsTests(unittest.TestCase):
    def test_migrated_scheduler_goldens_use_the_same_python_record_io(self):
        for name in ("peeling", "alias_patterns", "argument_probes", "family_probes", "nested_probes", "alias_probes", "index_probes", "recursive_written_constructors", "member_values", "defaults", "expansions", "family_patterns"):
            path = GOLDEN.parent.parent / "templates" / f"{name}.resolved.garns.json"
            with self.subTest(fixture=name):
                text = path.read_text(encoding="utf-8")
                document = records.loads_records(text)
                self.assertTrue(document.is_valid())
                self.assertEqual(records.dumps_records(document), text)


    def test_actual_source_golden_round_trips_through_generated_records_and_files(self):
        text = GOLDEN.read_text(encoding="utf-8")
        document = records.loads_records(text)
        self.assertIsInstance(document, GraphDocument)
        self.assertEqual(records.dumps_records(document), text)
        with tempfile.TemporaryDirectory() as temporary:
            path = Path(temporary) / "resolved-graph.garns.json"
            records.write_records(document, path)
            self.assertEqual(records.dumps_records(records.read_records(path)), text)

    def test_duplicate_unknown_and_missing_fields_are_rejected(self):
        text = GOLDEN.read_text(encoding="utf-8")
        with self.assertRaises(ValueError):
            records.loads_records(text.replace('"version": 1', '"version": 1, "version": 1'))
        for mode in ("unknown", "missing", "boolean-version"):
            value = json.loads(text)
            if mode == "unknown":
                value["unknown"] = None
            elif mode == "missing":
                node = next(n for n in value["nodes"].values() if n["tag"] == "declaration")
                del node["alias_target"]
            else:
                value["version"] = True
            with self.assertRaises(ValueError, msg=mode):
                records.loads_records(json.dumps(value))

    def test_mismatched_tagged_payload_is_not_silently_discarded(self):
        document = records.read_records(GOLDEN)
        declaration = next(n for n in document.nodes.values() if n.declaration is not None)
        declaration.sequence = next(n.sequence for n in document.nodes.values() if n.sequence is not None)
        with self.assertRaises(ValueError):
            records.dumps_records(document)

    def test_native_oneof_validation_is_recursive_and_reports_are_snapshots(self):
        document = records.read_records(GOLDEN)
        self.assertTrue(document.is_valid())
        declaration = next(n for n in document.nodes.values() if n.declaration is not None)
        declaration.sequence = next(n.sequence for n in document.nodes.values() if n.sequence is not None)
        self.assertTrue(document.is_valid(recursive=False))
        report = document.validate()
        self.assertFalse(report.is_valid())
        self.assertTrue(report.is_complete())
        self.assertIn("oneof.payload_unexpected", [issue.code for issue in report.issues])
        declaration.sequence = None
        self.assertTrue(document.is_valid())
        self.assertFalse(report.is_valid())

    def test_false_values_and_name_expression_use_native_cases(self):
        api = records.api
        value = api.ValueRecord(api.ValueKind.boolean, boolean_value=False)
        self.assertTrue(value.is_valid())
        value.integer_value = "0"
        self.assertFalse(value.is_valid())
        expression = api.ExpressionRecord(api.ExpressionView.name, "name", api.NodeRef("children"),
                                         None, api.NodeRef("syntax"),
                                         arithmetic=None, name_details=api.NameExpressionDetails(api.NodeRef("target")))
        self.assertTrue(expression.is_valid())

    def test_standalone_fixtures_need_no_installed_compiler_or_runtime(self):
        fixture = GOLDEN.parent / "write_fixture.py"
        result = subprocess.run([sys.executable, "-I", "-S", str(fixture)],
                                capture_output=True, text=True, check=True)
        self.assertTrue(records.loads_records(result.stdout).is_valid())

    def test_wrong_primitive_type_and_invalid_unicode_are_rejected(self):
        document = records.read_records(GOLDEN)
        declaration = next(n.declaration for n in document.nodes.values()
                           if n.declaration is not None and n.declaration.origin is not None)
        declaration.origin.line = True
        with self.assertRaises(ValueError):
            records.dumps_records(document)
        declaration.origin.line = 1
        declaration.name = "\ud800"
        with self.assertRaises(ValueError):
            records.dumps_records(document)


if __name__ == "__main__":
    unittest.main()
