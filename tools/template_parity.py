#!/usr/bin/env python3
"""Reference-resolution parity for the Rust resolver (Rust resolver plan, Phase 3 on).

Template resolution in the Python reference is entangled with concepts, composition
and constant evaluation, and the entry points only switch in Phase 6. To measure the
Rust resolver before then, this tool records every *outermost* type or reference
resolution (`templates.resolve_type`) the reference performs while the unit suite
runs:

- where: the program, the file, the exact syntax node (rule and offsets), the purpose,
  and the scope (its owner and role);
- the context: the bindings in effect, the active instance frames, and whether the
  call was speculative;
- the outcome: the canonical identity of the result (`Ref.identity`, with paths made
  stable), or the diagnostic that stopped it, plus every diagnostic added during the
  call;
- what it touched: which parts of the reference ran (application, specialization
  selection, family matching, concepts, composition, constants, members, ...).

The Rust resolver answers the same queries; comparison is reported per feature set,
so each phase can claim the records that only touch what it implements.

    python tools/template_parity.py capture PROGRAMS.json RECORDS.jsonl
    python tools/template_parity.py stats RECORDS.jsonl
"""
import collections
import json
import os
import sys
import unittest
from pathlib import Path, PurePath

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT), str(ROOT / 'tests'), str(ROOT / 'tools')]

from report_harness import _replace_function, _stable_text  # noqa: E402

# Parts of the reference whose use a record notes, by module and function name.
FEATURES = {
    'garns.frontend.templates': ['apply', 'canonical', 'formal_argument', 'is_template_family', 'compatible'],
    'garns.frontend.specialization': ['select', 'match_family'],
    'garns.frontend.concepts': ['application_value'],
    'garns.frontend.composition': ['create', 'alias', 'project', 'selected'],
    'garns.frontend.constant_values': ['resolve_constant'],
    'garns.frontend.semantics': ['expression'],
}
RESOLVER_FEATURES = ['members', 'member', 'deferred', 'value_type']

# Features each phase implements, cumulatively. A record belongs to the first phase
# whose set covers everything it touched.
_PHASE3 = {'apply', 'formal_argument', 'is_template_family', 'members', 'member', 'canonical',
           'alias', 'select', 'match_family', 'deferred', 'value_type'}
_PHASE4 = _PHASE3 | {'resolve_constant', 'clauses', 'application_value', 'compatible'}
_PHASE5 = _PHASE4 | {'create', 'project', 'selected', 'expression'}
PHASES = [('Phase 3 (templates)', _PHASE3), ('Phase 4 (+ constants, concepts)', _PHASE4),
          ('Phase 5 (+ composition)', _PHASE5)]


def stable(value):
    """A JSON form of an identity tuple, with stable paths and no back-references."""
    if isinstance(value, str):
        return _stable_text(value).replace('\\', '/')
    if isinstance(value, PurePath):
        return _stable_text(str(value)).replace('\\', '/')
    if isinstance(value, (tuple, list)):
        return [stable(item) for item in value]
    if isinstance(value, (frozenset, set)):
        return sorted((stable(item) for item in value), key=json.dumps)
    if value is None or isinstance(value, (bool, int, float)):
        return value
    return f'<{type(value).__name__}>'


def scope_key(r, scope):
    """The scope a resolution ran in: its owner and its role for that owner."""
    owner = scope.owner
    if owner is None:
        for path, root in r.files.items():
            if root is scope:
                return ['file', stable(path)]
        return ['builtins' if scope is r.builtins else 'other', None]
    if scope is owner.members:
        return ['members', stable(owner.uid)]
    for index, formal in enumerate(owner.formals):
        if scope is formal.constraint_scope:
            return ['prefix', stable(owner.uid), index]
    return ['owned', stable(owner.uid)]


def diagnostic_row(d):
    return [d.code, d.message, stable(d.file), d.line, d.column]


