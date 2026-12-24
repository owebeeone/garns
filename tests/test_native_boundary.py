"""Exercise the same retirement checks on synthetic source and wheel trees."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZipFile

from tools.check_native_boundary import findings


class NativeBoundary(unittest.TestCase):
    def test_conformance_ledger_uses_the_pinned_causal_contract(self):
        root = Path(__file__).resolve().parents[1]
        path = 'dev-docs/history/2026-11-03-pre-gyld/RustResolver-CausalContract.md'
        ledger = (root / 'native/conformance/src/ledger.rs').read_text(encoding='utf-8')
        self.assertIn(f'include_str!("../../../{path}")', ledger)
        data = (root / path).read_bytes().replace(b'\r\n', b'\n')
        self.assertEqual(sha256(data).hexdigest(),
                         '2abfd4faf61f84644ea129fed123685465631ec60b5cba49ea59800b6531559f')

    def test_retained_runtime_has_no_legacy_imports(self):
        self.assertEqual(list(findings(Path(__file__).resolve().parents[1], True)), [])

    def test_source_and_wheel_controls(self):
        for statement, expected in [
            ('schema = "garns.frontend.v2"', 0),
            ('from lark import Lark as Parser\nParser("start:")', 1),
            ('from ..frontend import Resolver as R\nR({}).run()', 1),
            ('from garns import values as old', 1),
            ('from . import adapter', 1),
            ('import importlib as lib\nlib.import_module("garns.frontend")', 1),
            ('from importlib import import_module as get\nget(".values", "garns")', 1),
            ('__import__("garns", fromlist=("frontend",)).frontend.Resolver', 1),
            ('__import__("garns", fromlist=["frontend"])', 1),
            ('__import__("frontend", globals(), locals(), (), 2)', 1),
            ('__import__("adapter", globals(), locals(), ["Resolver"], 1)', 1),
            ('import builtins as b\nb.__import__("", globals(), level=2, fromlist=["values"])', 1),
            ('from builtins import __import__ as get\nget("garns", {}, {}, ["frontend"])', 1),
            ('__import__("garns", fromlist=["parse_document"])', 0),
            ('if False:\n    __import__("garns.values.evaluator")', 1),
        ]:
            with self.subTest(statement=statement), TemporaryDirectory() as directory:
                root = Path(directory)
                wheel = root / "example.whl"
                with ZipFile(wheel, "w") as archive:
                    for name, content in [("garns/__init__.py", ""),
                                          ("garns/resolved_graph/check.py", statement)]:
                        path = root / name
                        path.parent.mkdir(parents=True, exist_ok=True)
                        path.write_text(content, encoding="utf-8")
                        archive.writestr(name, content)
                for artifact in root, wheel:
                    for consumers_only in False, True:
                        self.assertEqual(len(list(findings(artifact, consumers_only))), expected)

    def test_relative_builtin_in_package(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            package = root / "garns"
            package.mkdir()
            (package / "__init__.py").touch()
            statement = '__import__("frontend", globals(), locals(), ["Resolver"], 1)'
            (package / "check.py").write_text(statement, encoding="utf-8")
            wheel = root / "example.whl"
            with ZipFile(wheel, "w") as archive:
                archive.writestr("garns/__init__.py", "")
                archive.writestr("garns/check.py", statement)
            for artifact in root, wheel:
                self.assertEqual(len(list(findings(artifact, True))), 1)

    def test_implementation_without_callers_still_blocks_exit(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            self.assertTrue(list(findings(root)))
            (root / "garns/frontend").mkdir(parents=True)
            (root / "garns/__init__.py").touch()
            (root / "garns/frontend/__init__.py").touch()
            self.assertEqual(list(findings(root, True)), [])
            self.assertEqual(len(list(findings(root))), 1)
