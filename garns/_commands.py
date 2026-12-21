"""Semantic command formatting and file integration over native snapshots."""
from ._reports import dump_report, validate_report
from pathlib import Path
import sys

from . import _snapshot
from .diagnostics import (DiagnosticArgumentParser, DiagnosticFormat,
                          DiagnosticSeverity, add_diagnostic_option, emit, location, record)


def _diagnostics(report):
    for d in report["diagnostics"]:
        yield record(d["code"], d["message"], d.get("file"), d.get("line"), d.get("column"),
                     related=[dict(location=location(n["file"], n["line"], n["column"]),
                                   message="declaration " + n["declaration"])
                              for n in d.get("related", ())])
    for group in report.get("reference_groups", ()):
        d = group["diagnostic"]
        yield record(d["code"], d["message"], **d["location"],
                     severity=DiagnosticSeverity(d["severity"]), related=d["related"])
    if report["exit_code"] == 3:
        for item in report["dependent_obligations"]:
            path = (f"{item['parameter']}.{item['member']}" if item["member"] else
                    " ".join(item["expression"]))
            message = (f"unresolved compile-time obligation: {path}" if report.get("mode") == "analysis"
                       else f"unresolved dependent obligation: {path}: {item['reason']}")
            yield record("E_INCOMPLETE", message, item["file"], item["line"], item["column"])


def main(argv=None):
    parser = DiagnosticArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    check = commands.add_parser("check")
    check.add_argument("paths", type=Path, nargs="+", help="files or recursive *.garns directories")
    check.add_argument("--require-complete", action="store_true",
                       help="exit 3 for pending obligations (allowed by default)")
    analyze = commands.add_parser("analyze")
    analyze.add_argument("entry", type=Path, nargs="?", default=Path("main.garns"),
                         help="selected application file (default main.garns)")
    analyze.add_argument("--write-renamer-proposals", action="store_true",
                         help="create new proposal files (off by default). Remove generated files to undo")
    for command in (check, analyze):
        command.raw_arguments = argv
        command.add_argument("--cache-dir", type=Path,
                             help="trusted local CST cache directory (disabled by default)")
        command.add_argument("--json", action="store_true",
                             help="emit the report as JSON on stdout (off by default)")
        add_diagnostic_option(command)
    args = parser.parse_args(argv)
    fmt = DiagnosticFormat(args.diagnostic_format)
    checking = args.command == "check"
    try:
        if checking:
            report = _snapshot.load(args.paths, args.cache_dir).check(args.require_complete)
            validate_report(report, "library")
        else:
            entry = args.entry.resolve()
            if not entry.is_file():
                emit([record("E_ANALYZE_ENTRY", "analysis requires an entry file", entry)], fmt)
                return 2
            report = _snapshot.load([entry], args.cache_dir).analyze(str(entry))
            validate_report(report, "analysis")
            if args.write_renamer_proposals:
                from .renamers.writer import write_proposals
                try:
                    report["written_renamer_proposals"] = write_proposals(
                        report["renamer_proposals"], report["input_files"])
                except (ValueError, OSError) as error:
                    report["diagnostics"].append(dict(code="E_RENAMER_OUTPUT",
                        message=str(error), file=str(entry), line=1, column=1, related=[]))
                    report.update(passed=False, complete=False, exit_code=1)
        diagnostics = list(_diagnostics(report))
    except (ValueError, RuntimeError, OSError, OverflowError) as error:
        at = getattr(error, "origin", None) or {}
        code = getattr(error, "code", "E_INTERNAL" if isinstance(error, RuntimeError) else "E_INPUT")
        notes = [dict(location=location(n["file"], n["line"], n["column"]), message=n["message"])
                 for n in getattr(error, "diagnostics", ())]
        emit([record("E_SYNTAX" if code == "E_PARSE" else code, str(error),
                     at.get("file"), at.get("line"), at.get("column"), related=notes)], fmt)
        return 2
    if args.json:
        print(dump_report(report, indent=2))
    human = not args.json and fmt is DiagnosticFormat.HUMAN
    emit(diagnostics, fmt, stream=sys.stdout if checking and human else sys.stderr)
    if human:
        if checking:
            print(f"{report['files']} files; {len(diagnostics)} errors; "
                  f"{len(report['dependent_obligations'])} dependent obligations")
        else:
            errors = sum(d["severity"] == "error" for d in diagnostics)
            print(f"{len(report['analysis_targets'])} targets; {report['files']} files; "
                  f"{errors} errors; {len(diagnostics)-errors} warnings; complete={report['complete']}; "
                  f"coverage_complete={report['coverage_complete']}")
    return report["exit_code"]


if __name__ == "__main__":
    sys.exit(main())
