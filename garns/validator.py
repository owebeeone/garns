#!/usr/bin/env python3
"""Check GARNS scopes, identifiers, templates and inherited module contracts."""
import argparse
import json
from pathlib import Path
import sys

from .frontend import Resolver
from .frontend.loader import load


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('paths', nargs='+', type=Path)
    parser.add_argument('--json', action='store_true')
    parser.add_argument('--cache-dir', type=Path)
    parser.add_argument('--require-complete', action='store_true',
                        help='also reject unresolved dependent template obligations')
    args = parser.parse_args(argv)
    documents, errors = load(args.paths, args.cache_dir)
    if errors:
        print('\n'.join(errors), file=sys.stderr)
        return 2
    report = Resolver(documents).run()
    if args.json:
        print(json.dumps(report, indent=2))
    else:
        for diagnostic in report['diagnostics']:
            print('{file}:{line}:{column}: {code}: {message}'.format(**diagnostic))
            for related in diagnostic['related']:
                print('  {file}:{line}:{column}: declaration {declaration}'.format(**related))
        print(f"{report['files']} files; {len(report['diagnostics'])} errors; "
              f"{len(report['dependent_obligations'])} dependent obligations")
    if report['diagnostics']:
        return 1
    if args.require_complete and not report['complete']:
        return 3
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
