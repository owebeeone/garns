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
                native.parse_document("", "synthetic")
    def test_stale_api_and_grammar_are_unavailable(self):
        def stale(sha):
            raise ValueError("fingerprint")
        for module in (SimpleNamespace(API_VERSION=0), SimpleNamespace(API_VERSION=2, NativeParser=stale, MAX_CST_DEPTH=128, NativeSyntaxError=ValueError, NativeLimitError=native.NativeLimitError)):
            with self.subTest(module=module), patch.object(native.importlib, "import_module", return_value=module):
                with self.assertRaises(native.NativeUnavailable):
                    native.load_native()
    def test_incomplete_abi_is_unavailable(self):
        with patch.object(native.importlib, "import_module", return_value=SimpleNamespace(API_VERSION=2)):
            with self.assertRaises(native.NativeUnavailable):
                native.load_native()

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

    def test_native_failures_are_final(self):
        from garns import parser
        for error, expected in [(native.NativeUnavailable("missing"), native.NativeUnavailable),
                                (native.NativeSyntaxError("invalid", 0, 1, 1), parser.ValidationError),
                                (native.NativeLimitError("depth"), parser.ParserLimitError),
                                (RuntimeError("internal"), RuntimeError)]:
            with patch.object(native, "parse_document", side_effect=error) as call:
                with self.assertRaises(expected):
                    parser.parse_document("module Example {}")
                call.assert_called_once()


class InstalledNativeTests(unittest.TestCase):
    def test_complete_document(self):
        from garns import parser
        for source in ('module Example {}', 'module Example { alias Word = "caf\u00e9" }', 'module Example {\r\n alias Flag = true\r\n}'):
            with self.subTest(source=source):
                expected = parser.parse_document(source, "synthetic")
                self.assertEqual(expected["root"]["span"]["end"], len(source))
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
        # flat comma list of n elements parsed in O(n^2). For 4x the length, require
        # less than 8x the process CPU time (quadratic growth would be about 16x).
        # Keep elapsed time from the same trial to diagnose scheduling delays.
        import time

        def best(length):
            source = "module U { alias A = F[" + ", ".join(["Integer"] * length) + "]; }"
            times = []
            for _ in range(3):
                wall_start = time.perf_counter_ns()
                cpu_start = time.process_time_ns()
                native.parse_document(source, "synthetic")
                cpu = time.process_time_ns() - cpu_start
                elapsed = time.perf_counter_ns() - wall_start
                times.append((cpu, elapsed))
            return min(times, key=lambda sample: sample[0])

        small_cpu, small_elapsed = best(4_096)
        large_cpu, large_elapsed = best(16_384)
        self.assertLess(
            large_cpu, 8 * small_cpu,
            f"4,096 items took {small_cpu / 1e6:.2f} ms CPU, {small_elapsed / 1e6:.2f} ms elapsed. "
            f"16,384 items took {large_cpu / 1e6:.2f} ms CPU, {large_elapsed / 1e6:.2f} ms elapsed.",
        )
