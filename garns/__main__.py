"""GARNS syntax and semantic frontend commands."""

import sys

from .parser import main as parse


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if args and args[0] == "check":
        from .validator import main as check

        return check(args[1:])
    if args and args[0] == "parse":
        return parse(args[1:])
    if args and args[0] in {"-h", "--help"}:
        print("usage: python -m garns {check,parse} ...")
        print("  check PATH...  scopes, identifiers, types, templates and inheritance")
        print("  parse PATH...  syntax only; --dump-tree emits a concrete syntax tree")
        print("Use check --help or parse --help for command options.")
        print("Both commands accept --diagnostic-format {human,jsonl}.")
        print("Legacy PATH... syntax invocations remain supported.")
        return 0
    return parse(args)


if __name__ == "__main__":
    raise SystemExit(main())
