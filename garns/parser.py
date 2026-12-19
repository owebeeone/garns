#!/usr/bin/env python3
"""GARNS syntax parser. No name/type/authority checking."""

from __future__ import annotations

import json
from pathlib import Path
import subprocess
import sys
import time


if __package__:
    from .diagnostics import (
        DiagnosticArgumentParser,
        DiagnosticFormat,
        add_diagnostic_option,
        emit,
        record,
    )
else:
    from diagnostics import (
        DiagnosticArgumentParser,
        DiagnosticFormat,
        add_diagnostic_option,
        emit,
        record,
    )

HERE = Path(__file__).resolve().parent
DEFAULT_TIMEOUT = 30.0


class ValidationError(ValueError):
    def __init__(self, message: str, line: int, column: int, offset: int):
        super().__init__(message)
        self.line, self.column, self.offset = line, column, offset


class ParserLimitError(ValidationError):
    """Syntax recognized, but the retained CST exceeds its document budget."""


CST_SCHEMA = "garns.cst.v3"
MAX_CST_DEPTH = 128


def parse_document(source: str, filename: str = "<input>") -> dict:
    """Return the standard GARNS CST retaining every token and source span."""
    if __package__:
        from . import native_parser as native
    else:
        import native_parser as native
    try:
        document = native.parse_document(source, filename)
    except native.NativeLimitError as exc:
        raise ParserLimitError(str(exc), exc.line, exc.column, exc.offset) from exc
    except native.NativeSyntaxError as exc:
        found = ('end of input' if exc.offset == len(source) else
                 repr(source[exc.offset:exc.offset + 20]))
        raise ValidationError(f'invalid syntax at {found}', exc.line,
                              exc.column, exc.offset) from exc
    if document.get("schema") != CST_SCHEMA:
        raise native.NativeUnavailable("Incompatible GARNS CST schema. Rebuild native/parser")
    return document


def worker(dump_tree: bool) -> int:
    source = sys.stdin.buffer.read().decode("utf-8")
    started = time.monotonic()
    try:
        document = parse_document(source)
        def count(node):
            return (1 if "node" in node else 0) + sum(count(child) for child in node.get("children", ()))
        result = {
            "valid": True,
            "nodes": count(document["root"]),
            "seconds": round(time.monotonic() - started, 6),
        }
        if dump_tree:
            result["tree"] = document
    except ValidationError as exc:
        result = {
            "valid": False,
            "message": str(exc),
            "line": exc.line,
            "column": exc.column,
            "offset": exc.offset,
            "code": "E_PARSE_LIMIT" if isinstance(exc, ParserLimitError) else "E_SYNTAX",
            "exit_status": 2 if isinstance(exc, ParserLimitError) else 1,
        }
    except Exception as exc:
        result = {
            "valid": False,
            "message": f"{type(exc).__name__}: {exc}",
            "line": None,
            "column": None,
            "code": "E_PARSER_INTERNAL",
            "exit_status": 2,
        }
    sys.stdout.buffer.write(
        json.dumps(result, ensure_ascii=False).encode("utf-8") + b"\n"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    args_parser = DiagnosticArgumentParser(description=__doc__)
    add_diagnostic_option(args_parser)
    args_parser.add_argument(
        "paths", nargs="+", type=Path, help="files or recursive *.garns directories"
    )
    args_parser.add_argument(
        "--dump-tree",
        action="store_true",
        help="emit one JSON CST per valid file on stdout (off by default), status goes to stderr",
    )
    args_parser.add_argument(
        "--timeout",
        type=float,
        default=DEFAULT_TIMEOUT,
        help="seconds per file, including grammar load (default: 30)",
    )
    args = args_parser.parse_args(argv)
    diagnostic_format = DiagnosticFormat(args.diagnostic_format)
    if not 0 < args.timeout <= 3600:
        args_parser.error(
            "limits must be positive; timeout must be at most 3600 seconds"
        )
    files = set()
    status = 0
    for path in args.paths:
        if path.is_dir():
            matches = list(path.rglob("*.garns"))
            if not matches:
                emit(
                    [record("E_NO_INPUT", "no *.garns files", path)], diagnostic_format
                )
                status = 2
            files.update(matches)
        else:
            files.add(path)
    for path in sorted(files):
        try:
            data = path.read_bytes()
            source = data.decode("utf-8")
            command = [sys.executable, str(Path(__file__).resolve()), "--_worker"]
            if args.dump_tree:
                command.append("--dump-tree")
            completed = subprocess.run(
                command,
                input=data,
                capture_output=True,
                timeout=args.timeout,
                check=False,
            )
            if completed.returncode != 0:
                raise ValueError(
                    "parser worker failed: "
                    + completed.stderr.decode("utf-8", errors="replace").strip()[-500:]
                )
            result = json.loads(completed.stdout)
        except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
            code = (
                "E_PARSE_TIMEOUT"
                if isinstance(exc, subprocess.TimeoutExpired)
                else "E_INPUT"
            )
            emit([record(code, f"input/budget error: {exc}", path)], diagnostic_format)
            status = 2
            continue
        if not result["valid"]:
            lines = source.splitlines()
            excerpt = None
            if result.get("line") is not None and 1 <= result["line"] <= len(lines):
                excerpt = dict(text=lines[result["line"] - 1], column=result["column"])
            emit(
                [
                    record(
                        result["code"],
                        result["message"],
                        path,
                        result["line"],
                        result["column"],
                        source=excerpt,
                    )
                ],
                diagnostic_format,
            )
            status = max(status, result.get("exit_status", 1))
        else:
            if args.dump_tree:
                result["tree"]["file"] = str(path)
                print(json.dumps(result["tree"], ensure_ascii=False))
            if diagnostic_format is DiagnosticFormat.HUMAN:
                print(
                    f'{path}: valid ({result["nodes"]} nodes, {result["seconds"]:.3f}s)',
                    file=sys.stderr if args.dump_tree else sys.stdout,
                )
    return status


if __name__ == "__main__":
    if "--_worker" in sys.argv:
        raise SystemExit(worker("--dump-tree" in sys.argv))
    raise SystemExit(main())
