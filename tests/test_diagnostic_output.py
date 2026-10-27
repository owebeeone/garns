"""Shared machine/human diagnostic contract through actual compiler entry points."""

import json
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from garns.diagnostics import DiagnosticFormat, record, render

ROOT = Path(__file__).resolve().parents[1]


class DiagnosticOutputTests(unittest.TestCase):
    def test_unexpected_validator_failure_is_machine_readable(self):
        from garns.validator import main
        stdout, stderr = StringIO(), StringIO()
        with patch('garns.validator.load', return_value=({}, [])), patch(
            'garns.validator.Resolver', side_effect=RuntimeError('synthetic internal failure')
        ), redirect_stdout(stdout), redirect_stderr(stderr):
            status = main(['model.garns', '--diagnostic-format=jsonl'])
        self.assertEqual(status, 2)
        self.assertEqual(stdout.getvalue(), '')
        self.assertEqual(json.loads(stderr.getvalue())['code'], 'E_INTERNAL')

    def test_multiline_unicode_messages_remain_one_json_line(self):
        text = render(
            [record("E_SYNTHETIC", "first line\ncafé")], DiagnosticFormat.JSONL
        )
        self.assertEqual(len(text.splitlines()), 1)
        self.assertEqual(json.loads(text)["message"], "first line\ncafé")

    def command(self, *args):
        return subprocess.run(
            [sys.executable, "-m", "garns", *map(str, args)],
            cwd=ROOT,
            text=True,
            capture_output=True,
        )

    def records(self, command):
        rows = [json.loads(line) for line in command.stderr.splitlines()]
        self.assertTrue(rows)
        for row in rows:
            self.assertEqual(row["schema"], "garns.diagnostic.v1")
            self.assertIn("code", row)
            self.assertIn("location", row)
        return rows

    def test_parser_syntax_errors_have_machine_records_and_human_carets(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "bad.garns"
            path.write_text("module Broken {\nunknown stuff\n}")
            machine = self.command("parse", path, "--diagnostic-format=jsonl")
            self.assertEqual(machine.returncode, 1)
            self.assertEqual(machine.stdout, "")
            row = self.records(machine)[0]
            self.assertEqual(row["code"], "E_SYNTAX")
            self.assertEqual(row["location"]["line"], 2)
            human = self.command("parse", path, "--diagnostic-format=human")
            self.assertEqual(human.returncode, machine.returncode)
            self.assertIn(row["message"], human.stderr)
            self.assertIn("^", human.stderr)

    def test_semantic_errors_are_jsonl_without_plain_text_status(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "bad.garns"
            path.write_text("module Bad {public type Item=Unknown}")
            command = self.command("check", path, "--diagnostic-format", "jsonl")
            self.assertEqual(command.returncode, 1)
            self.assertEqual(command.stdout, "")
            self.assertTrue(any(r["code"] == "E_NAME" for r in self.records(command)))

    def test_input_and_import_failures_are_structured(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            empty = self.command("check", root, "--diagnostic-format=jsonl")
            self.assertEqual(empty.returncode, 2)
            self.assertEqual(self.records(empty)[0]["code"], "E_NO_INPUT")
            path = root / "import.garns"
            path.write_text('import "absent.garns" as missing')
            command = self.command("check", path, "--diagnostic-format=jsonl")
            self.assertEqual(command.returncode, 2)
            self.assertEqual(self.records(command)[0]["code"], "E_IMPORT_LOAD")

    def test_imported_syntax_error_preserves_import_note(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "broken.garns").write_text("module Broken {oops}")
            path = root / "root.garns"
            path.write_text('import "broken.garns" as broken')
            command = self.command("check", path, "--diagnostic-format=jsonl")
            self.assertEqual(command.returncode, 2)
            row = self.records(command)[0]
            self.assertEqual(row["code"], "E_SYNTAX")
            self.assertTrue(row["location"]["file"].endswith("broken.garns"))
            self.assertEqual(row["related"][0]["message"], "imported here")

    def test_strict_completion_has_a_machine_error_without_changing_report(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "generic.garns"
            path.write_text("module Generic<module P> {public type Item=P.Future}")
            command = self.command(
                "check",
                path,
                "--require-complete",
                "--json",
                "--diagnostic-format=jsonl",
            )
            self.assertEqual(command.returncode, 3)
            self.assertTrue(json.loads(command.stdout)["passed"])
            self.assertEqual(self.records(command)[0]["code"], "E_INCOMPLETE")

    def test_cst_stdout_is_not_polluted_by_status_in_machine_mode(self):
        path = ROOT / "tests/fixtures/catalogue.garns"
        command = self.command(
            "parse", path, "--dump-tree", "--diagnostic-format=jsonl"
        )
        self.assertEqual(command.returncode, 0, command.stderr)
        self.assertEqual(json.loads(command.stdout)["schema"], "garns.cst.v1")
        self.assertEqual(command.stderr, "")

    def test_usage_limits_and_missing_files_obey_machine_format(self):
        for args, expected in [
            (("parse",), "E_CLI"),
            (("parse", "missing.garns", "--timeout", "0"), "E_CLI"),
            (("parse", "missing.garns"), "E_INPUT"),
            (("check", "--unknown"), "E_CLI"),
        ]:
            with self.subTest(args=args):
                command = self.command(*args, "--diagnostic-format=jsonl")
                self.assertEqual(command.returncode, 2)
                self.assertEqual(command.stdout, "")
                self.assertEqual(self.records(command)[0]["code"], expected)

    def test_timeout_and_size_limit_are_machine_diagnostics(self):
        path = ROOT / "tests/fixtures/catalogue.garns"
        for option, value, expected in [
            ("--timeout", "0.000001", "E_PARSE_TIMEOUT"),
            ("--max-bytes", "1", "E_INPUT"),
        ]:
            command = self.command(
                "parse", path, option, value, "--diagnostic-format=jsonl"
            )
            self.assertEqual(command.returncode, 2)
            self.assertEqual(self.records(command)[0]["code"], expected)


if __name__ == "__main__":
    unittest.main()
