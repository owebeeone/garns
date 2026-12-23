"""Exercise the same retirement checks on synthetic source and wheel trees."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from zipfile import ZipFile

from tools.check_native_boundary import findings


class NativeBoundary(unittest.TestCase):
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
                    self.assertEqual(len(list(findings(artifact))), expected)

    def test_implementation_without_callers_still_blocks_exit(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            self.assertTrue(list(findings(root)))
            (root / "garns/frontend").mkdir(parents=True)
            (root / "garns/__init__.py").touch()
            (root / "garns/frontend/__init__.py").touch()
            self.assertEqual(list(findings(root, True)), [])
            self.assertEqual(len(list(findings(root))), 1)
