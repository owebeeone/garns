"""CST-snapshot handoff and CLI consumers of native semantic reports."""
import contextlib
import importlib
import io
import json
from pathlib import Path
import subprocess
import sys
import types
import unittest
from unittest.mock import Mock, patch

from garns import native_services as services
from garns.parser import CST_SCHEMA, parse_document


def report(*, entry=None, diagnostic=None):
    value = dict(schema="garns.frontend.v1", files=1, declarations=0, resolutions=0,
                 passed=diagnostic is None, complete=diagnostic is None)
    for key in ("template_applications", "dependent_obligations", "external_bindings",
                "selection_trace", "candidate_rejections", "representation_checks",
                "renamer_proposals", "relation_checks", "read_dependencies", "diagnostics"):
        value[key] = []
    value["relation_references"] = {}
    if diagnostic:
        value["diagnostics"] = [diagnostic]
    if entry:
        value.update(mode="analysis", entry_file=entry, analysis_targets=[],
                     coverage_status="blocked_by_incomplete_analysis", coverage_complete=False,
                     reference_groups=[], reference_inventory=[], reference_edges=[])
    return value


def diagnostic(code="E_NATIVE_REPORT_UNSUPPORTED"):
    return dict(code=code, message="native semantic coverage is incomplete",
                file="snapshot.garns", line=7, column=3, related=[
                    dict(file="snapshot.garns", line=2, column=1, declaration="M")])


