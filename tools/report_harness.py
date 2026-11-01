#!/usr/bin/env python3
"""Record and compare complete frontend outputs while the test suites run.

Behavior-preserving refactors must leave every frontend result unchanged, not only
keep tests green. This tool runs the chosen suites with hooks on the frontend's
entry points and records, per test and per call, a canonical fingerprint of the
complete result:

- `promoted`: each `Resolver.run` report;
- `analysis`: each `analyze_resolved` report (the analyzer's own resolver pass);
- `graph`: each `from_documents` resolved graph, walked through the public API
  classes after the test finishes;
- `candidate`: each `ComponentCreationPass.run` result (route being retired).

    python tools/report_harness.py record OUT.jsonl [unit corpus ...] [--pattern=test_x.py]
    python tools/report_harness.py record-corpus OUT.jsonl
    python tools/report_harness.py compare BASE.jsonl NEW.jsonl

Canonical form: dataclasses and plain objects become field maps; shared or cyclic
objects become numbered back-references; random UUIDs and 64-hex hash IDs are
renumbered by first appearance; sets and dict keys are ordered without depending on UUID values.
Inside the order-free report logs, each hash ID instead becomes the content identity of
the relation reference it names (`ContentIdentities`), which is the same in every entry.
PYTHONHASHSEED is pinned so set iteration inside the frontend is reproducible.
"""
import dataclasses
import enum
from collections.abc import Mapping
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


def _path_pattern(path):
    parts = [re.escape(part) for part in re.split(r'[\\/]+', str(path)) if part]
    return re.compile('(?i)' + _SEPARATOR.join(parts) + r'(?=[\\/]|$|[^A-Za-z0-9_.-])')


# Recordings must not depend on where the checkout lives or which drive is current:
# the member root, and the synthetic `/virtual` root that tests resolve, become
# placeholders. Longer prefixes first.
_ROOTS = sorted([(_path_pattern(ROOT), '<root>'),
                 (_path_pattern(Path('/virtual').resolve()), '<virtual>')],
                key=lambda item: -len(item[0].pattern))


def _stable_text(text):
    if '/' not in text and '\\' not in text:
        return text
    if 'tmp' in text:
        text = _TEMP_DIR.sub('<tmpdir>', text)
    for pattern, placeholder in _ROOTS:
        text = pattern.sub(placeholder, text)
    return text


# ---- Canonical form ----------------------------------------------------------------

_BIG_INT_BITS = 4096   # well under the 4,300-digit decimal conversion limit
_HEX_ID = re.compile(r'(?<![0-9a-f])[0-9a-f]{64}(?![0-9a-f])')


def _blind(value):
    """Cheap ordering key that does not depend on UUID values, hash IDs or addresses."""
    if isinstance(value, UUID):
        return '<uuid>'
    if isinstance(value, str):
        return repr(_HEX_ID.sub('<sha>', _stable_text(value)))
    if isinstance(value, int) and not isinstance(value, bool) and value.bit_length() > _BIG_INT_BITS:
        return 'bigint:' + hex(value)
    if isinstance(value, (int, float, bool)) or value is None:
        return repr(value)
    if isinstance(value, enum.Enum):
        return f'{type(value).__name__}.{value.name}'
    if isinstance(value, PurePath):
        return _stable_text(str(value)).replace(chr(92), '/')
    if isinstance(value, tuple):
        return '(' + ','.join(_blind(item) for item in value) + ')'
    return '<' + type(value).__name__ + '>'


class Canonical:
    def __init__(self):
        self.uuids = {}
        self.hashes = {}
        self.visited = {}

    def __call__(self, value):
        if isinstance(value, str):
            # 64-hex runs are opaque hash IDs (alone or prefixed, as in `field:<hash>`);
            # some hash a random temporary path.
            text = _stable_text(value)
            if len(text) >= 64:
                text = _HEX_ID.sub(lambda m: self.hashes.setdefault(
                    m.group(0), f'sha#{len(self.hashes)}'), text)
            return text
        if isinstance(value, int) and not isinstance(value, bool) and value.bit_length() > _BIG_INT_BITS:
            # Decimal conversion of huge integers is refused by Python; hex is exact.
            return {'__bigint__': hex(value)}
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
            return {'__ref__': self.visited[key][0]}
        # Keep the object alive: a freed temporary's id can be reused by a later,
        # different object, which would otherwise be recorded as a back-reference.
        self.visited[key] = (len(self.visited), value)
        if isinstance(value, Mapping):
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


