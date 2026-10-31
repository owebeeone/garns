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

With an events file (rejection capture, continuation Stage 1.2) each record also keeps
the `candidate_rejections` and `selection_trace` entries added during the call and the
opener of the innermost speculation, and each `SubstitutionContext.can_reject` decision
becomes one event. Tokens are named by stack position ('current', 'outer-1', ...) or
'inactive'. Every wrapper is restored after the run.

    python tools/template_parity.py capture PROGRAMS.json RECORDS.jsonl [EVENTS.jsonl]
    python tools/template_parity.py pilot OUT_DIR [SOURCE.garns ...]
    python tools/template_parity.py stats RECORDS.jsonl
    python tools/template_parity.py parts RECORDS.jsonl [BASELINE_RECORDS.jsonl]
    python tools/template_parity.py summarize EVENTS.jsonl SUMMARY.json
    python tools/template_parity.py compare-records BASE.jsonl NEW.jsonl [--unordered]
    python tools/template_parity.py compare-events BASE.jsonl NEW.jsonl
    python tools/template_parity.py prepare-contextual CAPTURE_DIR BATCH.json
    python tools/template_parity.py compare-contextual BATCH.json RESULTS.jsonl REPORT.json
"""
import collections
import json
import os
import sys
import time
import unittest
import weakref
from pathlib import Path, PurePath

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT), str(ROOT / 'tests'), str(ROOT / 'tools')]

from report_harness import _stable_text  # noqa: E402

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

# Permission events: frames that only relay a query or a speculation to the construct
# that owns it, and the constructs that open speculations, by Stage 1.4 part.
SUBSTITUTION = 'garns.frontend.substitution_context'
RELAYS = {('garns.frontend.resolver', 'Resolver.error'), ('garns.frontend.resolver', 'Resolver.attempt'),
          ('garns.frontend.creation_probe', 'ProbeSupport.fail')}
RELAY_MODULES = {'garns.values.evaluator', 'garns.frontend.conditions'}
OPENER_HELPERS = {('garns.frontend.concepts', 'probe_effects'),
                  ('garns.frontend.creation_probe', 'ProbeSupport.effects')}
OPENERS = {('garns.frontend.specialization', 'select'): 'select',
           ('garns.frontend.concepts', 'clauses'): 'requires',
           ('garns.frontend.concepts', 'evaluate.<locals>.supports'): 'supports',
           ('garns.resolved_graph.adapter', '_Concept.constant_value'): 'concept',
           ('garns.resolved_graph.adapter', '_expression_view'): 'concept'}
PROBES = {'requires', 'supports', 'concept'}
_MISSING = object()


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


def frame_key(frame):
    if frame is None:
        return None, None
    return frame.f_globals.get('__name__'), getattr(frame.f_code, 'co_qualname', frame.f_code.co_name)


def site_row(frame):
    return [*frame_key(frame), frame.f_lineno if frame is not None else None]


def token_label(token, tokens):
    """A token's position in the active token stack, independent of its raw number."""
    if token is None:
        return 'none'
    for depth, active in enumerate(reversed(tokens)):
        if active == token:
            return f'outer-{depth}' if depth else 'current'
    return 'inactive'


def dependence_row(value, tokens):
    if value is None or isinstance(value, bool):
        return value
    if isinstance(value, frozenset):
        return sorted(token_label(token, tokens) for token in value)
    return f'<{type(value).__name__}>'


def failure_row(error):
    """The type of the exception being handled at the call, with its code or kind."""
    if error is None:
        return None
    detail = getattr(error, 'code', None) or getattr(error, 'kind', None)
    detail = getattr(detail, 'name', detail)
    return [type(error).__name__, None if detail is None else str(detail)]


def candidate_row(frame):
    """The candidate an opening construct names in its locals, if any."""
    names = frame.f_locals
    for name in ('candidate', 'ref', 'owner'):
        value = names.get(name)
        uid = getattr(getattr(value, 'symbol', value), 'uid', None)
        if isinstance(uid, str):
            return [name, stable(uid)]
    return None