class NativeServiceTests(unittest.TestCase):
    def setUp(self):
        self.path = Path("snapshot.garns")
        self.document = dict(schema=CST_SCHEMA, file=str(self.path), source_sha256="snapshot",
                             root=dict(node="start", children=[], span=dict(line=7, column=3)))
        self.documents = {self.path: self.document}

    def binding(self, value):
        self.module = types.SimpleNamespace(
            NATIVE_REPORT_API_VERSION=1,
            check_documents=Mock(return_value=json.dumps(value)),
            analyze_documents=Mock(return_value=json.dumps(value)))
        return patch.dict(sys.modules, {"_garns_native": self.module})

    def test_accepts_existing_frontend_report_contract(self):
        from garns.frontend import Resolver

        document = parse_document("module M {}", filename=str(self.path))
        legacy = Resolver({self.path: document}).run()
        self.assertIsInstance(legacy["relation_references"], dict)
        with self.binding(legacy):
            result = services.check_documents({self.path: document})
        self.assertEqual(result, legacy)

    def test_renamer_failure_preserves_independently_checked_usage(self):
        from garns.frontend.analysis import analyze

        entry = Path("/virtual/main.garns")
        sources = {
            "names.garns": 'export renamer Names {proposal "out.garns"}',
            "main.garns": ('world App {} create App as app deployment mainDeployment {'
                           'world app import "names.garns" as Mapping select {Names}}'),
        }
        documents = {Path("/virtual") / name: parse_document(
            source, filename=str(Path("/virtual") / name), engine="python")
            for name, source in sources.items()}
        legacy = analyze(documents, entry)
        self.assertIn("E_RENAMER_BACKEND", [d["code"] for d in legacy["diagnostics"]])
        self.assertFalse(legacy["passed"])
        self.assertFalse(legacy["complete"])
        self.assertTrue(legacy["coverage_complete"])
        self.assertEqual(legacy["coverage_status"], "checked")
        with self.binding(legacy):
            result = services.analyze_documents(documents, entry)
        self.assertEqual(result, legacy)

    def test_malformed_pending_naming_inputs_are_report_errors(self):
        malformed = report(diagnostic=diagnostic("E_NATIVE_NAMING_PENDING"))
        malformed["native_naming_inputs"] = [{}]
        with self.binding(malformed), self.assertRaises(services.NativeReportError):
            services.check_documents(self.documents)

    def test_snapshot_handoff_never_reads_or_rewrites_source(self):
        expected = report(diagnostic=diagnostic())
        before = json.dumps(self.document)
        with self.binding(expected), patch.object(Path, "read_text", side_effect=AssertionError("reread")), patch.object(Path, "read_bytes", side_effect=AssertionError("reread")):
            result = services.check_documents(self.documents, max_depth=17)
        pairs, depth = self.module.check_documents.call_args.args
        self.assertEqual(depth, 17)
        self.assertEqual(pairs[0][0], "snapshot.garns")
        self.assertEqual(json.loads(pairs[0][1]), self.document)
        self.assertEqual(json.dumps(self.document), before)
        self.assertEqual(result["diagnostics"], expected["diagnostics"])
        self.assertFalse(result["complete"])

    def test_analysis_requires_loaded_entry_and_preserves_spelling(self):
        with self.binding(report(entry=str(self.path), diagnostic=diagnostic())):
            result = services.analyze_documents(self.documents, self.path)
            with self.assertRaises(ValueError):
                services.analyze_documents(self.documents, "missing.garns")
        self.assertEqual(self.module.analyze_documents.call_args.args[1:], (str(self.path), 128))
        self.assertEqual(result["entry_file"], str(self.path))

    def test_absent_or_outdated_native_service_is_explicit(self):
        with patch.dict(sys.modules, {"_garns_native": None}):
            with self.assertRaises(services.NativeServiceUnavailable):
                services.check_documents(self.documents)
        for name in ("check_documents", "analyze_documents"):
            with self.subTest(name=name), patch.dict(sys.modules, {"_garns_native": types.ModuleType("_garns_native")}):
                with self.assertRaises(services.NativeServiceUnavailable):
                    if name == "check_documents":
                        services.check_documents(self.documents)
                    else:
                        services.analyze_documents(self.documents, self.path)

    def test_incompatible_capability_version_is_rejected(self):
        with self.binding(report()):
            self.module.NATIVE_REPORT_API_VERSION = 2
            with self.assertRaises(services.NativeServiceUnavailable):
                services.check_documents(self.documents)
        self.module.check_documents.assert_not_called()

    def test_native_failure_is_not_retried_or_hidden(self):
        with self.binding(report()):
            self.module.check_documents.side_effect = ValueError("unsupported CST")
            with self.assertRaisesRegex(ValueError, "unsupported CST"):
                services.check_documents(self.documents)
        self.module.check_documents.assert_called_once()

    def test_invalid_requests_never_reach_native(self):
        cases = [({}, {"max_depth": True}), ({}, {"max_depth": 0}),
                 ([], {}), ({b"a": self.document}, {}), ({self.path: None}, {}),
                 ({self.path: dict(self.document, schema="garns.cst.v1")}, {}),
                 ({self.path: dict(self.document, file="other.garns")}, {}),
                 ({self.path: self.document, str(self.path): self.document}, {})]
        with self.binding(report()):
            for documents, kwargs in cases:
                with self.subTest(documents=documents, kwargs=kwargs), self.assertRaises((TypeError, ValueError)):
                    services.check_documents(documents, **kwargs)
        self.module.check_documents.assert_not_called()

    def test_malformed_report_rejected_at_service_boundary(self):
        variants = [None, "{", "[]", json.dumps({"schema": "wrong"})]
        for change in ({"relation_references": []}, {"files": 2}, {"complete": 1}, {"diagnostics": [{}]},
                       {"passed": False}, {"dependent_obligations": [{}]},
                       {"complete": True, "passed": False, "diagnostics": [diagnostic()]}):
            variants.append(json.dumps(dict(report(), **change)))
        with self.binding(report()):
            for output in variants:
                with self.subTest(output=output), self.assertRaises(services.NativeReportError):
                    self.module.check_documents.return_value = output
                    services.check_documents(self.documents)

    def test_cli_check_emits_structured_native_diagnostic(self):
        from garns import validator
        expected = report(diagnostic=diagnostic())
        output = io.StringIO()
        with self.binding(expected), patch.object(validator, "load", return_value=(self.documents, [])), patch.object(validator, "check_documents", services.check_documents), contextlib.redirect_stderr(output):
            status = validator.main([str(self.path), "--diagnostic-format=jsonl"])
        self.assertEqual(status, 1)
        item = json.loads(output.getvalue())
        self.assertEqual(item["code"], "E_NATIVE_REPORT_UNSUPPORTED")
        self.assertEqual(item["location"]["line"], 7)
        self.assertEqual(item["location"]["column"], 3)
        self.assertEqual(item["related"][0]["location"]["line"], 2)

    def test_cli_analysis_preserves_native_blocked_coverage(self):
        from garns import analyzer
        entry = self.path.resolve()
        documents = {entry: dict(self.document, file=str(entry))}
        expected = report(entry=str(entry), diagnostic=diagnostic())
        out, err = io.StringIO(), io.StringIO()
        with self.binding(expected), patch.object(Path, "is_file", return_value=True), patch.object(analyzer, "load", return_value=(documents, [])), patch.object(analyzer, "analyze", services.analyze_documents), contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            status = analyzer.main([str(entry), "--json", "--diagnostic-format=jsonl"])
        self.assertEqual(status, 1)
        self.assertFalse(json.loads(out.getvalue())["coverage_complete"])
        self.assertEqual(json.loads(err.getvalue())["code"], "E_NATIVE_REPORT_UNSUPPORTED")

    def test_loader_and_injected_consumers_do_not_import_semantic_resolver(self):
        script = '''
import importlib.abc, sys
class BlockSemantic(importlib.abc.MetaPathFinder):
    def find_spec(self, fullname, path=None, target=None):
        if fullname in {'garns.frontend.resolver', 'garns.frontend.analysis'}:
            raise AssertionError('Python semantic resolver imported: '+fullname)
sys.meta_path.insert(0, BlockSemantic())
from garns.frontend import load
from garns import validator, analyzer, native_services
try:
    native_services.check_documents({})
except native_services.NativeServiceUnavailable:
    pass
assert 'garns.frontend.resolver' not in sys.modules
assert 'garns.frontend.analysis' not in sys.modules
'''
        result = subprocess.run([sys.executable, "-c", script], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)


