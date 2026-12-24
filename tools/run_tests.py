#!/usr/bin/env python3
"""Select fast, slow-corpus or actual-database suites without implicit services."""
import argparse
import importlib.util
import os
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
GROUPS = {
    'unit': ROOT/'tests',
    'legacy': ROOT/'legacy_tests',
    'corpus': ROOT/'corpus_tests',
    'sqlite': ROOT/'db_tests/sqlite',
    'postgresql': ROOT/'db_tests/postgresql',
    'mongodb': ROOT/'db_tests/mongodb',
}
REQUIRES = {
    'postgresql': ('GARNS_TEST_POSTGRES_DSN', 'psycopg'),
    'mongodb': ('GARNS_TEST_MONGO_URI', 'pymongo'),
}


def expand_groups(groups):
    expanded = list(GROUPS) if 'all' in groups else groups
    return list(dict.fromkeys(expanded))


def build_suite(groups, pattern='test*.py'):
    for path in (ROOT, ROOT/'tests'):
        if str(path) not in sys.path:
            sys.path.insert(0, str(path))
    suite = unittest.TestSuite()
    for group in expand_groups(groups):
        # A fresh loader avoids retaining another group's discovery root.
        suite.addTests(unittest.TestLoader().discover(str(GROUPS[group]), pattern=pattern))
    return suite


def cases(suite):
    for item in suite:
        if isinstance(item, unittest.TestSuite):
            yield from cases(item)
        else:
            yield item


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('groups', nargs='*', choices=[*GROUPS, 'all'],
                        help='default: unit; run unit legacy for full pre-retirement coverage')
    parser.add_argument('--list', action='store_true', help='list selected IDs without running tests')
    parser.add_argument('--pattern', default='test*.py', help='unittest filename pattern')
    parser.add_argument('-v', '--verbose', action='store_true')
    parser.add_argument('--failfast', action='store_true')
    args = parser.parse_args(argv)
    groups = expand_groups(args.groups or ['unit'])
    if not args.list:
        for group in groups:
            if group not in REQUIRES:
                continue
            variable, driver = REQUIRES[group]
            if not os.environ.get(variable):
                parser.error(group+' suite requires '+variable+'; no implicit server is selected')
            if importlib.util.find_spec(driver) is None:
                parser.error(group+' suite requires optional '+driver+' driver (requirements-migrations.txt)')
    os.chdir(ROOT)
    suite = build_suite(groups, args.pattern)
    if not suite.countTestCases():
        parser.error('selection discovered no tests')
    if args.list:
        for case in cases(suite):
            print(case.id())
        return 0
    print('Test groups: '+', '.join(groups), flush=True)
    result = unittest.TextTestRunner(verbosity=2 if args.verbose else 1,
                                    failfast=args.failfast).run(suite)
    return 0 if result.wasSuccessful() else 1


if __name__ == '__main__':
    raise SystemExit(main())
