"""Supported native analysis compared with existing public consumer outcomes.

These deliberately bounded cases do not claim whole-language report parity.
"""
import importlib
from pathlib import Path
import unittest

from garns.native_services import analyze_documents
from garns.parser import parse_document


class NativeConsumerParityTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        try:
            module = importlib.import_module("_garns_native")
        except ImportError:
            raise unittest.SkipTest("native extension is not installed")
        if getattr(module, "NATIVE_REPORT_API_VERSION", None) != 1:
            raise unittest.SkipTest("native report services are not installed")

    def compare(self, source):
        from garns.frontend.analysis import analyze

        entry = Path("/virtual/main.garns")
        documents = {entry: parse_document(source, filename=str(entry), engine="python")}
        native = analyze_documents(documents, entry)
        legacy = analyze(documents, entry)
        for key in ("passed", "complete", "coverage_complete"):
            self.assertEqual(native[key], legacy[key], (key, native["diagnostics"]))
        self.assertEqual([d["code"] for d in native["diagnostics"]],
                         [d["code"] for d in legacy["diagnostics"]])
        self.assertEqual(sorted(g["diagnostic"]["code"] for g in native["reference_groups"]),
                         sorted(g["diagnostic"]["code"] for g in legacy["reference_groups"]))
        targets = lambda report: [(target["name"], target["kind"], len(target["worlds"]))
                                  for target in report["analysis_targets"]]
        self.assertEqual(targets(native), targets(legacy))
        return native

    def test_empty_world_for_both_conventional_consumers(self):
        result = self.compare('world App {} create App as app '
                              'build mainBuild {world app} deployment mainDeployment {world app}')
        self.assertTrue(result["complete"])
        self.assertTrue(result["coverage_complete"])
        build, deployment = result["analysis_targets"]
        self.assertEqual(build["worlds"][0]["reference_id"],
                         deployment["worlds"][0]["reference_id"])

    def test_plain_record_world_preserves_unused_type_warning(self):
        result = self.compare('module Data {public record Row {id:Integer}} '
                              'world App {create Data as data} create App as app '
                              'build mainBuild {world app}')
        self.assertTrue(result["complete"])
        self.assertIn("W_REFERENCE_TYPE", [g["diagnostic"]["code"] for g in result["reference_groups"]])

    def test_supplied_resource_world(self):
        result = self.compare('module Data {public record Row {id:Integer} '
                              'public resource Rows of Row {identity(id) supplied}} '
                              'world App {create Data as data} create App as app '
                              'build mainBuild {world app}')
        self.assertTrue(result["complete"])

    def test_invalid_selected_field_type_fails_in_both_consumers(self):
        result = self.compare('module Data {public record Row {id:Missing}} '
                              'world App {create Data as data} create App as app '
                              'build mainBuild {world app}')
        self.assertFalse(result["complete"])


class ProductionSnapshotPathTests(unittest.TestCase):
    def test_shallow_normalization_preserves_loaded_tree_and_digest(self):
        from garns.native_services import _canonical_documents

        path = Path("relative-main.garns")
        document = parse_document("module M {}", filename=str(path), engine="python")
        normalized = _canonical_documents({path: document})
        canonical = normalized[path.resolve()]
        self.assertIs(canonical["root"], document["root"])
        self.assertIs(canonical["source_sha256"], document["source_sha256"])
        self.assertEqual(document["file"], str(path))
        self.assertEqual(canonical["file"], str(path.resolve()))
        self.assertIs(_canonical_documents(normalized)[path.resolve()], canonical)

    def test_conflicting_relative_and_symlink_snapshots_are_rejected(self):
        import tempfile
        from garns.native_services import SnapshotPathError, _canonical_documents

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            actual = root / "actual"
            actual.mkdir()
            alias = root / "alias"
            alias.symlink_to(actual, target_is_directory=True)
            first, second = actual / "main.garns", alias / "main.garns"
            documents = {
                first: parse_document("module A {}", filename=str(first), engine="python"),
                second: parse_document("module B {}", filename=str(second), engine="python"),
            }
            with self.assertRaises(SnapshotPathError):
                _canonical_documents(documents)
            import contextlib
            import io
            import json
            from unittest.mock import patch
            from garns import analyzer, validator

            for consumer in (validator, analyzer):
                errors = io.StringIO()
                with self.subTest(consumer=consumer.__name__), patch.object(consumer, "load", return_value=(documents, [])), patch.object(Path, "is_file", return_value=True), contextlib.redirect_stderr(errors):
                    status = consumer.main([str(first), "--diagnostic-format=jsonl"])
                self.assertEqual(status, 2)
                self.assertEqual(json.loads(errors.getvalue())["code"], "E_CST_FORMAT")

    def test_relative_and_symlink_snapshots_match_legacy_consumer_paths(self):
        import os
        import tempfile
        from unittest.mock import patch
        from garns import analyzer, validator, native_services
        from garns.frontend import Resolver
        from garns.frontend.analysis import analyze

        NativeConsumerParityTests.setUpClass()
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            actual = root / "actual"
            actual.mkdir()
            alias = root / "alias"
            alias.symlink_to(actual, target_is_directory=True)
            for raw in (Path(os.path.relpath(actual / "main.garns")), alias / "main.garns"):
                with self.subTest(path=raw):
                    source = "module M {public type T=Missing}"
                    raw.write_text(source)
                    document = parse_document(source, filename=str(raw), engine="python")
                    documents = {raw: document}
                    raw.unlink()
                    legacy = Resolver(documents).run()
                    with patch.object(validator, "_check_snapshot", native_services.check_documents), patch.object(Path, "read_text", side_effect=AssertionError("source reread")), patch.object(Path, "read_bytes", side_effect=AssertionError("source reread")), patch("garns.parser.parse_document", side_effect=AssertionError("source reparse")):
                        native = validator.check_documents(documents)
                    sites = lambda report: [(d["code"], d["file"], d["line"], d["column"])
                                            for d in report["diagnostics"]]
                    self.assertEqual(sites(native), sites(legacy))
                    self.assertEqual(document["file"], str(raw))
                    source = "world App {} create App as app build mainBuild {world app}"
                    document = parse_document(source, filename=str(raw), engine="python")
                    documents = {raw: document}
                    legacy = analyze(documents, raw)
                    with patch.object(analyzer, "_analyze_snapshot", native_services.analyze_documents), patch.object(Path, "read_text", side_effect=AssertionError("source reread")), patch.object(Path, "read_bytes", side_effect=AssertionError("source reread")), patch("garns.parser.parse_document", side_effect=AssertionError("source reparse")):
                        native = analyzer.analyze(documents, raw)
                    self.assertEqual(native["entry_file"], legacy["entry_file"])
                    self.assertEqual(native["diagnostics"], legacy["diagnostics"])
                    self.assertEqual(native["complete"], legacy["complete"])
                    self.assertEqual(document["file"], str(raw))