class Capture:
    def __init__(self, extended=False):
        self.sources = {}
        self.programs = {}
        self.records = []
        self.test = '<import>'
        self.touched = []          # one feature set per open outermost record
        self.extended = extended   # Stage 1.2: rejection logs, speculation openers, events
        self.open_records = []     # the open outermost records, innermost last
        self.events = []
        self.openers = weakref.WeakKeyDictionary()   # context -> open speculations
        self.contexts = weakref.WeakKeyDictionary()  # context -> 'resolver' or owner type
        self.faults = 0            # instrumentation errors, contained so semantics hold
        self.undo = []
        self.restored = None       # (attributes replaced, attributes not restored)
        self.active = False

    def touch(self, name):
        if self.touched:
            self.touched[-1].add(name)

    def patch(self, holder, name, replacement):
        self.undo.append((holder, name, getattr(holder, '__dict__', {}).get(name, _MISSING)))
        setattr(holder, name, replacement)

    def patch_function(self, module, name, replacement):
        """Install `replacement` wherever an already-imported garns module bound the original."""
        original = getattr(module, name)
        for loaded in list(sys.modules.values()):
            if (getattr(loaded, '__name__', '') or '').startswith('garns') and \
                    getattr(loaded, name, None) is original:
                self.patch(loaded, name, replacement)

    def uninstall(self):
        """Restore every replaced attribute, newest first, and count any left unrestored."""
        self.active = False
        originals = {(id(holder), name): (holder, name, raw) for holder, name, raw in reversed(self.undo)}
        while self.undo:
            holder, name, raw = self.undo.pop()
            if raw is _MISSING:
                delattr(holder, name)
            else:
                setattr(holder, name, raw)
        self.restored = len(originals), sum(getattr(holder, '__dict__', {}).get(name, _MISSING) is not raw
                                            for holder, name, raw in originals.values())

    def wrap_feature(self, name, original):
        capture = self

        def feature(*args, **kwargs):
            capture.touch(name)
            return original(*args, **kwargs)

        feature.__wrapped__ = original
        return feature

    def speculation(self, context):
        stack = self.openers.get(context) or []
        return {'opener': stack[-1]['row'] if stack else None, 'openers': [entry['short'] for entry in stack]}

    def wrap_resolve_type(self, original):
        capture = self

        def resolve_type(r, node, scope, env, purpose='type', *args, **kwargs):
            depth = getattr(r, '_parity_depth', 0)
            if depth or getattr(r, '_parity_program', None) is None or not capture.active:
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
            if capture.extended:
                logs = len(r.candidate_rejections), len(r.selection_trace)
                record.update(capture.speculation(r.substitution), _events=0)
            capture.touched.append(set())
            capture.open_records.append(record)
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
                capture.open_records.pop()
                record['touched'] = sorted(capture.touched.pop())
                record['diagnostics'] = [diagnostic_row(d) for d in r.diagnostics[before:]]
                if capture.extended:
                    # Log entries are dicts; each value is made stable like an identity.
                    record['candidate_rejections'] = [{k: stable(v) for k, v in e.items()}
                                                      for e in r.candidate_rejections[logs[0]:]]
                    record['selection_trace'] = [{k: stable(v) for k, v in e.items()} for e in r.selection_trace[logs[1]:]]
                    record['permission_events'] = record.pop('_events')
                record['_index'] = len(capture.records)
                capture.records.append(record)

        resolve_type.__wrapped__ = original
        return resolve_type

    def wrap_begin_effects(self, original):
        """Track the construct (and candidate) that opens each speculation until it rolls back."""
        capture = self

        def begin_effects(context, owner, *args, **kwargs):
            rollback = original(context, owner, *args, **kwargs)
            if not capture.active:
                return rollback
            try:
                frame = sys._getframe(1)
                while frame is not None and (frame_key(frame) in OPENER_HELPERS or
                                             frame.f_globals.get('__name__') == 'contextlib'):
                    frame = frame.f_back
                module, function = frame_key(frame)
                entry = {'row': [module, function, candidate_row(frame) if frame is not None else None],
                         'short': OPENERS.get((module, function)) or str(function).rsplit('.', 1)[-1]}
                if context not in capture.contexts:
                    capture.contexts[context] = 'resolver' if type(owner).__name__ == 'Resolver' else type(owner).__name__
                stack = capture.openers.setdefault(context, [])
                stack.append(entry)
            except Exception:
                capture.faults += 1
                return rollback

            def restore():
                try:
                    return rollback()
                finally:
                    for index in range(len(stack) - 1, -1, -1):
                        if stack[index] is entry:
                            del stack[index]
                            break

            restore.__wrapped__ = rollback
            return restore

        begin_effects.__wrapped__ = original
        return begin_effects

    def wrap_can_reject(self, original):
        """One event per permission decision; `reject` reaches the service through here."""
        capture = self

        def can_reject(context, *args, **kwargs):
            handled = sys.exc_info()[1]
            decision = original(context, *args, **kwargs)
            if capture.active:
                try:
                    capture.permission(context, args[0] if args else kwargs.get('dependent'),
                                       decision, handled, sys._getframe(1))
                except Exception:
                    capture.faults += 1
            return decision

        can_reject.__wrapped__ = original
        return can_reject

    def permission(self, context, dependent, decision, handled, frame):
        tokens = list(context.tokens)
        via = 'direct'
        if frame_key(frame) == (SUBSTITUTION, 'SubstitutionContext.reject'):
            via, frame = 'reject', frame.f_back
        origin = frame
        while origin is not None and (frame_key(origin) in RELAYS or
                                      origin.f_globals.get('__name__') in RELAY_MODULES):
            origin = origin.f_back
        code = None
        if via == 'reject' and frame_key(frame) in RELAYS:
            names = frame.f_locals
            code = names.get('code', names.get('kind'))
            code = None if code is None else str(getattr(code, 'name', code))
        kind, probe = self.contexts.get(context), frame
        while kind is None and probe is not None:   # e.g. a resolver still in its constructor
            if getattr(probe.f_locals.get('self'), 'substitution', None) is context:
                kind = self.contexts[context] = 'resolver'
            probe = probe.f_back
        stack = self.openers.get(context) or []
        record = self.open_records[-1] if self.open_records else None
        if record is not None:
            record['_events'] = record.get('_events', 0) + 1
        self.events.append({
            '_record': record, 'test': self.test, 'context': kind or 'other',
            'decision': decision, 'via': via, 'code': code, 'failure': failure_row(handled),
            'dependence': dependence_row(dependent, tokens),
            'frames': [[bool(flag), token_label(token, tokens)] for flag, token in context.frames],
            'current': 'current' if tokens else None, 'tokens': len(tokens),
            'speculating': context.speculating, 'site': site_row(frame), 'origin': site_row(origin),
            'opener': stack[-1]['row'] if stack else None, 'openers': [entry['short'] for entry in stack],
            'candidate': next((entry['row'][2] for entry in reversed(stack) if entry['row'][2]), None)})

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

        self.patch(garns_parser, 'tree_document', tree_document)
        self.patch(garns, 'tree_document', tree_document)
        for module in list(sys.modules.values()):
            for holder in (module, getattr(module, 'syntax', None)):
                if getattr(holder, 'tree_document', None) is original_tree_document:
                    self.patch(holder, 'tree_document', tree_document)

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
            if capture.extended and capture.active:
                capture.contexts[r.substitution] = 'resolver'

        self.patch(Resolver, '__init__', init)
        for module_name, names in FEATURES.items():
            module = importlib.import_module(module_name)
            for name in names:
                self.patch_function(module, name, self.wrap_feature(name, getattr(module, name)))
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
        self.patch_function(concepts, 'clauses', clauses)
        for name in RESOLVER_FEATURES:
            self.patch(Resolver, name, self.wrap_feature(name, getattr(Resolver, name)))
        self.patch_function(templates, 'resolve_type', self.wrap_resolve_type(templates.resolve_type))
        if self.extended:
            from garns.frontend.substitution_context import SubstitutionContext
            self.patch(SubstitutionContext, 'begin_effects',
                       self.wrap_begin_effects(SubstitutionContext.begin_effects))
            self.patch(SubstitutionContext, 'can_reject', self.wrap_can_reject(SubstitutionContext.can_reject))
        self.active = True
        assert resolver_module is not None

    def write(self, programs_path, records_path, events_path=None):
        programs = sorted(self.programs.values(), key=lambda p: p['index'])
        with open(programs_path, 'w', encoding='utf-8') as out:
            json.dump({'schema': 'garns.template-programs.v1', 'programs': programs}, out)
        with open(records_path, 'w', encoding='utf-8') as out:
            for record in self.records:
                out.write(json.dumps({k: v for k, v in record.items() if k[0] != '_'}, sort_keys=True) + '\n')
        if events_path is not None:
            with open(events_path, 'w', encoding='utf-8') as out:
                for event in self.events:
                    row = {k: v for k, v in event.items() if k[0] != '_'}
                    row['record'] = None if event['_record'] is None else event['_record'].get('_index')
                    out.write(json.dumps(row, sort_keys=True) + '\n')
        return programs