class HarnessError(Exception):
    """A result the harness cannot record without hiding a difference."""


# The fields `selected` hashes into a relation reference ID
# (garns/frontend/collection_types.py).
_IDENTITY_FIELDS = ('declaration', 'instance', 'surface', 'recursive', 'arguments',
                    'bindings', 'role_owner')


def _texts(value):
    """Every string inside nested lists and mappings, keys included."""
    if isinstance(value, str):
        yield value
    elif isinstance(value, Mapping):
        for key, item in value.items():
            yield from _texts(key)
            yield from _texts(item)
    elif isinstance(value, (list, tuple)):
        for item in value:
            yield from _texts(item)


class ContentIdentities:
    """Report-wide, order-independent identities for the hash IDs of one report.

    A relation reference ID is the SHA-256 of an exact reference's declaration uid,
    instance and surface and of the IDs of its arguments, bindings and role owner
    (`selected`). The uids hold absolute paths, so one reference has another ID in
    another checkout or temporary directory. Its content identity hashes the same fields
    with paths made stable and nested IDs replaced by their own content identities, so
    it is equal across runs and resolvers exactly when the referenced instance is equal.
    A `recursive` reference carries no nested IDs, which ends every cycle. A hash ID that
    is not a key of the report's `relation_references` is a harness error.
    """

    def __init__(self, references):
        self.references = references if isinstance(references, Mapping) else {}
        self.known = {}

    def replace(self, text, field):
        """`text` with each 64-hex run replaced by its content identity."""
        if len(text) < 64:
            return text
        return _HEX_ID.sub(lambda match: self.identity(match.group(0), field), text)

    def identity(self, reference_id, field):
        # Nested IDs first, without recursion: reference chains can be deeper than
        # Python's recursion limit.
        pending, active = [(reference_id, False)], set()
        while pending:
            current, expanded = pending.pop()
            if current in self.known:
                continue
            entry = self.references.get(current)
            if not isinstance(entry, Mapping):
                raise HarnessError(f'{field}: hash ID {current} is not a key of the '
                                   f'report\'s relation_references')
            identity = {name: entry[name] for name in _IDENTITY_FIELDS if name in entry}
            if not expanded:
                if current in active:
                    raise HarnessError(f'{field}: relation reference {current} contains itself')
                active.add(current)
                pending.append((current, True))
                for text in _texts(identity):
                    pending.extend((match.group(0), False)
                                   for match in _HEX_ID.finditer(_stable_text(text)))
                continue
            active.discard(current)
            content = json.dumps(self._content(identity), sort_keys=True)
            self.known[current] = hashlib.sha256(content.encode()).hexdigest()
        return self.known[reference_id]

    def _content(self, value):
        if isinstance(value, str):
            text = _stable_text(value)
            return _HEX_ID.sub(lambda match: self.known[match.group(0)], text) if (
                len(text) >= 64) else text
        if isinstance(value, Mapping):
            return {self._content(key): self._content(item) for key, item in value.items()}
        if isinstance(value, (list, tuple)):
            return [self._content(item) for item in value]
        return value


class _OrderFreeCanonical(Canonical):
    """One entry of an order-free log: hash IDs become their content identities."""

    def __init__(self, identities, field):
        super().__init__()
        self.identities, self.field = identities, field

    def __call__(self, value):
        if isinstance(value, str):
            return self.identities.replace(_stable_text(value), self.field)
        return super().__call__(value)


# Report logs that record work as it happened. A resolver that repeats less work, or
# visits instances in another order, produces the same entries with fewer duplicates
# or in another order. Parity compares them as deduplicated, content-ordered sets.
# Tests that rely on a log's order (for example `relation_checks[-1]`) still check it.
# `dependent_obligations` is not one of them: the CLI emits one E_INCOMPLETE record per
# obligation in report order (R6), so it is compared as the exact list.
ORDER_FREE_REPORT_FIELDS = frozenset({
    'selection_trace', 'template_applications', 'candidate_rejections',
    'external_bindings', 'relation_checks', 'read_dependencies', 'representation_checks',
})


