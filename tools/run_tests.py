#!/usr/bin/env python3
"""Select fast, slow-corpus or actual-database suites without implicit services."""
import argparse
import importlib.util
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import unittest

ROOT = Path(__file__).resolve().parents[1]
GROUPS = {
    'unit': ROOT/'tests',
    'legacy': None,
    'corpus': ROOT/'corpus_tests',
    'sqlite': ROOT/'db_tests/sqlite',
    'postgresql': ROOT/'db_tests/postgresql',
    'mongodb': ROOT/'db_tests/mongodb',
}
REQUIRES = {
    'postgresql': ('GARNS_TEST_POSTGRES_DSN', 'psycopg'),
    'mongodb': ('GARNS_TEST_MONGO_URI', 'pymongo'),
}


# The final member revision with the original legacy suite and its helpers.
LEGACY_REVISION = '962f6b7107088f2a5409b58935e17792b15949cb'


# Executed in the child only. Use the archived loader with its own helpers.
# Only an actual empty discovery can use the parent's match. Archive and
# child failures propagate without inspecting error text or special exit codes.
_ARCHIVED_SUITE = """
import sys
import unittest
sys.path.insert(0, 'tools')
from run_tests import build_suite, cases

suite = build_suite(['legacy'], sys.argv[1])
if not suite.countTestCases():
    if sys.argv[2] == 'allow-empty':
        raise SystemExit(0)
    print('selection discovered no tests', file=sys.stderr)
    raise SystemExit(2)
if '--list' in sys.argv[3:]:
    for case in cases(suite):
        print(case.id())
else:
    print('Test groups: legacy', flush=True)
    runner = unittest.TextTestRunner(verbosity=2 if '--verbose' in sys.argv[3:] else 1,
                                     failfast='--failfast' in sys.argv[3:])
    raise SystemExit(0 if runner.run(suite).wasSuccessful() else 1)
"""


def run_legacy(args, *, allow_empty=False):
    """Run the private contracts in a temporary, revision-matched source tree."""
    with TemporaryDirectory(prefix='garns-legacy-') as directory:
        archive = Path(directory) / 'legacy.zip'
        try:
            subprocess.run(['git', '--no-replace-objects', 'archive', '--format=zip',
                            '-o', str(archive), LEGACY_REVISION, 'garns', 'legacy_tests',
                            'tools', 'tests', 'TEMPLATES.md'], cwd=ROOT, check=True)
        except (OSError, subprocess.CalledProcessError) as error:
            print(f'Legacy tests require local GARNS history at {LEGACY_REVISION}: {error}',
                  file=sys.stderr)
            return 2
        with ZipFile(archive) as snapshot:
            snapshot.extractall(directory)
        command = [sys.executable, '-B', '-c', _ARCHIVED_SUITE, args.pattern,
                   'allow-empty' if allow_empty else 'require-match']
        if args.list:
            command.append('--list')
        if args.verbose:
            command.append('--verbose')
        if args.failfast:
            command.append('--failfast')
        return subprocess.run(command, cwd=directory).returncode


def expand_groups(groups):
    expanded = list(GROUPS) if 'all' in groups else groups
    return list(dict.fromkeys(expanded))


def build_suite(groups, pattern='test*.py'):
    for path in (ROOT, ROOT/'tests'):
        if str(path) not in sys.path:
            sys.path.insert(0, str(path))
    suite = unittest.TestSuite()
    for group in expand_groups(groups):
        if group == 'legacy':
            raise ValueError('Run legacy through tools/run_tests.py in its isolated process')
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
                        help='default: unit; run unit legacy for current and archived tests')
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
    legacy = 'legacy' in groups
    if legacy:
        groups.remove('legacy')
        if not groups:
            return run_legacy(args)
    suite = build_suite(groups, args.pattern)
    if not suite.countTestCases():
        if legacy:
            return run_legacy(args)
        parser.error('selection discovered no tests')
    if args.list:
        for case in cases(suite):
            print(case.id())
        sys.stdout.flush()
        return run_legacy(args, allow_empty=True) if legacy else 0
    print('Test groups: '+', '.join(groups), flush=True)
    result = unittest.TextTestRunner(verbosity=2 if args.verbose else 1,
                                    failfast=args.failfast).run(suite)
    status = 0 if result.wasSuccessful() else 1
    if legacy and not (status and args.failfast):
        archived = run_legacy(args, allow_empty=True)
        return status or archived
    return status


if __name__ == '__main__':
    raise SystemExit(main())
