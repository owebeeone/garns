#!/usr/bin/env python3
"""Record and compare complete frontend outputs while the test suites run.

Behavior-preserving refactors must leave every frontend result unchanged, not only
keep tests green. This tool runs the chosen suites with hooks on both routes'
entry points (`Resolver.run` and `ComponentCreationPass.run`) and records, per
test and per call, a canonical fingerprint of the complete result.

    python tools/report_harness.py record OUT.jsonl [unit corpus ...] [--pattern=test_x.py]
    python tools/report_harness.py compare BASE.jsonl NEW.jsonl

Canonical form: dataclasses and plain objects become field maps; shared or cyclic
objects become numbered back-references; random UUIDs are renumbered by first
appearance; sets and dict keys are ordered without depending on UUID values.
PYTHONHASHSEED is pinned so set iteration inside the frontend is reproducible.
"""
import dataclasses
import enum
import hashlib
import json
import os
import re
import tempfile
import subprocess
import sys
import unittest
from pathlib import Path, PurePath
from uuid import UUID

ROOT = Path(__file__).resolve().parents[1]
HASH_SEED = '0'

# Tests that write files use fresh temporary directories whose random names appear in
# paths and symbol IDs. Replace each such directory with a stable placeholder.
_SEPARATOR = r'[\\/]+'
_TEMP_PARTS = [re.escape(part) for part in
               re.split(r'[\\/]+', os.path.realpath(tempfile.gettempdir())) if part]
_TEMP_DIR = re.compile('(?i)' + _SEPARATOR.join(_TEMP_PARTS) + _SEPARATOR + r'tmp[A-Za-z0-9_]+')


def _stable_text(text):
    return _TEMP_DIR.sub('<tmpdir>', text) if 'tmp' in text else text


# ---- Canonical form ----------------------------------------------------------------

def _blind(value):
    """Cheap ordering key that does not depend on UUID values or object addresses."""
    if isinstance(value, UUID):
        return '<uuid>'
    if isinstance(value, (str, int, float, bool)) or value is None:
        return repr(value)
    if isinstance(value, enum.Enum):
        return f'{type(value).__name__}.{value.name}'
    if isinstance(value, PurePath):
        return value.as_posix()
    if isinstance(value, tuple):
        return '(' + ','.join(_blind(item) for item in value) + ')'
    return '<' + type(value).__name__ + '>'


class Canonical:
    def __init__(self):
        self.uuids = {}
        self.visited = {}

    def __call__(self, value):
        if isinstance(value, str):
            return _stable_text(value)
        if value is None or isinstance(value, (bool, int, float)):
            return value
        if isinstance(value, UUID):
            return self.uuids.setdefault(value, f'uuid#{len(self.uuids)}')
        if isinstance(value, enum.Enum):
            return f'{type(value).__name__}.{value.name}'
        if isinstance(value, PurePath):
            return _stable_text(str(value)).replace(chr(92), '/')
        if isinstance(value, (bytes, bytearray)):
            return {'__bytes__': hashlib.sha256(value).hexdigest()}
        key = id(value)
        if key in self.visited:
            return {'__ref__': self.visited[key]}
        self.visited[key] = len(self.visited)
        if isinstance(value, dict):
            items = sorted(value.items(), key=lambda kv: _blind(kv[0]))
            return {'__dict__': [[self(k), self(v)] for k, v in items]}
        if isinstance(value, (list, tuple)):
            return [self(item) for item in value]
        if isinstance(value, (set, frozenset)):
            return {'__set__': [self(item) for item in sorted(value, key=_blind)]}
        if dataclasses.is_dataclass(value) and not isinstance(value, type):
            return {'__type__': type(value).__name__,
                    'fields': [[f.name, self(getattr(value, f.name, None))]
                               for f in dataclasses.fields(value)]}
        if callable(value) or isinstance(value, type) or type(value).__name__ == 'module':
            return {'__callable__': getattr(value, '__qualname__', type(value).__name__)}
        state = getattr(value, '__dict__', None)
        if state is None and hasattr(value, '__slots__'):
            state = {name: getattr(value, name, None) for name in value.__slots__}
        if state is not None:
            items = sorted(state.items())
            return {'__type__': type(value).__name__, 'fields': [[k, self(v)] for k, v in items]}
        return {'__opaque__': type(value).__name__}


def fingerprint(result):
    """Whole-result hash plus per-field hashes, for a readable comparison."""
    canonical = Canonical()
    if isinstance(result, dict):
        fields = {name: canonical(result[name]) for name in sorted(result)}
    elif dataclasses.is_dataclass(result) or hasattr(result, '__dict__'):
        names = ([f.name for f in dataclasses.fields(result)] if dataclasses.is_dataclass(result)
                 else sorted(vars(result)))
        fields = {name: canonical(getattr(result, name, None)) for name in names}
    else:
        fields = {'value': canonical(result)}
    digests = {name: hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()[:16]
               for name, value in fields.items()}
    whole = hashlib.sha256(json.dumps(digests, sort_keys=True).encode()).hexdigest()[:16]
    return whole, digests


def readable_diagnostics(result):
    if isinstance(result, dict):
        return [f"{d.get('code')} {d.get('file', '')}:{d.get('line')}:{d.get('column')} {d.get('message')}"
                for d in result.get('diagnostics', [])]
    found = []
    for item in getattr(result, 'diagnostics', ()) or ():
        code = getattr(item, 'code', '')
        code = getattr(code, 'name', code)
        found.append(f'{code} {getattr(item, "message", "")}')
    return found