def capture(programs_path, records_path, events_path=None):
    import run_tests
    recorder = Capture(extended=events_path is not None)
    recorder.install()

    class Result(unittest.TextTestResult):
        def startTest(self, test):
            recorder.test = test.id()
            super().startTest(test)

    started = time.perf_counter()
    try:
        suite = run_tests.build_suite(['unit'])
        with open(os.devnull, 'w') as sink:
            result = unittest.TextTestRunner(stream=sink, resultclass=Result, verbosity=0).run(suite)
    finally:
        recorder.uninstall()
    elapsed = time.perf_counter() - started
    programs = recorder.write(programs_path, records_path, events_path)
    print(f'recorded {len(recorder.records)} outermost resolutions in {len(programs)} programs '
          f'from {result.testsRun} tests ({len(result.failures)} failures, {len(result.errors)} errors)')
    for test, _ in (result.failures + result.errors)[:10]:
        print(f'  not passed: {test.id()}')
    if recorder.extended:
        outside = sum(event['_record'] is None for event in recorder.events)
        print(f'recorded {len(recorder.events)} permission events ({outside} outside any record); '
              f'{recorder.faults} instrumentation faults')
    print(f'suite wall time {elapsed:.1f} s; {recorder.restored[0]} replaced attributes restored, '
          f'{recorder.restored[1]} not restored')
    return 0 if result.wasSuccessful() and not recorder.faults and not recorder.restored[1] else 1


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


