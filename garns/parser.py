#!/usr/bin/env python3
"""GARNS syntax parser. No name/type/authority checking."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time

from lark import Lark, Token, Tree, UnexpectedInput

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


CST_SCHEMA = "garns.cst.v2"
MAX_CST_DEPTH = 128


def make_parser(grammar: str | None = None) -> Lark:
    """Construct the shared LALR grammar; raw trees use the native v2 shape."""
    import os
    import pickle
    import tempfile
    import lark
    from io import BytesIO

    text = grammar if grammar is not None else (HERE / "grammar.lark").read_text(encoding="utf-8")
    options = dict(parser="lalr", lexer="contextual", propagate_positions=True,
                   keep_all_tokens=True, maybe_placeholders=False)
    key = hashlib.sha256((text + repr(options) + lark.__version__ +
                          repr(sys.version_info[:2])).encode()).hexdigest()
    cache_dir = Path(os.environ.get("GARNS_PARSER_CACHE", Path(tempfile.gettempdir()) / "garns-parser-tables"))
    saved = cache_dir / (key + ".pickle")
    try:
        return Lark.load(BytesIO(saved.read_bytes()))
    except (OSError, ValueError, EOFError, TypeError, AttributeError, ImportError, pickle.UnpicklingError):
        pass
    # Strict construction must not silently resolve a shift/reduce conflict.
    # Regex collision checks need an optional package; the table check does not.
    parser = Lark(text, **options)
    from lark.parsers.lalr_analysis import LALR_Analyzer
    analysis = LALR_Analyzer(parser.parser.parser_conf, strict=True)
    analysis.compute_lalr()
    try:
        cache_dir.mkdir(parents=True, exist_ok=True)
        with tempfile.NamedTemporaryFile(dir=cache_dir, delete=False) as stream:
            temporary = Path(stream.name)
            parser.save(stream)
        os.replace(temporary, saved)
    except OSError:
        if 'temporary' in locals():
            temporary.unlink(missing_ok=True)
    return parser


def parse_text(source: str, parser: Lark | None = None) -> Tree:
    """Parse into the new LALR tree; no legacy AST reconstruction is performed."""
    try:
        return (parser or make_parser()).parse(source)
    except UnexpectedInput as exc:
        offset = getattr(exc, "pos_in_stream", -1)
        if offset is None or offset < 0 or getattr(getattr(exc, 'token', None), 'type', None) == '$END':
            offset = len(source)
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        found = "end of input" if offset == len(source) else repr(source[offset:offset + 20])
        raise ValidationError(f"invalid syntax at {found}", line, column, offset) from exc


def parse_document(source: str, filename: str = "<input>", *, engine: str | None = None) -> dict:
    """One CST contract, native when available and Python/Lark otherwise.

    Native syntax/internal failures never trigger a second parser. Only an
    unavailable or incompatible optional extension permits automatic fallback.
    """
    import os
    selected = engine or os.environ.get("GARNS_PARSER_ENGINE", "auto")
    if selected not in {"auto", "python", "native"}:
        raise ValueError("parser engine must be auto, python, or native")
    if selected != "python":
        if __package__:
            from .native_parser import NativeUnavailable, NativeSyntaxError, NativeLimitError, parse_document as native_document
        else:
            from native_parser import NativeUnavailable, NativeSyntaxError, NativeLimitError, parse_document as native_document
        try:
            document = native_document(source, filename)
            if document.get("schema") != CST_SCHEMA:
                raise RuntimeError("native parser returned an incompatible CST schema")
            return document
        except NativeUnavailable:
            if selected == "native":
                raise
        except NativeLimitError as exc:
            raise ParserLimitError(str(exc), 1, 1, 0) from exc
        except NativeSyntaxError as exc:
            found = ('end of input' if exc.offset == len(source) else
                     repr(source[exc.offset:exc.offset + 20]))
            raise ValidationError(f'invalid syntax at {found}',
                                  exc.line, exc.column, exc.offset) from exc
    return tree_document(parse_text(source), source, filename)


def tree_document(tree: Tree, source: str, filename: str) -> dict:
    """Versioned concrete syntax tree: all grammar tokens and /// metadata remain."""

    pending = [(tree, 1)]
    while pending:
        current, depth = pending.pop()
        if depth > MAX_CST_DEPTH:
            raise ParserLimitError(
                f'syntax tree exceeds {MAX_CST_DEPTH}-node depth limit', 1, 1, 0)
        pending.extend((child, depth + 1) for child in current.children if isinstance(child, Tree))

    def encode(item):
        if isinstance(item, Token):
            return {
                "token": item.type,
                "text": str(item),
                "span": {
                    "start": item.start_pos,
                    "end": item.end_pos,
                    "line": item.line,
                    "column": item.column,
                    "end_line": item.end_line,
                    "end_column": item.end_column,
                },
            }
        meta = item.meta
        span = {
            "start": getattr(meta, "start_pos", 0),
            "end": getattr(meta, "end_pos", 0),
            "line": getattr(meta, "line", 1),
            "column": getattr(meta, "column", 1),
            "end_line": getattr(meta, "end_line", 1),
            "end_column": getattr(meta, "end_column", 1),
        }
        return {
            "node": str(item.data),
            "span": span,
            "children": [encode(child) for child in item.children],
        }

    root = encode(tree)
    root["span"] = {
        "start": 0,
        "end": len(source),
        "line": 1,
        "column": 1,
        "end_line": source.count("\n") + 1,
        "end_column": len(source) - source.rfind("\n"),
    }
    return {
        "schema": CST_SCHEMA,
        "file": filename,
        "source_sha256": hashlib.sha256(source.encode("utf-8")).hexdigest(),
        "root": root,
    }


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
        help="emit one JSON CST per valid file on stdout; status goes to stderr",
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