def _order_free(entries, field, identities):
    if not isinstance(entries, (list, tuple)):
        return _OrderFreeCanonical(identities, field)(entries)
    unique = {json.dumps(_OrderFreeCanonical(identities, field)(entry), sort_keys=True)
              for entry in entries}
    return {'__set__': sorted(unique)}


def fingerprint(result):
    """Whole-result hash plus per-field hashes, for a readable comparison."""
    canonical = Canonical()
    if isinstance(result, dict):
        identities = ContentIdentities(result.get('relation_references'))
        fields = {name: (_order_free(result[name], name, identities)
                         if name in ORDER_FREE_REPORT_FIELDS else canonical(result[name]))
                  for name in sorted(result)}
    elif dataclasses.is_dataclass(result) or hasattr(result, '__dict__'):
        names = ([f.name for f in dataclasses.fields(result)] if dataclasses.is_dataclass(result)
                 else sorted(vars(result)))
        fields = {name: canonical(getattr(result, name, None)) for name in names}
    else:
        fields = {'value': canonical(result)}
    digests = {name: hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()[:16]
               for name, value in fields.items()}
    whole = hashlib.sha256(json.dumps(digests, sort_keys=True).encode()).hexdigest()[:16]
    dump = os.environ.get('GARNS_HARNESS_DUMP')
    if dump:   # debugging aid: keep each canonical result, named by its hash
        Path(dump).mkdir(parents=True, exist_ok=True)
        (Path(dump) / f'{whole}.json').write_text(json.dumps(fields, sort_keys=True, indent=1),
                                                  encoding='utf-8')
    return whole, digests


VIEW_LIMIT = 50_000   # a walk larger than this is recorded as truncated, never hangs


def graph_fingerprint(graph):
    """Walk a resolved graph through the public API classes only (resolved_graph/api.py).

    Every public property, and every public method that takes no arguments, defined
    on an API class is read, in name order. Views reached twice become numbered
    back-references, so shared and cyclic structure is recorded once.
    """
    import inspect
    from garns.resolved_graph import api
    canonical = Canonical()
    numbered = {}

    def members(cls):
        names = []
        for klass in cls.__mro__:
            if klass.__module__ != api.__name__:
                continue
            for name, attr in vars(klass).items():
                if name.startswith('_') or name in names:
                    continue
                if isinstance(attr, property):
                    names.append(name)
                elif inspect.isfunction(attr) and len(inspect.signature(attr).parameters) == 1:
                    names.append(name)
        return sorted(names)

    def view(value):
        if isinstance(value, (list, tuple)):
            return [view(item) for item in value]
        if isinstance(value, Mapping):
            return {'__dict__': [[canonical(k), view(v)]
                                 for k, v in sorted(value.items(), key=lambda kv: _blind(kv[0]))]}
        if not any(klass.__module__ == api.__name__ for klass in type(value).__mro__):
            return canonical(value)
        # The adapter builds a fresh view object on every access, so object identity
        # cannot recognize a view already walked. Declarations carry a stable,
        # hashable `identity`; other views are reached through them and form trees.
        key = ('object', id(value))
        if isinstance(value, api.Declaration):
            try:
                key = ('declaration', type(value).__name__, value.identity)
                hash(key)
            except Exception:
                key = ('object', id(value))
        if key in numbered:
            return {'__view__': numbered[key][0]}
        if len(numbered) >= VIEW_LIMIT:
            return {'__truncated__': VIEW_LIMIT}
        numbered[key] = (len(numbered), value)   # keep the view alive so its id stays unique
        fields = []
        for name in members(type(value)):
            try:
                attr = getattr(value, name)
                result = attr() if callable(attr) and not isinstance(
                    inspect.getattr_static(type(value), name, None), property) else attr
                fields.append([name, view(result)])
            except Exception as failure:  # an accessor that fails is part of the result
                fields.append([name, {'__raised__': f'{type(failure).__name__}: {str(failure)[:200]}'}])
        return {'__api__': [klass.__name__ for klass in type(value).__mro__
                            if klass.__module__ == api.__name__][0], 'fields': fields}

    walked = view(graph)
    digest = hashlib.sha256(json.dumps(walked, sort_keys=True).encode()).hexdigest()[:16]
    dump = os.environ.get('GARNS_HARNESS_DUMP')
    if dump:
        Path(dump).mkdir(parents=True, exist_ok=True)
        (Path(dump) / f'{digest}.json').write_text(json.dumps(walked, sort_keys=True, indent=1),
                                                   encoding='utf-8')
    return digest, {'graph': digest}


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
        self.pending = []
        self.harness_errors = []

    def harness_error(self, entry, error):
        """Keep a harness error in the recording; the recording then fails."""
        entry['harness_error'] = str(error)
        self.harness_errors.append(f"{entry['test']} call {entry['index']} "
                                   f"({entry['route']}): {error}")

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
            try:
                entry['hash'], entry['fields'] = fingerprint(result)
            except HarnessError as error:
                recorder.harness_error(entry, error)
                recorder.entries.append(entry)
                raise
            entry['diagnostics'] = readable_diagnostics(result)
            recorder.entries.append(entry)
            return result

        run.__wrapped__ = original
        return run

    def hook_function(self, route, original, select, measure, deferred=False):
        """Wrap a module-level entry point. `select` picks the result to fingerprint.

        Deferred entries are fingerprinted when the test finishes, so walking a lazy
        result cannot change what the test itself observes.
        """
        recorder = self

        def call(*args, **kwargs):
            index = recorder.index
            recorder.index += 1
            entry = {'test': recorder.test, 'index': index, 'route': route}
            try:
                result = original(*args, **kwargs)
            except BaseException as failure:
                entry['raised'] = f'{type(failure).__name__}: {str(failure)[:200]}'
                recorder.entries.append(entry)
                raise
            recorder.entries.append(entry)
            if deferred:
                recorder.pending.append((entry, select(result), measure))
            else:
                try:
                    entry['hash'], entry['fields'] = measure(select(result))
                except HarnessError as error:
                    recorder.harness_error(entry, error)
                    raise
                entry['diagnostics'] = readable_diagnostics(select(result))
            return result

        call.__wrapped__ = original
        return call

    def finish_test(self):
        for entry, value, measure in self.pending:
            try:
                entry['hash'], entry['fields'] = measure(value)
            except Exception as failure:
                entry['walk_raised'] = f'{type(failure).__name__}: {str(failure)[:200]}'
        self.pending.clear()