# Stage 1.2 proof programs: existing-language sources, no variadic packs.
PILOTS = {
    'dependent-rejection': (
        'module Empty {} module F[module M] {public type Kind = Integer} '
        'specialize[module M, type X = M.Missing] module F[M] {public type Kind = Text} '
        'export create F[Empty] as x'),
    'independent-sibling': (
        'module Empty {} module F[module M] {} '
        'specialize[module M, type X = M.Missing, type U = Unknown] module F[M] {} '
        'export create F[Empty] as x'),
    'two-callers': (
        'module Missing {} module Present {} module Need[module X] requires supports(X.Key) {} '
        'module Forward[module M] {public type Result = Integer} '
        'specialize[module M] module Forward[M] requires supports(Need[M]) {public type Result = Text} '
        'module Literal[module M] {} specialize[module M] module Literal[M] requires supports(Need[Missing]) {} '
        'export create Forward[Missing] as a export create Literal[Present] as b'),
    'nested-boundary': (
        'module A {public type Key = Integer} module Empty {} module Broken[type T] {public type Item = T.Missing} '
        'module F[module M] {public type Kind = Integer} '
        'specialize[module M] module F[M] requires supports(M.Key) {public type Kind = Text} '
        'module G[type T] {} specialize[type T] module G[T] requires supports(Broken[T]) {} '
        'export create F[A] as accepted export create F[Empty] as rejected export create G[Integer] as masked'),
    # Supplementary: an existing-language form of review finding F1 (an unused dependent argument).
    'unused-argument': (
        'module Present {public type Key = Integer} module Selected[type X, type Y, module Ignore] {} '
        'specialize[type A, module Ignore] module Selected[A, A, Ignore] {} '
        'module Choose[module M] {public type Result = Integer} '
        'specialize[module M] module Choose[M] requires supports(Selected[Integer, Text, M].Key) '
        '{public type Result = Text} export create Choose[Present] as x'),
}