class Capture:
    def __init__(self):
        self.sources = {}
        self.programs = {}
        self.records = []
        self.test = '<import>'
        self.touched = []          # one feature set per open outermost record

    def touch(self, name):
        if self.touched:
            self.touched[-1].add(name)

    def wrap_feature(self, name, original):
        capture = self

        def feature(*args, **kwargs):
            capture.touch(name)
            return original(*args, **kwargs)

        feature.__wrapped__ = original
        return feature

    def wrap_resolve_type(self, original):
        capture = self

        def resolve_type(r, node, scope, env, purpose='type', *args, **kwargs):
            depth = getattr(r, '_parity_depth', 0)
            if depth or getattr(r, '_parity_program', None) is None:
                r._parity_depth = depth + 1
                try:
                    return original(r, node, scope, env, purpose, *args, **kwargs)
                finally:
                    r._parity_depth = depth
            span = node.get('span', {}) if isinstance(node, dict) else {}
            record = {
                'test': capture.test, 'program': r._parity_program,
                'file': stable(r.scope_file(scope)),
                'node': [node.get('node') if isinstance(node, dict) else None, span.get('start'), span.get('end')],
                'purpose': purpose, 'scope': scope_key(r, scope),
                'env': sorted([stable(key), stable(value.identity())] for key, value in env.items()),
                'frames': [stable(frame.identity()) for frame in r.active_refs],
                'speculating': bool(getattr(r.substitution, 'speculating', False)),
            }
            before = len(r.diagnostics)
            capture.touched.append(set())
            r._parity_depth = 1
            try:
                result = original(r, node, scope, env, purpose, *args, **kwargs)
                record['result'] = stable(result.identity()) if result is not None else None
                return result
            except BaseException as failure:
                record['raised'] = type(failure).__name__
                raise
            finally:
                r._parity_depth = 0
                record['touched'] = sorted(capture.touched.pop())
                record['diagnostics'] = [diagnostic_row(d) for d in r.diagnostics[before:]]
                capture.records.append(record)

        resolve_type.__wrapped__ = original
        return resolve_type

    def install(self):
        import importlib
        from garns import parser as garns_parser
        import garns
        from garns.frontend import resolver as resolver_module, templates
        from garns.frontend.resolver import Resolver

        original_tree_document = garns_parser.tree_document

        def tree_document(tree, source, path, *args, **kwargs):
            document = original_tree_document(tree, source, path, *args, **kwargs)
            self.sources[document.get('source_sha256')] = source
            return document

        garns_parser.tree_document = tree_document
        garns.tree_document = tree_document
        for module in list(sys.modules.values()):
            for holder in (module, getattr(module, 'syntax', None)):
                if getattr(holder, 'tree_document', None) is original_tree_document:
                    holder.tree_document = tree_document

        original_init = Resolver.__init__
        capture = self

        def init(r, documents, *args, **kwargs):
            files = sorted((str(Path(path)), document.get('source_sha256')) for path, document in documents.items())
            key = json.dumps(files)
            if key not in capture.programs and all(sha in capture.sources for _, sha in files):
                capture.programs[key] = {'index': len(capture.programs),
                                         'files': [{'path': path, 'source': capture.sources[sha]} for path, sha in files]}
            original_init(r, documents, *args, **kwargs)
            program = capture.programs.get(key)
            r._parity_program = program['index'] if program else None

        Resolver.__init__ = init
        for module_name, names in FEATURES.items():
            module = importlib.import_module(module_name)
            for name in names:
                _replace_function(module, name, self.wrap_feature(name, getattr(module, name)))
        # `clauses` returns at once for a declaration without clauses: only a call that
        # has clauses to evaluate counts as using concepts.
        from garns.frontend import concepts
        from garns.frontend.conditions import FAMILY, LOCAL
        from garns.frontend.model import children
        original_clauses = concepts.clauses

        def clauses(r, ref, scope, node, *, family=False, publish=False):
            if children(ref.symbol.node, FAMILY if family else LOCAL):
                capture.touch('clauses')
            return original_clauses(r, ref, scope, node, family=family, publish=publish)

        clauses.__wrapped__ = original_clauses
        _replace_function(concepts, 'clauses', clauses)
        for name in RESOLVER_FEATURES:
            setattr(Resolver, name, self.wrap_feature(name, getattr(Resolver, name)))
        _replace_function(templates, 'resolve_type', self.wrap_resolve_type(templates.resolve_type))
        assert resolver_module is not None


def capture(programs_path, records_path):
    import run_tests
    recorder = Capture()
    recorder.install()

    class Result(unittest.TextTestResult):
        def startTest(self, test):
            recorder.test = test.id()
            super().startTest(test)

    suite = run_tests.build_suite(['unit'])
    with open(os.devnull, 'w') as sink:
        result = unittest.TextTestRunner(stream=sink, resultclass=Result, verbosity=0).run(suite)
    programs = sorted(recorder.programs.values(), key=lambda p: p['index'])
    with open(programs_path, 'w', encoding='utf-8') as out:
        json.dump({'schema': 'garns.template-programs.v1', 'programs': programs}, out)
    with open(records_path, 'w', encoding='utf-8') as out:
        for record in recorder.records:
            out.write(json.dumps(record, sort_keys=True) + '\n')
    print(f'recorded {len(recorder.records)} outermost resolutions in {len(programs)} programs '
          f'from {result.testsRun} tests ({len(result.failures)} failures, {len(result.errors)} errors)')
    return 0 if result.wasSuccessful() else 1


