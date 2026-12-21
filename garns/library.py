"""Opt-in whole-library check of trusted source files, separate from selected analysis."""
import argparse
import json
from ._reports import dump_report, validate_report
from pathlib import Path
import sys


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("paths", nargs="+", type=Path)
    parser.add_argument("--require-complete", action="store_true")
    parser.add_argument("--max-template-depth", type=int, default=128)
    args = parser.parse_args(argv)
    paths = [str(path.absolute()) for root in args.paths
             for path in (sorted(root.rglob("*.garns")) if root.is_dir() else [root])]
    if not paths:
        parser.error("no *.garns files")
    if args.max_template_depth < 1:
        parser.error("max-template-depth must be positive")
    try:
        from _garns_native import load_library_documents
        snapshot = load_library_documents(paths)
        report = snapshot.check(args.require_complete, args.max_template_depth)
        validate_report(report, "library")
    except ImportError:
        parser.error("install the matching GARNS native extension with library checking support")
    except (ValueError, RuntimeError, OverflowError) as error:
        code = getattr(error, "code", "E_INPUT")
        print(json.dumps(dict(code=code, message=str(error))), file=sys.stderr)
        return 1 if code.startswith("E_PARSE") else 2
    for diagnostic in report["diagnostics"]:
        print(json.dumps(diagnostic), file=sys.stderr)
    if report["exit_code"] == 3:
        print(json.dumps(dict(code="E_INCOMPLETE", message="pending library obligations")), file=sys.stderr)
    print(dump_report(report))
    return report["exit_code"]


if __name__ == "__main__":
    sys.exit(main())