def _replace_function(module, name, replacement):
    """Install `replacement` wherever an already-imported garns module bound the original."""
    original = getattr(module, name)
    for loaded in list(sys.modules.values()):
        if (getattr(loaded, '__name__', '') or '').startswith('garns') and \
                getattr(loaded, name, None) is original:
            setattr(loaded, name, replacement)


def record(out_path, groups, pattern='test*.py'):
    sys.path[:0] = [str(ROOT), str(ROOT / 'tests'), str(ROOT / 'tools')]
    from garns.frontend.resolver import Resolver
    from garns.frontend.module_creation import ComponentCreationPass
    from garns.frontend import analysis
    from garns.resolved_graph import adapter
    import run_tests

    recorder = Recorder()
    Resolver.run = recorder.hook('promoted', Resolver.run)
    ComponentCreationPass.run = recorder.hook('candidate', ComponentCreationPass.run)
    _replace_function(analysis, 'analyze_resolved', recorder.hook_function(
        'analysis', analysis.analyze_resolved, lambda out: out[1], fingerprint))
    _replace_function(adapter, 'from_documents', recorder.hook_function(
        'graph', adapter.from_documents, lambda graph: graph, graph_fingerprint, deferred=True))

    class Result(unittest.TextTestResult):
        def startTest(self, test):
            recorder.test, recorder.index = test.id(), 0
            super().startTest(test)

        def stopTest(self, test):
            recorder.finish_test()
            super().stopTest(test)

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
    for test, trace in [*result.failures, *result.errors]:
        last = [line for line in trace.strip().splitlines() if line.strip()][-1]
        print(f'  {test.id()}: {last[:200]}')
    for error in recorder.harness_errors:
        print(f'  harness error: {error}')
    return 0 if result.wasSuccessful() and not recorder.harness_errors else 1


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
    added = []
    for test in sorted(set(base_header['outcomes']) | set(new_header['outcomes'])):
        before, after = base_header['outcomes'].get(test), new_header['outcomes'].get(test)
        if before is None and after in ('ok', 'skip'):
            added.append(test)   # a test written after the baseline; not a difference
        elif before != after:
            problems += 1
            print(f'OUTCOME {test}: {before} -> {after}')
    if added:
        print(f'{len(added)} test(s) added since the baseline (passing; not compared)')
    for label, entries in (('baseline', base), ('new', new)):
        for key in sorted(key for key, entry in entries.items() if entry.get('harness_error')):
            problems += 1
            print(f'HARNESS ERROR in {label} {key}: {entries[key]["harness_error"]}')
    missing = sorted(set(base) - set(new))
    added_tests = set(added)
    extra = sorted(key for key in set(new) - set(base) if key[0] not in added_tests)
    for key in missing[:limit]:
        print(f'MISSING call {key}')
    for key in extra[:limit]:
        print(f'EXTRA call {key}')
    problems += len(missing) + len(extra)
    shown = 0
    for key in sorted(set(base) & set(new)):
        a, b = base[key], new[key]
        if (a.get('hash') == b.get('hash') and a.get('raised') == b.get('raised')
                and a.get('walk_raised') == b.get('walk_raised')):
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


