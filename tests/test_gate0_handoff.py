"""The Gate 0 measurement cannot hide handoff work by moving its timing boundary."""
import importlib.util
from pathlib import Path
import sys
import types
import unittest
from unittest.mock import patch


class Gate0HandoffAccountingTests(unittest.TestCase):
    def test_relocated_rendering_keeps_incremental_handoff_cost(self):
        path = Path(__file__).resolve().parents[1] / "tools/probes/gate0_handoff.py"
        spec = importlib.util.spec_from_file_location("gate0_handoff_accounting", path)
        probe = importlib.util.module_from_spec(spec)
        with patch.dict(sys.modules, {"_garns_native": types.ModuleType("_garns_native")}):
            spec.loader.exec_module(probe)

        result = {name: 0 for name in probe.REPORTED}
        result.update(parse_ms=10, release_ms=5, resolve_ms=40)
        before = probe.record(result, call_ms=100, read_ms=3)
        result.update(resolve_ms=50, render_ms=10)
        after = probe.record(result, call_ms=100, read_ms=3)
        self.assertLess(after["handoff_pct"], before["handoff_pct"])
        self.assertEqual(after["handoff_with_render_ms"], before["handoff_with_render_ms"])
        self.assertEqual(after["handoff_with_render_pct"], before["handoff_with_render_pct"])
        self.assertEqual(after["resolve_without_render_ms"], 40)
        self.assertEqual(after["handoff_with_render_ms"], 48)


if __name__ == "__main__":
    unittest.main()