def pilot(out_dir, *sources):
    """Resolve each program with the extended capture installed and print its events."""
    from garns import parser as garns_parser
    programs = {Path(path).stem: Path(path).read_text(encoding='utf-8') for path in sources} or PILOTS
    recorder = Capture(extended=True)
    recorder.install()
    reports = {}
    try:
        from garns.frontend.resolver import Resolver
        parser = garns_parser.make_parser()
        for name, source in programs.items():
            recorder.test = 'pilot:' + name
            path = Path('/virtual') / (name + '.garns')
            documents = {path: garns_parser.tree_document(garns_parser.parse_text(source, parser), source, str(path))}
            reports[name] = Resolver(documents).run()
    finally:
        recorder.uninstall()
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    recorder.write(out / 'pilot-programs.json', out / 'pilot-records.jsonl', out / 'pilot-events.jsonl')
    for name, source in programs.items():
        def short(value):
            return json.dumps(stable(value)).replace(f'<virtual>/{name}.garns:', '')
        report, test = reports[name], 'pilot:' + name
        records = [r for r in recorder.records if r['test'] == test]
        events = [e for e in recorder.events if e['test'] == test]
        print(f'== {name}: {source}')
        print('   diagnostics: ' + ('; '.join(f'{d["code"]} {d["line"]}:{d["column"]} {d["message"]}'
                                          for d in report['diagnostics']) or 'none'))
        print('   selections (family, selected): ' + short([[t['family'], t['selected']] for t in report['selection_trace']]))
        print(f'   committed candidate rejections {len(report["candidate_rejections"])}; records {len(records)}, '
              f'speculative {sum(r["speculating"] for r in records)}, with new rejections '
              f'{sum(bool(r["candidate_rejections"]) for r in records)}, with new selections '
              f'{sum(bool(r["selection_trace"]) for r in records)}; events {len(events)}, '
              f'permitted {sum(e["decision"] for e in events)}')
        for number, e in enumerate(events):
            record = None if e['_record'] is None else e['_record'].get('_index')
            print(f'   [{number}] record {record} decision {e["decision"]} via {e["via"]} code {e["code"]} '
                  f'failure {short(e["failure"])} dependence {short(e["dependence"])} frames {short(e["frames"])} '
                  f'openers {">".join(e["openers"]) or "-"} candidate {short(e["candidate"])} '
                  f'site {e["site"][1]}:{e["site"][2]} origin {e["origin"][1]}:{e["origin"][2]}')
    print(f'{len(recorder.records)} records, {len(recorder.events)} events, {recorder.faults} instrumentation '
          f'faults; {recorder.restored[0]} replaced attributes restored, {recorder.restored[1]} not restored')
    return 1 if recorder.faults or recorder.restored[1] else 0


def _read_rows(path):
    with open(path, encoding='utf-8') as source:
        for line in source:
            yield json.loads(line)


def compare_records(base_path, new_path, unordered=False):
    """Compare every field the base records have, row by row or (--unordered) as multisets per test."""
    base, new = list(_read_rows(base_path)), list(_read_rows(new_path))
    fields = sorted({key for row in base for key in row})
    print(f'{len(base)} base and {len(new)} new records; fields compared: {", ".join(fields)}')
    if unordered:
        groups = collections.defaultdict(collections.Counter)
        for sign, rows in ((1, base), (-1, new)):
            for row in rows:
                groups[row.get('test')][json.dumps([row.get(key, '<absent>') for key in fields])] += sign
        differing = sorted(test for test, counts in groups.items() if any(counts.values()))
        print(f'tests whose record multisets differ: {len(differing)} of {len(groups)}')
        for test in differing[:5]:
            print(f'  {test}')
        return 1 if differing else 0
    fields_differing, rows_differing = collections.Counter(), []
    for index in range(max(len(base), len(new))):
        if index >= len(base) or index >= len(new):
            changed = ['<row missing>']
        else:
            changed = [key for key in fields if base[index].get(key, _MISSING) != new[index].get(key, _MISSING)]
        if changed:
            rows_differing.append(index)
            fields_differing.update(changed)
    print(f'rows differing: {len(rows_differing)}; by field: {dict(fields_differing)}; first: {rows_differing[:5]}')
    return 1 if rows_differing else 0