class ColdNativeCutoverTests(unittest.TestCase):
    """Exercise public CLI dispatch with the proposed native routing injected.

    Loading remains real, including its parser worker. Production route aliases
    can replace these two test-only assignments after the final cutover gates.
    """

    def run_cold(self, command, unavailable=False):
        import subprocess
        import sys

        script = '''
import contextlib, importlib.abc, io, json, sys, tempfile, types
from pathlib import Path
class BlockSemantic(importlib.abc.MetaPathFinder):
    def find_spec(self, fullname, path=None, target=None):
        if fullname in {'garns.frontend.resolver', 'garns.frontend.analysis', 'garns.resolved_graph.adapter'}:
            raise AssertionError('Python semantic implementation imported: '+fullname)
sys.meta_path.insert(0, BlockSemantic())
from garns import analyzer, validator, native_services
from garns.__main__ import main
validator._check_snapshot = native_services.check_documents
analyzer._analyze_snapshot = native_services.analyze_documents
command, unavailable = sys.argv[1], sys.argv[2] == 'yes'
if unavailable:
    sys.modules['_garns_native'] = types.ModuleType('_garns_native')
source = ('module Data {public record Row {id:Integer}}' if command == 'check' else
          'world App {} create App as app build mainBuild {world app}')
with tempfile.TemporaryDirectory() as directory:
    entry = (Path(directory) / 'main.garns').resolve()
    entry.write_text(source)
    output, errors = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(output), contextlib.redirect_stderr(errors):
        status = main([command, str(entry), '--json', '--diagnostic-format=jsonl'])
    if not unavailable:
        from garns.frontend.loader import load
        documents, load_errors = load([entry])
        assert not load_errors, load_errors
        entry.unlink()
        api_report = (native_services.check_documents(documents) if command == 'check' else
                      native_services.analyze_documents(documents, entry))
        assert api_report['passed'] and api_report['complete'], api_report['diagnostics']
if unavailable:
    assert status == 2, (status, errors.getvalue())
    diagnostic = json.loads(errors.getvalue())
    assert diagnostic['code'] == 'E_NATIVE_UNAVAILABLE', diagnostic
    assert 'rebuild' in diagnostic['message'] or 'install' in diagnostic['message']
    assert output.getvalue() == ''
else:
    assert status == 0, (status, errors.getvalue())
    report = json.loads(output.getvalue())
    assert report['passed'] and report['complete'], report['diagnostics']
    assert errors.getvalue() == ''
assert not any(name in sys.modules for name in (
    'garns.frontend.resolver', 'garns.frontend.analysis', 'garns.resolved_graph.adapter'))
'''
        return subprocess.run([sys.executable, '-c', script, command,
                               'yes' if unavailable else 'no'], capture_output=True, text=True)

    def test_public_help_needs_neither_native_extension_nor_semantic_resolver(self):
        import subprocess
        import sys

        script = """
import importlib.abc, sys
class BlockSemantic(importlib.abc.MetaPathFinder):
    def find_spec(self, fullname, path=None, target=None):
        if fullname in {'garns.frontend.resolver', 'garns.frontend.analysis', 'garns.resolved_graph.adapter'}:
            raise AssertionError('Python semantic implementation imported: '+fullname)
sys.meta_path.insert(0, BlockSemantic())
sys.modules['_garns_native'] = None
from garns.__main__ import main
try:
    main([sys.argv[1], '--help'])
except SystemExit as outcome:
    assert outcome.code == 0, outcome.code
else:
    raise AssertionError('help did not exit through the argument parser')
assert not any(name in sys.modules for name in (
    'garns.frontend.resolver', 'garns.frontend.analysis', 'garns.resolved_graph.adapter'))
assert sys.modules['_garns_native'] is None
"""
        for command in ('check', 'analyze'):
            with self.subTest(command=command):
                result = subprocess.run([sys.executable, '-c', script, command],
                                        capture_output=True, text=True)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertIn('--json', result.stdout)
                self.assertIn('--cache-dir', result.stdout)
                self.assertEqual(result.stderr, '')

    def test_cold_public_commands_use_native_reports_without_semantic_imports(self):
        NativeConsumerParityTests.setUpClass()
        for command in ('check', 'analyze'):
            with self.subTest(command=command):
                result = self.run_cold(command)
                self.assertEqual(result.returncode, 0, result.stderr)

    def test_missing_native_capability_is_an_actionable_cli_diagnostic(self):
        for command in ('check', 'analyze'):
            with self.subTest(command=command):
                result = self.run_cold(command, unavailable=True)
                self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()
