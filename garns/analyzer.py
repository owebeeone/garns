"""GARNS native analyze command."""
import sys

from . import _commands


def main(argv=None):
    return _commands.main(["analyze", *(sys.argv[1:] if argv is None else argv)])


if __name__ == "__main__":
    raise SystemExit(main())
