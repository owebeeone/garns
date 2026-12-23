"""GARNS syntax and semantic frontend commands."""

import sys

from .parser import main as parse


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if args and args[0] == "analyze":
        from .analyzer import main as analyze

        return analyze(args[1:])
    if args and args[0] == "check":
        from .validator import main as check

        return check(args[1:])
    if args and args[0] == "fmt":
        from ._fmt import main as fmt

        return fmt(args[1:])
    if args and args[0] == "parse":
        return parse(args[1:])
    if args and args[0] in {"-h", "--help"}:
        print("usage: python -m garns {analyze,check,fmt,parse} ...")
        print("  analyze [FILE] mainBuild/mainDeployment analysis; defaults to main.garns")
        print("  check PATH...  scopes, identifiers, types, templates and inheritance")
        print("  fmt [FILE]     format stdin or a file, --check, --diff or --write")
        print("  parse PATH...  syntax only; --dump-tree emits a concrete syntax tree")
        print("Use analyze --help, check --help, fmt --help or parse --help for command options.")
        print("All commands accept --diagnostic-format {human,jsonl}.")
        print("Legacy PATH... syntax invocations remain supported.")
        return 0
    return parse(args)


if __name__ == "__main__":
    raise SystemExit(main())