def compare_events(base_path, new_path):
    """Compare permission events per enclosing record (or per test outside records), in order."""
    def grouped(path):
        groups = collections.defaultdict(list)
        for row in _read_rows(path):
            key = ('record', row['record']) if row['record'] is not None else ('outside', row['test'])
            groups[key].append(row)
        return groups

    base, new = grouped(base_path), grouped(new_path)
    total = sum(map(len, base.values())), sum(map(len, new.values()))
    differing, fields, examples = 0, collections.Counter(), []
    for key in sorted(set(base) | set(new), key=json.dumps):
        left, right = base.get(key, []), new.get(key, [])
        problems = []
        if len(left) != len(right):
            problems.append(f'{len(left)} base rows, {len(right)} new rows')
            fields['<row count>'] += 1
        for number, (a, b) in enumerate(zip(left, right)):
            changed = sorted(k for k in set(a) | set(b) if a.get(k, _MISSING) != b.get(k, _MISSING))
            if changed:
                problems.append(f'row {number}: {", ".join(changed)}')
                fields.update(changed)
        if problems:
            differing += 1
            if len(examples) < 5:
                examples.append(f'  {key[0]} {key[1]}: ' + '; '.join(problems[:3]))
    print(f'{total[0]} base and {total[1]} new events in {len(base)} and {len(new)} groups; '
          f'{differing} groups differ; by field: {dict(fields)}')
    print('\n'.join(examples))
    return 1 if differing else 0


def parts(records_path, baseline_path=None):
    """Stage 1.4: the contextual Phase 3 population in four parts, with denominators."""
    stats(records_path)

    def census(path, classify=True):
        tally, part, select, probes = (collections.Counter() for _ in range(4))
        for r in _read_rows(path):
            within = set(r['touched']) <= _PHASE3
            free = not r['env'] and not r['frames'] and not r['speculating']
            tally.update({'all': 1, 'phase3': within, 'context-free': free, 'context-free phase3': free and within})
            if free or not within:
                continue
            tally['contextual phase3'] += 1
            if not classify:
                continue
            if r['speculating']:
                if 'opener' not in r:
                    raise SystemExit(f'{path} has no speculation openers; parts needs an extended capture')
                kind = OPENERS.get(tuple(r['opener'][:2]), 'other') if r['opener'] else 'unopened'
                name = 'selection' if kind == 'select' else 'probe' if kind in PROBES else 'other speculation'
                if name == 'probe':
                    probes[kind] += 1
            else:
                name = 'bindings' if r['env'] else 'frames only'
            part[name] += 1
            select[name] += bool({'select', 'match_family'} & set(r['touched']))
        return tally, part, select, probes

    tally, part, select, probes = census(records_path)
    labels = [('selection', '1. speculative, innermost speculation opened by specialization selection'),
              ('probe', '2. speculative, innermost speculation opened by a requires, supports or concept probe'),
              ('other speculation', '   speculative, any other or no opener (reconciliation only)'),
              ('bindings', '3. not speculative, with bindings'),
              ('frames only', '4. not speculative, active frames only')]
    denominator = tally['contextual phase3']
    print(f'contextual Phase 3 records (bindings, frames or speculation; touched within Phase 3): {denominator}')
    for key, label in labels:
        print(f'  {label}: {part[key]} of {denominator}; touching select or match_family: {select[key]} of {part[key]}')
    print(f'  part 2 by opener: {dict(sorted(probes.items()))}')
    print(f'  parts sum to {sum(part.values())} (expected {denominator})')
    reference = census(baseline_path, classify=False)[0] if baseline_path else {}
    print('reconciliation (R2 baseline, imported records if given, this capture):')
    for key, documented in (('all', 28460), ('phase3', 25381), ('context-free', 1745),
                            ('context-free phase3', 1701), ('contextual phase3', 23680)):
        print(f'  {key}: {documented}, {reference.get(key, "-")}, {tally[key]}')
    return 0 if sum(part.values()) == denominator else 1


