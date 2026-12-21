"""Opt-in native selected analysis of trusted GARNS sources before the CLI switch."""
import argparse
import json
from ._reports import dump_report, validate_report
from pathlib import Path
import sys


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("entry", type=Path, default=Path("main.garns"), nargs="?")
    parser.add_argument("--max-template-depth", type=int, default=128)
    parser.add_argument("--write-renamer-proposals", action="store_true")
    args = parser.parse_args(argv)
    if args.max_template_depth < 1:
        parser.error("max-template-depth must be positive")
    entry = str(args.entry.absolute())
    try:
        from _garns_native import load_library_documents
        snapshot = load_library_documents([entry])
        report = snapshot.analyze(entry, args.max_template_depth)
        validate_report(report, "analysis")
    except (ImportError, AttributeError):
        parser.error("install the matching GARNS native extension with selected analysis")
    except (ValueError, RuntimeError, OverflowError) as error:
        code = getattr(error, "code", "E_INPUT")
        print(json.dumps(dict(code=code, message=str(error))), file=sys.stderr)
        return 1 if code.startswith("E_PARSE") else 2
    if args.write_renamer_proposals:
        from .renamers.writer import write_proposals
        try:
            report["written_renamer_proposals"] = write_proposals(
                report["renamer_proposals"], report["input_files"])
        except (ValueError, OSError) as error:
            report["diagnostics"].append(dict(code="E_RENAMER_OUTPUT", message=str(error),
                                              file=entry, line=1, column=1, related=[]))
            report.update(passed=False, complete=False, exit_code=1)
    for diagnostic in report["diagnostics"]:
        print(json.dumps(diagnostic), file=sys.stderr)
    for group in report["reference_groups"]:
        print(json.dumps(group["diagnostic"]), file=sys.stderr)
    if report["exit_code"] == 3:
        print(json.dumps(dict(code="E_INCOMPLETE", message="pending selected obligations")),
              file=sys.stderr)
    print(dump_report(report))
    return report["exit_code"]


if __name__ == "__main__":
    sys.exit(main())