# ---- Recording ---------------------------------------------------------------------

class Recorder:
    def __init__(self):
        self.entries = []
        self.outcomes = {}
        self.test = '<import>'
        self.index = 0

    def hook(self, route, original):
        recorder = self

        def run(instance, *args, **kwargs):
            index = recorder.index
            recorder.index += 1
            entry = {'test': recorder.test, 'index': index, 'route': route}
            try:
                result = original(instance, *args, **kwargs)
            except BaseException as failure:
                entry['raised'] = f'{type(failure).__name__}: {str(failure)[:200]}'
                recorder.entries.append(entry)
                raise
            entry['hash'], entry['fields'] = fingerprint(result)
            entry['diagnostics'] = readable_diagnostics(result)
            recorder.entries.append(entry)
            return result

        run.__wrapped__ = original
        return run


def record(out_path, groups, pattern='test*.py'):
    sys.path[:0] = [str(ROOT), str(ROOT / 'tests'), str(ROOT / 'tools')]
    from garns.frontend.resolver import Resolver
    from garns.frontend.module_creation import ComponentCreationPass
    import run_tests

    recorder = Recorder()
    Resolver.run = recorder.hook('promoted', Resolver.run)
    ComponentCreationPass.run = recorder.hook('candidate', ComponentCreationPass.run)

    class Result(unittest.TextTestResult):
        def startTest(self, test):
            recorder.test, recorder.index = test.id(), 0
            super().startTest(test)

        def addSuccess(self, test):
            recorder.outcomes[test.id()] = 'ok'
            super().addSuccess(test)

        def addFailure(self, test, err):
            recorder.outcomes[test.id()] = 'FAIL'
            super().addFailure(test, err)

        def addError(self, test, err):
            recorder.outcomes[test.id()] = 'ERROR'
            super().addError(test, err)

        def addSkip(self, test, reason):
            recorder.outcomes[test.id()] = 'skip'
            super().addSkip(test, reason)

    suite = run_tests.build_suite(groups, pattern=pattern)
    with open(os.devnull, 'w') as sink:
        result = unittest.TextTestRunner(stream=sink, resultclass=Result, verbosity=0).run(suite)
    with open(out_path, 'w', encoding='utf-8') as out:
        out.write(json.dumps({'groups': groups, 'tests': result.testsRun, 'outcomes': recorder.outcomes}) + '\n')
        for entry in recorder.entries:
            out.write(json.dumps(entry, sort_keys=True) + '\n')
    print(f'recorded {len(recorder.entries)} frontend calls from {result.testsRun} tests '
          f'({len(result.failures)} failures, {len(result.errors)} errors) -> {out_path}')
    return 0 if result.wasSuccessful() else 1


# ---- Comparison --------------------------------------------------------------------

def load(path):
    with open(path, encoding='utf-8') as source:
        header = json.loads(source.readline())
        entries = {(e['test'], e['index'], e['route']): e for e in map(json.loads, source)}
    return header, entries


def compare(base_path, new_path, limit=20):
    base_header, base = load(base_path)
    new_header, new = load(new_path)
    problems = 0
    for test in sorted(set(base_header['outcomes']) | set(new_header['outcomes'])):
        before, after = base_header['outcomes'].get(test), new_header['outcomes'].get(test)
        if before != after:
            problems += 1
            print(f'OUTCOME {test}: {before} -> {after}')
    missing = sorted(set(base) - set(new))
    extra = sorted(set(new) - set(base))
    for key in missing[:limit]:
        print(f'MISSING call {key}')
    for key in extra[:limit]:
        print(f'EXTRA call {key}')
    problems += len(missing) + len(extra)
    shown = 0
    for key in sorted(set(base) & set(new)):
        a, b = base[key], new[key]
        if a.get('hash') == b.get('hash') and a.get('raised') == b.get('raised'):
            continue
        problems += 1
        if shown >= limit:
            continue
        shown += 1
        print(f'DIFFERENT {key[0]} call {key[1]} ({key[2]})')
        if a.get('raised') != b.get('raised'):
            print(f'    raised: {a.get("raised")} -> {b.get("raised")}')
        fields = sorted(name for name in set(a.get('fields', {})) | set(b.get('fields', {}))
                        if a.get('fields', {}).get(name) != b.get('fields', {}).get(name))
        if fields:
            print(f'    fields: {", ".join(fields)}')
        removed = [d for d in a.get('diagnostics', []) if d not in b.get('diagnostics', [])]
        added = [d for d in b.get('diagnostics', []) if d not in a.get('diagnostics', [])]
        for d in removed[:5]:
            print(f'    - {d}')
        for d in added[:5]:
            print(f'    + {d}')
    print(f'{len(base)} recorded calls compared; {problems} difference(s)')
    return 0 if problems == 0 else 1


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    if not argv or argv[0] not in {'record', 'compare'}:
        print(__doc__)
        return 2
    if argv[0] == 'compare':
        return compare(argv[1], argv[2])
    if os.environ.get('PYTHONHASHSEED') != HASH_SEED:
        environment = dict(os.environ, PYTHONHASHSEED=HASH_SEED)
        return subprocess.call([sys.executable, *sys.argv], env=environment)
    pattern = next((a.split('=', 1)[1] for a in argv if a.startswith('--pattern=')), 'test*.py')
    groups = [a for a in argv[2:] if not a.startswith('--')] or ['unit']
    return record(argv[1], groups, pattern)


if __name__ == '__main__':
    sys.exit(main())
