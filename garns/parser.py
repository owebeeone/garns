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
DEFAULT_MAX_BYTES = 262_144
DEFAULT_TIMEOUT = 30.0


class ValidationError(ValueError):
    def __init__(self, message: str, line: int, column: int, offset: int):
        super().__init__(message)
        self.line, self.column, self.offset = line, column, offset


class _CanonicalTree(Tree):
    """Collapse equivalent reference derivations before Lark expands parents.

    Explicit Earley forests share subtrees. Propagating an unresolved duplicate
    through each enclosing rule forms a Cartesian product even though argument
    normalization will later make every copy identical. Canonicalize each local
    ambiguity at construction; genuinely distinct alternatives remain explicit.
    """
    def __new__(cls, data, children, meta=None):
        tree = Tree(data, children, meta)
        return canonical_argument_references(tree, argument=True) if data == '_ambig' else tree


def make_parser(grammar: str | None = None) -> Lark:
    return Lark(
        grammar if grammar is not None else (HERE / "grammar.lark").read_text(),
        parser="earley",
        lexer="dynamic",
        ambiguity="explicit",
        propagate_positions=True,
        keep_all_tokens=True,
        maybe_placeholders=False,
        tree_class=_CanonicalTree,
    )


def parse_text(source: str, parser: Lark | None = None) -> Tree:
    """Parse the complete string; reject syntax errors and every ambiguous forest.

    This library API has no execution deadline. The CLI isolates each file in a
    subprocess and imposes byte/time limits, including grammar construction.
    """
    try:
        tree = (parser or make_parser()).parse(source)
    except UnexpectedInput as exc:
        offset = getattr(exc, "pos_in_stream", -1)
        if offset is None or offset < 0:
            offset = len(source)
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        found = (
            "end of input"
            if offset == len(source)
            else repr(source[offset : offset + 20])
        )
        raise ValidationError(
            f"invalid syntax at {found}", line, column, offset
        ) from exc
    tree = canonical_argument_references(tree)
    ambiguity = next(tree.find_data("_ambig"), None)
    if ambiguity is not None:

        def divergence(left, right):
            if isinstance(left, Tree) and isinstance(right, Tree):
                if left.data == right.data and len(left.children) == len(
                    right.children
                ):
                    for a, b in zip(left.children, right.children):
                        if a != b:
                            return divergence(a, b)
                return left
            return left

        different = divergence(ambiguity.children[0], ambiguity.children[1])
        tokens = (
            different.scan_values(lambda value: isinstance(value, Token))
            if isinstance(different, Tree)
            else [different]
        )
        positions = [token.start_pos for token in tokens if token.start_pos is not None]
        offset = min(positions, default=0)
        line = source.count("\n", 0, offset) + 1
        column = offset - source.rfind("\n", 0, offset)
        raise ValidationError(
            f"ambiguous syntax ({len(ambiguity.children)} alternatives); add an explicit boundary",
            line,
            column,
            offset,
        )
    return tree