def stats(records_path):
    records = [json.loads(line) for line in open(records_path, encoding='utf-8')]
    print(f'{len(records)} records')
    plain = [r for r in records if not r['env'] and not r['frames'] and not r['speculating']]
    print(f'  with bindings: {sum(bool(r["env"]) for r in records)}; with frames: {sum(bool(r["frames"]) for r in records)}; '
          f'speculative: {sum(r["speculating"] for r in records)}')
    print(f'  context-free (no bindings, frames or speculation): {len(plain)}')
    print(f'  raised: {sum("raised" in r for r in records)}; with new diagnostics: {sum(bool(r["diagnostics"]) for r in records)}')
    distinct = {json.dumps([r['program'], r['node'], r['scope'], r['env'], r['purpose']]) for r in records}
    print(f'  distinct queries: {len(distinct)}')
    purposes = collections.Counter(r['purpose'] for r in records)
    print('  purposes:', ', '.join(f'{k} {v}' for k, v in purposes.most_common()))
    features = collections.Counter(feature for r in records for feature in r['touched'])
    print('  feature use:', ', '.join(f'{k} {v}' for k, v in features.most_common()))
    for phase, allowed in PHASES:
        within = sum(set(r['touched']) <= allowed for r in records)
        print(f'  within {phase}: {within} ({within / max(len(records), 1):.0%})')
    sets = collections.Counter(' '.join(r['touched']) or '(none)' for r in plain)
    print('  context-free feature sets (top 15):')
    for key, count in sets.most_common(15):
        print(f'    {count:6}  {key}')
    return 0


def prepare_plain(programs_path, records_path, out_path):
    """Prepare every context-free Phase 3 query, including its expected failure.

    Contextual replay needs instance/probe reconstruction and is a later addition;
    the denominator here is stated explicitly, never presented as full parity.
    """
    programs = json.load(open(programs_path, encoding='utf-8'))['programs']
    grouped = collections.defaultdict(list)
    total = plain = 0
    with open(records_path, encoding='utf-8') as source:
        for index, line in enumerate(source):
            record = json.loads(line)
            total += 1
            if record['env'] or record['frames'] or record['speculating']:
                continue
            plain += 1
            if not set(record['touched']) <= _PHASE3:
                continue
            grouped[record['program']].append(dict(
                index=index, file=record['file'], node=record['node'], scope=record['scope'],
                purpose=record['purpose'], test=record['test'], touched=record['touched'],
                expected={key: record[key] for key in ('result', 'raised', 'diagnostics') if key in record}))
    prepared = []
    for program in programs:
        queries = grouped.get(program['index'])
        if not queries:
            continue
        files = [dict(path=str(Path(file['path']).resolve()),
                      stable=stable(Path(file['path']).resolve()), source=file['source'])
                 for file in program['files']]
        prepared.append(dict(files=files, queries=queries))
    with open(out_path, 'w', encoding='utf-8') as target:
        json.dump(dict(schema='garns.template-plain.v1', programs=prepared), target)
    count = sum(len(program['queries']) for program in prepared)
    print(f'prepared {count} context-free Phase 3 queries in {len(prepared)} programs; '
          f'{plain} context-free and {total} total captured queries')
    return 0


def compare_plain(batch_path, results_path, differences_path):
    batch = json.load(open(batch_path, encoding='utf-8'))
    queries = {query['index']: query for program in batch['programs'] for query in program['queries']}
    setup = []
    actual = {}
    with open(results_path, encoding='utf-8-sig') as source:
        for row in map(json.loads, source):
            if 'setup' in row:
                setup.append(row)
            else:
                if row['index'] in actual:
                    raise ValueError(f'duplicate query outcome {row["index"]}')
                actual[row['index']] = {key: value for key, value in row.items() if key != 'index'}
    differences, kinds = [], collections.Counter()
    for index in sorted(set(queries) | set(actual)):
        query = queries.get(index, {})
        expected = query.get('expected')
        result = actual.get(index)
        if expected == result:
            continue
        row = dict(index=index, test=query.get('test'), touched=query.get('touched'),
                   expected=expected, actual=result)
        differences.append(row)
        kinds['unavailable' if result and 'unavailable' in result else
              'diagnostics' if (result or {}).get('diagnostics') != (expected or {}).get('diagnostics') else
              'identity/outcome'] += 1
    with open(differences_path, 'w', encoding='utf-8') as target:
        for row in differences:
            target.write(json.dumps(row, sort_keys=True) + '\n')
    for row in differences[:10]:
        print(f'query {row["index"]}: {row["test"]}')
    matched = sum(query['expected'] == actual.get(index) for index, query in queries.items())
    extra = len(set(actual) - set(queries))
    print(f'{len(queries)} queries compared; {matched} match, '
          f'{len(differences)} differ ({dict(kinds)})')
    if extra:
        print(f'{extra} unexpected query outcomes are included in the differences')
    print(f'differences -> {differences_path}')
    print(f'{len(setup)} programs have separately retained setup diagnostics; '
          'this comparison covers per-query outcomes, not global-report parity')
    return 1 if differences else 0


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    os.environ.setdefault('PYTHONHASHSEED', '0')
    if argv[:1] == ['capture'] and len(argv) == 3:
        return capture(argv[1], argv[2])
    if argv[:1] == ['stats'] and len(argv) == 2:
        return stats(argv[1])
    if argv[:1] == ['prepare-plain'] and len(argv) == 4:
        return prepare_plain(*argv[1:])
    if argv[:1] == ['compare-plain'] and len(argv) == 4:
        return compare_plain(*argv[1:])
    print(__doc__)
    return 2


if __name__ == '__main__':
    sys.exit(main())