def summarize(events_path, summary_path):
    """Permission decisions by route, construct, boundary, decision and failure type."""
    rows, detail = collections.defaultdict(collections.Counter), collections.Counter()
    for e in _read_rows(events_path):
        modules = (e['site'][0] or '', e['origin'][0] or '')
        route = ('promoted' if e['context'] == 'resolver' else 'creation' if e['context'] != 'other' or
                 any(module.startswith('garns.frontend.creation') for module in modules) else 'direct')
        frames = e['frames']
        boundary = 'none' if not frames else 'interface' if frames[-1][0] else 'body'
        construct = f'{e["origin"][0]}:{e["origin"][1]}'
        failure = e['failure'][0] if e['failure'] else '-'
        cause = e['code'] or ('/'.join(filter(None, e['failure'])) if e['failure'] else '-')
        rows[(route, construct, boundary, e['decision'], failure)][cause] += 1
        detail[(route, construct, e['site'][1], boundary, frames[-1][1] if frames else '-', e['decision'],
                '/'.join(filter(None, e['failure'] or [])) or '-', e['code'] or '-', e['record'] is None)] += 1
    ordered = sorted(rows.items(), key=lambda item: (item[0][0], -sum(item[1].values()), str(item[0])))
    summary = {'schema': 'garns.permission-summary.v1',
               'totals': {f'{route} {decision}': count for (route, decision), count in sorted(collections.Counter(
                   (key[0], key[3]) for key, causes in rows.items() for _ in range(sum(causes.values()))).items())},
               'rows': [dict(route=r, construct=c, boundary=b, decision=d, failure=f, count=sum(n.values()),
                             causes=dict(n.most_common())) for (r, c, b, d, f), n in ordered],
               'detail': [dict(route=r, construct=c, site=s, boundary=b, frame_token=t, decision=d, failure=f,
                               code=k, outside_records=o, count=n)
                          for (r, c, s, b, t, d, f, k, o), n in sorted(detail.items(), key=str)]}
    with open(summary_path, 'w', encoding='utf-8') as out:
        json.dump(summary, out, indent=1, sort_keys=True)
        out.write('\n')
    print('events by route and decision: ' + ', '.join(f'{k} {v}' for k, v in summary['totals'].items()))
    print(f'{"count":>6} {"route":9} {"decision":8} {"boundary":9} {"failure":19} construct: causes (code or failure detail)')
    for row in summary['rows']:
        construct = row['construct'].replace('garns.frontend.', '').replace('garns.', '')
        causes = ', '.join(f'{k} {v}' for k, v in list(row['causes'].items())[:3])
        print(f'{row["count"]:>6} {row["route"]:9} {str(row["decision"]):8} {row["boundary"]:9} {row["failure"]:19} '
              f'{construct}: {causes}')
    return 0


def main(argv=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    os.environ.setdefault('PYTHONHASHSEED', '0')
    if argv[:1] in (['capture'], ['pilot']) and sys.flags.hash_randomization:
        # Set iteration in the reference follows the hash seed; pin it so recordings repeat.
        import subprocess
        return subprocess.call([sys.executable, *(['-B'] if sys.dont_write_bytecode else []), __file__, *argv])
    if argv[:1] == ['capture'] and len(argv) in (3, 4):
        return capture(*argv[1:])
    if argv[:1] == ['pilot'] and len(argv) >= 2:
        return pilot(*argv[1:])
    if argv[:1] == ['stats'] and len(argv) == 2:
        return stats(argv[1])
    if argv[:1] == ['parts'] and len(argv) in (2, 3):
        return parts(*argv[1:])
    if argv[:1] == ['summarize'] and len(argv) == 3:
        return summarize(*argv[1:])
    if argv[:1] == ['compare-records'] and len(argv) in (3, 4) and argv[3:] in ([], ['--unordered']):
        return compare_records(argv[1], argv[2], unordered=argv[3:] == ['--unordered'])
    if argv[:1] == ['compare-events'] and len(argv) == 3:
        return compare_events(*argv[1:])
    if argv[:1] in (['prepare-contextual'], ['compare-contextual']):
        import template_contextual
        return template_contextual.main([argv[0].removesuffix('-contextual'), *argv[1:]])
    if argv[:1] == ['prepare-plain'] and len(argv) == 4:
        return prepare_plain(*argv[1:])
    if argv[:1] == ['compare-plain'] and len(argv) == 4:
        return compare_plain(*argv[1:])
    print(__doc__)
    return 2


if __name__ == '__main__':
    sys.exit(main())
