"""Formatter entry points and disposable file replacement tests."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from garns import _fmt, parse_document
from garns._snapshot import snapshots
from garns.formatter import FormatError, NativeUnavailable, format_source


class FormatterTests(unittest.TestCase):
    def cli(self, *args, data=b""):
        return subprocess.run([sys.executable, "-B", "-m", "garns", "fmt", *args],
                              capture_output=True, input=data, timeout=20)

    def test_stdin_and_api(self):
        source = 'module M{alias A=1++2} // ++\r\n'
        parse_document(source, "legacy")
        expected = 'module M {\r\n    alias A = 1 + 2\r\n} // ++\r\n'
        result = format_source(source)
        self.assertEqual(result.text, expected)
        self.assertEqual(result.replacements, 1)
        args = self.cli("--diagnostic-format=jsonl", data=source.encode())
        self.assertEqual(args.returncode, 0)
        self.assertEqual(args.stdout, expected.encode())
        self.assertEqual(json.loads(args.stderr)["code"], "W_FORMAT_PLUS")
        self.assertEqual(self.cli("--check", data=args.stdout).returncode, 0)

    def test_text_default_and_values(self):
        left = "x" * 58 + "  "
        right = "y" * 60
        source = ('world W {record R {x:Text default "' + left + right +
                  '"}} create W as w build mainBuild {world w}')
        formatted = format_source(source).text
        self.assertIn('"' + left + '" +\n', formatted)
        self.assertIn('"' + right + '"', formatted)
        for src in (source, formatted):
            docs = snapshots({"a": parse_document(src, "a")})
            for report in (docs.check(), docs.analyze("a")):
                self.assertEqual(report["diagnostics"], [])
        restricted = source.replace("x:Text", "x:Label")
        self.assertIn(left + right, format_source(restricted).text)

    def test_errors(self):
        for args, data in [(("--write",), b""), (("--check", "--diff"), b""),
                           ((), b"\xff"), ((), b"module Incomplete {")]:
            result = self.cli("--diagnostic-format=jsonl", *args, data=data)
            self.assertEqual(result.returncode, 2)
            self.assertFalse(result.stdout)
            self.assertEqual(json.loads(result.stderr)["severity"], "error")
        with patch("garns.formatter.load_native", return_value=(object(), object())):
            with self.assertRaises(NativeUnavailable):
                format_source("")
        with self.assertRaises(FormatError) as error:
            format_source("// a\n// b\r")
        self.assertEqual(error.exception.line, 2)

    def setUp(self):
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.root = Path(root.name)
        self.path = self.root / "fmt"
        self.path.write_bytes(b"module M{}")
        self.other = self.root / "other.garns"

    def test_modes(self):
        self.path.chmod(0o640)
        mode = self.path.stat().st_mode
        self.assertEqual(self.cli("--check", self.path).returncode, 1)
        diff = self.cli("--diff", self.path)
        self.assertEqual(diff.returncode, 1)
        self.assertIn(b"+module M {}", diff.stdout)
        self.assertEqual(self.path.read_bytes(), b"module M{}")
        written = self.cli("--write", self.path)
        self.assertEqual(written.returncode, 0, written.stderr)
        self.assertEqual(self.path.read_bytes(), b"module M {}\n")
        stat = self.path.stat()
        self.assertEqual(stat.st_mode, mode)
        self.assertEqual(self.cli("--write", self.path).returncode, 0)
        self.assertEqual(self.path.stat().st_ino, stat.st_ino)

    def test_windows_path_and_handle_timestamps(self):
        from types import SimpleNamespace

        def info(ctime, birth=10, mtime=20):
            return SimpleNamespace(st_dev=1, st_ino=2, st_size=3, st_mode=4,
                                   st_ctime_ns=ctime, st_birthtime_ns=birth,
                                   st_mtime_ns=mtime)

        with patch.object(_fmt.os, "name", "nt"):
            path = _fmt._identity(info(10))
            self.assertEqual(path, _fmt._identity(info(30)))
            self.assertNotEqual(path, _fmt._identity(info(30, birth=11)))
            self.assertNotEqual(path, _fmt._identity(info(30, mtime=21)))
        with patch.object(_fmt.os, "name", "posix"):
            self.assertNotEqual(_fmt._identity(info(10)), _fmt._identity(info(30)))

    def test_batch_validation(self):
        for raw in [b"module X{", b"// a\n// b\r"]:
            self.other.write_bytes(raw)
            for mode in ("--write", "--diff", "--check"):
                result = self.cli(mode, self.path, self.other)
                self.assertEqual(result.returncode, 2)
                self.assertFalse(result.stdout)
                self.assertEqual(self.path.read_bytes(), b"module M{}")
                self.assertEqual(self.other.read_bytes(), raw)
        for path in [self.path, self.root]:
            self.assertEqual(self.cli("--write", self.path, path).returncode, 2)

    def test_link_and_race(self):
        jobs = _fmt._prepare([self.path])
        self.path.write_bytes(b"module X {}")
        with self.assertRaises(FormatError):
            _fmt._write(jobs)
        self.assertEqual(self.path.read_bytes(), b"module X {}")
        jobs = _fmt._prepare([self.path])
        self.path.rename(self.other)
        try:
            self.path.symlink_to(self.other)
        except OSError:
            self.skipTest("symlinks unavailable")
        with self.assertRaises(FormatError):
            _fmt._write(jobs)
        self.assertTrue(self.path.is_symlink())
        self.assertEqual(self.other.read_bytes(), b"module X {}")

    def test_partial_failure(self):
        self.other.write_bytes(b"module N{}")
        jobs = _fmt._prepare([self.path, self.other])
        replace = os.replace

        def interrupted(tmp, name):
            if name == self.other:
                raise PermissionError("test")
            replace(tmp, name)

        with patch("garns._fmt.os.replace", side_effect=interrupted):
            with self.assertRaisesRegex(FormatError, "not replaced"):
                _fmt._write(jobs)
        self.assertEqual(self.path.read_bytes(), b"module M {}\n")
        self.assertEqual(self.other.read_bytes(), b"module N{}")
        self.assertEqual(set(self.root.iterdir()), {self.path, self.other})

    @unittest.skipIf(os.name == "nt", "angle brackets are invalid in Windows filenames")
    def test_empty_name_is_not_stdin(self):
        sentinel = self.root / "<stdin>"
        sentinel.write_bytes(b"module M{}")
        result = subprocess.run(
            [sys.executable, "-B", "-m", "garns", "fmt", "--write", ""],
            cwd=self.root, capture_output=True, timeout=20,
            env=dict(os.environ, PYTHONPATH=str(Path(_fmt.__file__).resolve().parents[1])))
        self.assertEqual(result.returncode, 2)
        self.assertIn(b"E_FORMAT", result.stderr)
        self.assertEqual(sentinel.read_bytes(), b"module M{}")

    def test_interrupt_during_second_rename(self):
        replace = os.replace
        for after in (False, True):
            with self.subTest(after=after):
                self.path.write_bytes(b"module M{}")
                self.other.write_bytes(b"module N{}")
                jobs = _fmt._prepare([str(self.path), str(self.other)])

                def interrupt(tmp, name):
                    if name == str(self.other):
                        if after:
                            replace(tmp, name)
                        raise KeyboardInterrupt
                    replace(tmp, name)

                with patch("garns._fmt.os.replace", side_effect=interrupt):
                    with self.assertRaises(FormatError) as error:
                        _fmt._write(jobs)
                done = [str(self.path)] + ([str(self.other)] if after else [])
                self.assertIn(f"Replaced {done!r},", str(error.exception))
                self.assertEqual(self.path.read_bytes(), b"module M {}\n")
                expected = b"module N {}\n" if after else b"module N{}"
                self.assertEqual(self.other.read_bytes(), expected)
                self.assertEqual(set(self.root.iterdir()), {self.path, self.other})
