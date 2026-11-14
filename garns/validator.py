#!/usr/bin/env python3
"""Check GARNS scopes, identifiers, templates and inherited module contracts."""

import json
from pathlib import Path
import sys

from .frontend.loader import load
from .native_services import NativeServiceUnavailable, SnapshotPathError, _canonical_documents
from .diagnostics import (
    DiagnosticArgumentParser,
    DiagnosticFormat,
    add_diagnostic_option,
    emit,
    location,
    record,
)


def Resolver(documents):
    """Construct the production resolver lazily; retain the existing patch seam."""
    from .frontend import Resolver as resolver_type

    return resolver_type(documents)


def _check_snapshot(documents):
    """Use the production frontend until native report parity is established."""
    return Resolver(documents).run()


def check_documents(documents):
    """Check snapshots using the established canonical filesystem path identity."""
    return _check_snapshot(_canonical_documents(documents))


def main(argv=None):
    parser = DiagnosticArgumentParser(description=__doc__)
    add_diagnostic_option(parser)
    parser.add_argument("paths", nargs="+", type=Path)
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--cache-dir", type=Path)
    parser.add_argument(
        "--require-complete",
        action="store_true",
        help="also reject unresolved dependent template obligations",
    )
    args = parser.parse_args(argv)
    diagnostic_format = DiagnosticFormat(args.diagnostic_format)
    try:
        documents, errors = load(args.paths, args.cache_dir)
    except Exception as exc:
        emit([record("E_INTERNAL", f"{type(exc).__name__}: {exc}")], diagnostic_format)
        return 2
    if errors:
        emit(
            [
                getattr(error, "diagnostic", None) or record("E_INPUT", str(error))
                for error in errors
            ],
            diagnostic_format,
        )
        return 2
    try:
        report = check_documents(documents)
    except SnapshotPathError as exc:
        emit([record("E_CST_FORMAT", str(exc))], diagnostic_format)
        return 2
    except NativeServiceUnavailable as exc:
        emit([record("E_NATIVE_UNAVAILABLE", str(exc))], diagnostic_format)
        return 2
    except Exception as exc:
        emit([record("E_INTERNAL", f"{type(exc).__name__}: {exc}")], diagnostic_format)
        return 2
    records = [
        record(
            d["code"],
            d["message"],
            d["file"],
            d["line"],
            d["column"],
            related=[
                dict(
                    location=location(n.get("file"), n.get("line"), n.get("column")),
                    message="declaration " + str(n.get("declaration", "")),
                )
                for n in d["related"]
            ],
        )
        for d in report["diagnostics"]
    ]
    incomplete = (
        args.require_complete and not report["diagnostics"] and not report["complete"]
    )
    if incomplete:
        records.extend(
            record(
                "E_INCOMPLETE",
                f"unresolved dependent obligation: {o['parameter']}.{o['member']}: {o['reason']}",
                o["file"],
                o["line"],
            )
            for o in report["dependent_obligations"]
        )
    if args.json:
        print(json.dumps(report, indent=2))
    if diagnostic_format is DiagnosticFormat.JSONL:
        emit(records, diagnostic_format)
    elif not args.json:
        emit(records, stream=sys.stdout)
        print(
            f"{report['files']} files; {len(records)} errors; "
            f"{len(report['dependent_obligations'])} dependent obligations"
        )
    else:
        emit(records)
    if report["diagnostics"]:
        return 1
    if args.require_complete and not report["complete"]:
        return 3
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
