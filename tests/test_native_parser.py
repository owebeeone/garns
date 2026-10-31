"""Availability, rejection boundaries and optional installed native parity."""
import importlib.util
from pathlib import Path
from types import SimpleNamespace
import unittest
from unittest.mock import patch
from garns import native_parser as native

class NativeBoundaryTests(unittest.TestCase):
    def setUp(self):
        self.old_cache = native._cached
        native._cached = None
    def tearDown(self):
        native._cached = self.old_cache
    def test_missing_binary_is_unavailable(self):
        with patch.object(native.importlib, "import_module", side_effect=ImportError("missing")):
            with self.assertRaises(native.NativeUnavailable):
                native.parse_document("", "synthetic", grammar="grammar")
    def test_stale_api_and_grammar_are_unavailable(self):
        def stale(sha):
            raise ValueError("fingerprint")
        for module in (SimpleNamespace(API_VERSION=0), SimpleNamespace(API_VERSION=2, NativeParser=stale, MAX_CST_DEPTH=128, NativeSyntaxError=ValueError, NativeLimitError=native.NativeLimitError)):
            with self.subTest(module=module), patch.object(native.importlib, "import_module", return_value=module):
                with self.assertRaises(native.NativeUnavailable):
                    native.load_native("grammar")
    def test_incomplete_abi_is_unavailable(self):
        with patch.object(native.importlib, "import_module", return_value=SimpleNamespace(API_VERSION=2)):
            with self.assertRaises(native.NativeUnavailable):
                native.load_native("grammar")

    def test_syntax_failure_is_never_unavailability(self):
        class SyntaxError(ValueError):
            pass
        class Parser:
            def parse_document(self, source, filename):
                raise SyntaxError("invalid syntax", 3, 2, 1)
        with patch.object(native, "load_native", return_value=(SimpleNamespace(NativeSyntaxError=SyntaxError, NativeLimitError=native.NativeLimitError), Parser())):
            with self.assertRaises(native.NativeSyntaxError) as caught:
                native.parse_document("bad", "synthetic")
        self.assertEqual((caught.exception.offset, caught.exception.line, caught.exception.column), (3, 2, 1))
    def test_internal_failure_propagates(self):
        class Parser:
            def parse_document(self, source, filename):
                raise RuntimeError("regex budget")
        with patch.object(native, "load_native", return_value=(SimpleNamespace(NativeSyntaxError=ValueError, NativeLimitError=native.NativeLimitError), Parser())):
            with self.assertRaisesRegex(RuntimeError, "regex budget"):
                native.parse_document("bad", "synthetic")

    def test_document_dispatch_falls_back_only_for_unavailability(self):
        from garns import parser
        source = 'module Example {}'
        expected = parser.tree_document(parser.parse_text(source), source, 'synthetic')
        with patch.object(native, 'parse_document', side_effect=native.NativeUnavailable('missing')):
            self.assertEqual(parser.parse_document(source, 'synthetic', engine='auto'), expected)
            with self.assertRaises(native.NativeUnavailable):
                parser.parse_document(source, 'synthetic', engine='native')
        for error in (native.NativeSyntaxError('invalid', 0, 1, 1), native.NativeLimitError('depth'), RuntimeError('internal')):
            with self.subTest(error=type(error).__name__), patch.object(native, 'parse_document', side_effect=error), \
                    patch.object(parser, 'parse_text') as fallback:
                with self.assertRaises(parser.ParserLimitError if isinstance(error, native.NativeLimitError) else parser.ValidationError if isinstance(error, native.NativeSyntaxError) else RuntimeError):
                    parser.parse_document(source, 'synthetic', engine='auto')
                fallback.assert_not_called()

@unittest.skipUnless(importlib.util.find_spec("_garns_native"), "optional native wheel not installed")
class InstalledNativeTests(unittest.TestCase):
    def test_complete_document_parity_and_rejection(self):
        from garns import parser
        grammar = Path(parser.__file__).with_name("grammar.lark").read_text(encoding="utf-8")
        python_parser = parser.make_parser(grammar)
        for source in ('module Example {}', 'module Example { alias Word = "caf\u00e9" }', 'module Example {\r\n alias Flag = true\r\n}'):
            with self.subTest(source=source):
                expected = parser.tree_document(parser.parse_text(source, python_parser), source, "synthetic")
                self.assertEqual(native.parse_document(source, "synthetic"), expected)
    def test_native_fingerprint_and_error_positions(self):
        import _garns_native
        with self.assertRaisesRegex(ValueError, "fingerprint"):
            _garns_native.NativeParser("stale")
        for source in ("module M {", "module M {}\n?", 'module M { alias Label="caf\u00e9 \U0001f60a" }\r\n?'):
            with self.subTest(source=source):
                with self.assertRaises(native.NativeSyntaxError) as caught:
                    native.parse_document(source, "synthetic")
                expected = source.find("?")
                if expected < 0:
                    expected = len(source)
                error = caught.exception
                self.assertEqual(error.offset, expected)
                self.assertEqual(error.line, source.count("\n", 0, expected) + 1)
                self.assertEqual(error.column, expected - source.rfind("\n", 0, expected))

    def test_flat_lists_parse_in_linear_time(self):
        # Reductions once rescanned a node's whole child vector to find its depth, so a
        # flat comma list of n elements parsed in O(n^2). Backstop: 4x the length may
        # take at most 8x the time (quadratic growth would be about 16x).
        import time
        def best(length):
            source = "module U { alias A = F[" + ", ".join(["Integer"] * length) + "]; }"
            times = []
            for _ in range(3):
                start = time.perf_counter()
                native.parse_document(source, "synthetic")
                times.append(time.perf_counter() - start)
            return min(times)
        small, large = best(4_096), best(16_384)
        self.assertLess(large / small, 8.0, (small, large))