def canonical_argument_references(tree, argument=False, _memo=None):
    """A bare argument name is one reference, whether parsed as type or value.

    Formal parameter kinds determine its meaning during resolution.
    Applied/member boundaries are likewise one authored reference. Collapse
    only identical forests after this syntactic normalization; genuine operator
    or delimiter ambiguities still reach the ordinary parser diagnostic.
    """
    if not isinstance(tree, Tree):
        return tree
    if _memo is None:
        _memo = {}
    key = (id(tree), argument)
    if key in _memo:
        return _memo[key]
    def remember(value):
        _memo[key] = value
        return value
    if tree.data == '_ambig':
        variants = [canonical_argument_references(c, argument, _memo) for c in tree.children]
        unique = []
        for variant in variants:
            if variant not in unique:
                unique.append(variant)
        return remember(unique[0] if len(unique) == 1 else Tree('_ambig', unique, meta=tree.meta))
    alias_target = None
    if tree.data == 'alias_template_decl' or (tree.data == 'specialization_decl' and any(
            isinstance(c, Token) and c.type == 'KW_ALIAS' for c in tree.children)):
        alias_target = next((c for c in reversed(tree.children) if isinstance(c, Tree)), None)
    if tree.data == 'template_parameter' and any(
            isinstance(c, Token) and str(c) == '=' for c in tree.children):
        alias_target = next((c for c in reversed(tree.children) if isinstance(c, Tree)), None)
    tree = Tree(tree.data, [canonical_argument_references(c, tree.data == 'type_arguments' or c is alias_target, _memo)
                            for c in tree.children], meta=tree.meta)
    if tree.data == 'applied_reference':
        tree = Tree('type_ref', tree.children, meta=tree.meta)
    # An applied atom followed by .member has the same syntax as a longer
    # applied reference. Join that boundary without choosing a parse priority.
    if tree.data == 'postfix' and tree.children and isinstance(tree.children[0], Tree) and tree.children[0].data == 'type_ref':
        reference, *parts = tree.children
        while parts and isinstance(parts[0], Tree) and parts[0].data == 'postfix_part' and str(parts[0].children[0]) == '.':
            dot, name = parts.pop(0).children
            token = name.children[0]
            segment = Tree('type_segment', [Token.new_borrow_pos('TYPE_NAME', str(token), token)], meta=name.meta)
            meta = type(reference.meta)()
            meta.__dict__.update(reference.meta.__dict__)
            meta.end_pos, meta.end_line, meta.end_column = token.end_pos, token.end_line, token.end_column
            reference = Tree('type_ref', [*reference.children, dot, segment], meta=meta)
        tree = Tree('postfix', [reference, *parts], meta=tree.meta) if parts else reference
    if argument and tree.data in {'identifier', 'path', 'callable_path', 'postfix', 'type_ref'}:
        tokens = list(tree.scan_values(lambda item: isinstance(item, Token)))
        if tokens and all((str(t) == '.' if i % 2 else str(t).isidentifier())
                          for i, t in enumerate(tokens)) and len(tokens) % 2:
            segments = []
            for token in tokens:
                if str(token) == '.':
                    segments.append(token)
                else:
                    segments.append(Tree('type_segment', [Token.new_borrow_pos('TYPE_NAME', str(token), token)],
                                         meta=tree.meta))
            return remember(Tree('type_ref', segments, meta=tree.meta))
    return remember(tree)


def tree_document(tree: Tree, source: str, filename: str) -> dict:
    """Versioned concrete syntax tree: all grammar tokens and /// metadata remain."""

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
        "schema": "garns.cst.v1",
        "file": filename,
        "source_sha256": hashlib.sha256(source.encode("utf-8")).hexdigest(),
        "root": root,
    }


def worker(dump_tree: bool) -> int:
    source = sys.stdin.buffer.read().decode("utf-8")
    started = time.monotonic()
    try:
        tree = parse_text(source)
        result = {
            "valid": True,
            "nodes": sum(1 for _ in tree.iter_subtrees()),
            "seconds": round(time.monotonic() - started, 6),
        }
        if dump_tree:
            result["tree"] = tree_document(tree, source, "<input>")
    except ValidationError as exc:
        result = {
            "valid": False,
            "message": str(exc),
            "line": exc.line,
            "column": exc.column,
            "offset": exc.offset,
            "code": "E_AMBIGUOUS" if str(exc).startswith("ambiguous") else "E_SYNTAX",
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
    args_parser.add_argument("--max-bytes", type=int, default=DEFAULT_MAX_BYTES)
    args_parser.add_argument(
        "--timeout",
        type=float,
        default=DEFAULT_TIMEOUT,
        help="seconds per file, including grammar load (default: 30)",
    )
    args = args_parser.parse_args(argv)
    diagnostic_format = DiagnosticFormat(args.diagnostic_format)
    if args.max_bytes <= 0 or not 0 < args.timeout <= 3600:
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
            with path.open("rb") as stream:
                data = stream.read(args.max_bytes + 1)
            if len(data) > args.max_bytes:
                raise ValueError(f"exceeds {args.max_bytes}-byte input limit")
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