def record_corpus(out_path):
    """Run every public example application in-process through the recorded entry points.

    The corpus suite runs `python -m garns check` in subprocesses, which in-process hooks
    cannot see. This mode loads each application the same way and records the check
    report, the analyzer report for its `main.garns`, and its resolved graph.
    """
    sys.path[:0] = [str(ROOT), str(ROOT / 'tests'), str(ROOT / 'tools')]
    from garns.frontend.resolver import Resolver
    from garns.frontend.loader import load
    from garns.frontend import analysis
    from garns.resolved_graph import adapter

    recorder = Recorder()
    Resolver.run = recorder.hook('promoted', Resolver.run)
    _replace_function(analysis, 'analyze_resolved', recorder.hook_function(
        'analysis', analysis.analyze_resolved, lambda out: out[1], fingerprint))
    _replace_function(adapter, 'from_documents', recorder.hook_function(
        'graph', adapter.from_documents, lambda graph: graph, graph_fingerprint, deferred=True))
    corpus = ROOT / 'examples' / 'public-applications'
    manifest = json.loads((corpus / 'coverage.json').read_text(encoding='utf-8'))
    outcomes = {}
    for app in manifest['applications']:
        name = 'corpus.' + app['id']
        recorder.test, recorder.index = name, 0
        try:
            documents, errors = load([corpus / app['id']])
            if errors:
                raise RuntimeError(f'{len(errors)} load errors')
            Resolver(documents).run()
            entry = corpus / app['id'] / 'main.garns'
            if entry.is_file():
                documents, errors = load([entry])
                analysis.analyze_resolved(documents, entry)
                try:
                    adapter.from_documents(documents, entry)
                except Exception:
                    pass   # recorded as `raised` on the graph entry
            outcomes[name] = 'ok'
        except Exception as failure:
            outcomes[name] = f'ERROR {type(failure).__name__}: {failure}'
        recorder.finish_test()
    with open(out_path, 'w', encoding='utf-8') as out:
        out.write(json.dumps({'groups': ['corpus-apps'], 'tests': len(outcomes), 'outcomes': outcomes}) + '\n')
        for entry in recorder.entries:
            out.write(json.dumps(entry, sort_keys=True) + '\n')
    print(f'recorded {len(recorder.entries)} frontend calls from {len(outcomes)} applications '
          f'({sum(v != "ok" for v in outcomes.values())} errors) -> {out_path}')
    for error in recorder.harness_errors:
        print(f'  harness error: {error}')
    return 0 if all(v == 'ok' for v in outcomes.values()) and not recorder.harness_errors else 1


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    if not argv or argv[0] not in {'record', 'record-corpus', 'compare'}:
        print(__doc__)
        return 2
    if argv[0] == 'compare':
        return compare(argv[1], argv[2])
    if os.environ.get('PYTHONHASHSEED') != HASH_SEED:
        environment = dict(os.environ, PYTHONHASHSEED=HASH_SEED)
        return subprocess.call([sys.executable, *sys.argv], env=environment)
    if argv[0] == 'record-corpus':
        return record_corpus(argv[1])
    pattern = next((a.split('=', 1)[1] for a in argv if a.startswith('--pattern=')), 'test*.py')
    groups = [a for a in argv[2:] if not a.startswith('--')] or ['unit']
    return record(argv[1], groups, pattern)


if __name__ == '__main__':
    sys.exit(main())
