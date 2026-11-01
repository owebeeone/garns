"""Transport bindings, independent of Python resolver semantics or Taut runtime."""

import json
from pathlib import Path
import tempfile
import unittest

from garns.resolved_graph import records
from garns.resolved_graph.generated.api import GraphDocument


GOLDEN = Path(__file__).resolve().parents[1] / "native/resolver/tests/data/resolved_graph/shared_type.resolved.garns.json"


class RecordBindingsTests(unittest.TestCase):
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
