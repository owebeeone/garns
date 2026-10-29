"""Deterministic table generation and build-time drift boundaries."""
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from lark import Lark
from lark.exceptions import GrammarError
from lark.parsers.lalr_analysis import LALR_Analyzer

ROOT = Path(__file__).resolve().parents[3]
SCRIPT = ROOT / 'tools/generate_native_parser.py'

class GenerationTests(unittest.TestCase):
    def load(self):
        original = LALR_Analyzer.compute_lalr1_states
        spec = importlib.util.spec_from_file_location('garns_native_generator_test', SCRIPT)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        self.assertIs(LALR_Analyzer.compute_lalr1_states, original)
        return module

    def test_import_and_strict_failure_leave_lark_unmodified(self):
        generator = self.load()
        original = LALR_Analyzer.compute_lalr1_states
        with self.assertRaises(GrammarError):
            generator.generate('start: left | right\nleft: "x"\nright: "x"')
        self.assertIs(LALR_Analyzer.compute_lalr1_states, original)

    def test_contextual_priority_is_preserved_in_canonical_states(self):
        generator = self.load()
        grammar = 'start: KW NAME | NAME KW\nKW.2: /word/\nNAME: /[a-z]+/\n%ignore / +/'
        parser = Lark(grammar, parser='lalr', lexer='contextual', keep_all_tokens=True,
                      propagate_positions=True, maybe_placeholders=False)
        states, identities = generator.canonical_states(parser.parser.parser._parse_table)
        generated = generator.generate(grammar)
        symbols = generated['symbols']
        for index, state in enumerate(states):
            original = [terminal.name for terminal in parser.parser.lexer.lexers[state].terminals]
            exported = [symbols[generated['terminals'][terminal]['name']]
                        for terminal in generated['lexers'][index]]
            self.assertEqual(exported, original)
        self.assertEqual(generated['grammar_sha256'], hashlib.sha256(grammar.encode()).hexdigest())

    def test_cross_process_reproducibility_and_nonwriting_drift_check(self):
        with tempfile.TemporaryDirectory() as directory:
            outputs = []
            for seed in ('101', '202'):
                output = Path(directory) / (seed+'.json')
                result = subprocess.run([sys.executable, str(SCRIPT), '--output', str(output)],
                    env={**os.environ, 'PYTHONHASHSEED': seed}, capture_output=True, text=True,
                    timeout=30, cwd=ROOT)
                self.assertEqual(result.returncode, 0, result.stderr)
                outputs.append(output)
            self.assertEqual(outputs[0].read_bytes(), outputs[1].read_bytes())
            command = [sys.executable, str(SCRIPT), '--output', str(outputs[0]), '--check']
            before = outputs[0].read_bytes()
            checked = subprocess.run(command, capture_output=True, text=True, timeout=30, cwd=ROOT)
            self.assertEqual(checked.returncode, 0, checked.stderr)
            self.assertEqual(outputs[0].read_bytes(), before)
            damaged = json.loads(before)
            damaged['grammar_sha256'] = 'stale'
            outputs[0].write_text(json.dumps(damaged), encoding='utf-8')
            damaged_bytes = outputs[0].read_bytes()
            rejected = subprocess.run(command, capture_output=True, text=True, timeout=30, cwd=ROOT)
            self.assertEqual(rejected.returncode, 1)
            self.assertIn('missing or stale', rejected.stderr)
            self.assertEqual(outputs[0].read_bytes(), damaged_bytes)