class InstalledNativeServiceTests(unittest.TestCase):
    def native(self):
        try:
            module = importlib.import_module("_garns_native")
        except ImportError:
            self.skipTest("native extension is not installed")
        if getattr(module, "NATIVE_REPORT_API_VERSION", None) != 1 or not all(callable(getattr(module, name, None)) for name in ("check_documents", "analyze_documents")):
            self.skipTest("installed native extension predates semantic services")
        return module

    def test_native_decoder_rejects_corrupted_snapshots(self):
        native = self.native()
        original = parse_document("module M {}", filename="main.garns", engine="python")
        for field, value in (("line", -1), ("column", True)):
            corrupted = json.loads(json.dumps(original))
            corrupted["root"]["span"][field] = value
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "E_CST_FORMAT"):
                native.check_documents([("main.garns", json.dumps(corrupted))])
        corrupted = json.loads(json.dumps(original))
        corrupted["root"]["node"] = "unknown_synthetic_grammar_symbol"
        with self.assertRaisesRegex(ValueError, "E_CST_FORMAT"):
            native.check_documents([("main.garns", json.dumps(corrupted))])

    def test_native_decoder_rejects_duplicate_normalized_paths(self):
        native = self.native()
        original = parse_document("module M {}", filename="main.garns", engine="python")
        alias = dict(original, file="./main.garns")
        with self.assertRaisesRegex(ValueError, "E_CST_FORMAT"):
            native.check_documents([("main.garns", json.dumps(original)),
                                    ("./main.garns", json.dumps(alias))])

    def test_native_decoder_accepts_deep_parser_produced_snapshot(self):
        self.native()
        count = 50
        source = "".join(f"module M{index}{{" for index in range(count)) + "}" * count
        document = parse_document(source, filename="deep.garns", engine="python")
        pending = [(document["root"], 1)]
        depth = 0
        while pending:
            node, level = pending.pop()
            depth = max(depth, level)
            pending.extend((child, level + 1) for child in node.get("children", ())
                           if "node" in child)
        # JSON objects/lists more than double the actual CST node depth.
        # This catches decoders whose JSON recursion budget rejects valid trees.
        self.assertGreater(depth, 64)
        self.assertLessEqual(depth, 128)
        result = services.check_documents({"deep.garns": document}, max_depth=128)
        self.assertEqual(result["schema"], "garns.frontend.v1")
        self.assertEqual(result["files"], 1)

    def test_real_native_cli_route_never_imports_semantic_resolver(self):
        self.native()
        script = """
import contextlib, importlib.abc, io, json, sys
from pathlib import Path
from unittest.mock import patch
class BlockSemantic(importlib.abc.MetaPathFinder):
    def find_spec(self, fullname, path=None, target=None):
        if fullname in {'garns.frontend.resolver', 'garns.frontend.analysis'}:
            raise AssertionError('Python semantic resolver imported: '+fullname)
sys.meta_path.insert(0, BlockSemantic())
from garns.parser import parse_document
from garns import validator, analyzer, native_services
entry = Path('synthetic.garns').resolve()
documents = {entry: parse_document('world App {} create App as app build mainBuild {world app}', filename=str(entry))}
with patch.object(validator, 'load', return_value=(documents, [])), patch.object(validator, 'check_documents', native_services.check_documents), contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
    assert validator.main([str(entry)]) in (0, 1, 3)
with patch.object(Path, 'is_file', return_value=True), patch.object(analyzer, 'load', return_value=(documents, [])), patch.object(analyzer, 'analyze', native_services.analyze_documents), contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
    assert analyzer.main([str(entry)]) == 0
invalid_naming = 'world App {} create App as app deployment mainDeployment {world app import "names.garns" as Mapping select {Names}}'
names = entry.with_name('names.garns')
documents = {entry: parse_document(invalid_naming, filename=str(entry)),
             names: parse_document('export renamer Names {proposal "output.garns"}', filename=str(names))}
errors = io.StringIO()
with patch.object(Path, 'is_file', return_value=True), patch.object(analyzer, 'load', return_value=(documents, [])), patch.object(analyzer, 'analyze', native_services.analyze_documents), contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(errors):
    assert analyzer.main([str(entry), '--diagnostic-format=jsonl']) == 1
assert 'E_RENAMER_BACKEND' in [json.loads(line)['code'] for line in errors.getvalue().splitlines()]
assert 'garns.frontend.resolver' not in sys.modules
assert 'garns.frontend.analysis' not in sys.modules
"""
        result = subprocess.run([sys.executable, "-c", script], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_real_native_check_and_analyze_loaded_snapshot(self):
        self.native()
        path = "synthetic.garns"
        document = parse_document("world App {} create App as app build mainBuild {world app}", filename=path)
        with patch.object(Path, "read_text", side_effect=AssertionError("service reread source")), patch.object(Path, "read_bytes", side_effect=AssertionError("service reread source")):
            checked = services.check_documents({path: document})
            analyzed = services.analyze_documents({path: document}, path)
        self.assertEqual(checked["schema"], "garns.frontend.v1")
        self.assertTrue(analyzed["coverage_complete"])
        self.assertTrue(analyzed["complete"])
        self.assertEqual(analyzed["diagnostics"], [])

    def test_real_native_unused_context_slot_fails_checked_coverage(self):
        self.native()
        path = "unsupported.garns"
        source = ('world App {signature Clock {function now():Text} '
                  'requires context usedClock:Clock requires context unusedClock:Clock '
                  'operation run() {returns {usedClock.now()}}} '
                  'create App as app build mainBuild {world app}')
        document = parse_document(source, filename=path, engine="python")
        analyzed = services.analyze_documents({path: document}, path)
        self.assertEqual(analyzed["diagnostics"], [])
        self.assertTrue(analyzed["complete"])
        self.assertEqual(analyzed["coverage_status"], "checked")
        self.assertFalse(analyzed["coverage_complete"])
        self.assertEqual([group["diagnostic"]["code"] for group in analyzed["reference_groups"]],
                         ["E_REFERENCE_FUNCTION"])
        self.assertIn("unusedClock", analyzed["reference_groups"][0]["diagnostic"]["related"][0]["message"])

    def test_real_native_naming_error_preserves_checked_coverage(self):
        self.native()
        entry = Path("/virtual/main.garns")
        sources = {
            "names.garns": 'export renamer Names {proposal "out.garns"}',
            "main.garns": ('world App {} create App as app deployment mainDeployment {'
                           'world app import "names.garns" as Mapping select {Names}}'),
        }
        documents = {Path("/virtual") / name: parse_document(
            source, filename=str(Path("/virtual") / name), engine="python")
            for name, source in sources.items()}
        analyzed = services.analyze_documents(documents, entry)
        self.assertIn("E_RENAMER_BACKEND", [d["code"] for d in analyzed["diagnostics"]])
        self.assertFalse(analyzed["complete"])
        self.assertTrue(analyzed["coverage_complete"])


if __name__ == "__main__":
    unittest.main()
