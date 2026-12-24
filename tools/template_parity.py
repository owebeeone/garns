"""Analyze saved template traces. Historical capture and pilot commands
remain available at the pre-retirement revision documented in README.md.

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
import sys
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
