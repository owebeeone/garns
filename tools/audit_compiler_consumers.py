"""Trace checkout Python callers of the legacy compiler, including local test helpers.

Run with python -m tools.audit_compiler_consumers from the member root.
Reports one short witness per consumer and dependency family. Strict mode fails
while edges remain. Pair with check_native_boundary for runtime and wheel audits
and a clean test run without legacy packages for computed or subprocess imports.
"""
import argparse
import ast
import os
from collections import deque
from pathlib import Path, PurePosixPath

from tools.check_native_boundary import RETIRED, imports, retired

def sources(root):
    def failed(error):
        raise error

    for directory, children, names in os.walk(root, onerror=failed):
        children[:] = sorted(child for child in children if not child.startswith('.')
                             and child not in ('__pycache__', 'target', 'node_modules'))
        for name in sorted(names):
            if name.endswith('.py'):
                path = Path(directory) / name
                yield PurePosixPath(path.relative_to(root)), path.read_bytes()


def module_name(path):
    parts = path.with_suffix('').parts
    if parts[-1] == '__init__':
        parts = parts[:-1]
    return '.'.join(parts)


def prefixes(name):
    while name:
        yield name
        name = name.rpartition('.')[0]


def witnesses(files):
    """Conservatively follow literal edges, even inside functions and disabled branches."""
    modules = {module_name(path): path for path in files}
    callers = {}
    pending = deque()
    for path, source in files.items():
        if retired(module_name(path)):
            continue
        for line, name in imports(source, path):
            if retired(name):
                family = next(f for f in RETIRED if name == f or name.startswith(f + '.'))
                pending.append((path, family, (f'{path}:{line}', name)))
                continue
            # Tests and standalone scripts can import siblings by unqualified name.
            bases = ['', '.'.join(path.parent.parts) + '.']
            if path.parts[0] in ('tests', 'legacy_tests', 'corpus_tests', 'db_tests'):
                bases.append('tests.')
            for base in bases:
                for part in prefixes(base + name):
                    if part in modules and modules[part] != path:
                        callers.setdefault(modules[part], set()).add((path, line))
    result = {}
    while pending:
        path, family, chain = pending.popleft()
        if (path, family) in result:
            continue
        result[path, family] = chain
        for caller, line in sorted(callers.get(path, ())):
            pending.append((caller, family, (f'{caller}:{line}', *chain)))
    return result


def assertions(source):
    """List assertion sites, including shared helpers outside test methods."""
    tree = ast.parse(source)
    for node in ast.walk(tree):
        if isinstance(node, ast.Assert) or (
            isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
            and (node.func.attr.startswith('assert') or node.func.attr in ('fail', 'accepted', 'rejected'))
        ):
            yield node.lineno


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('root', nargs='?', type=Path, default=Path.cwd())
    parser.add_argument('--strict', action='store_true')
    parser.add_argument('--assertions', action='store_true', help='include source line numbers for review')
    args = parser.parse_args()
    if not (args.root / 'garns/__init__.py').is_file():
        parser.error('expected a GARNS checkout')
    try:
        files = dict(sources(args.root))
    except OSError as error:
        parser.error(f'incomplete consumer scan: {error}')
    edges = witnesses(files)
    for (path, family), chain in sorted(edges.items()):
        print(family, ' -> '.join(chain), sep='\t')
        if args.assertions:
            print('  assertion sites', *sorted(set(assertions(files[path]))))
    return int(args.strict and bool(edges))


if __name__ == '__main__':
    raise SystemExit(main())
