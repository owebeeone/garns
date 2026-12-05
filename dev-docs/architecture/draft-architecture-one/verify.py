"""Read-only structural verification of Draft Architecture One; not implementation acceptance."""
from pathlib import Path
import ast
import copy
import hashlib
import json
import re
from gyld.authoring import capture
from gyld.model import GyldError, encode_snapshot
from gyld.model import fingerprint

BASE = Path(__file__).resolve().parent

def rows(manifest, key):
    spec = manifest[key]
    folder = BASE / spec['directory']
    assert {p.name for p in folder.glob('*.json')} == {f'{n}.json' for n in range(1, spec['count'] + 1)}
    return [r for n in range(1, spec['count'] + 1)
            for r in json.loads((folder / f'{n}.json').read_text())]

def verify():
    manifest = json.loads((BASE / 'manifest.json').read_text())
    assert manifest['context']['lifecycle'] == 'draft'
    assert manifest['context']['approval'] == 'none'
    assert manifest['context']['implementation_authority'] == 'none'
    modules = rows(manifest, 'modules')
    texts = {}
    for item in modules:
        data = (BASE / item['path']).read_bytes()
        assert hashlib.sha256(data).hexdigest() == item['sha256'], item['path']
        assert fingerprint(data.decode()) == item['fingerprint'], item['path']
        texts[item['module']] = data.decode()
    records = rows(manifest, 'records')
    assert len({r['record'] for r in records}) == len(records)
    for r in records:
        parsed = {c.name: c for c in ast.parse(texts[r['module']]).body if isinstance(c, ast.ClassDef)}
        assert r['record'] in parsed, r['record']
        assert ast.unparse(parsed[r['record']].bases[0]) == r['kind']
    references = rows(manifest, 'reference_sources')
    for source in references:
        assert hashlib.sha256((BASE / source['path']).read_bytes()).hexdigest() == source['sha256']
    digest = hashlib.sha256(json.dumps(references, sort_keys=True, separators=(',', ':')).encode()).hexdigest()
    assert digest == manifest['reference_inventory_sha256']
    attrs = {'format': 'gyld.authoring.v1', 'source_pins': {r['module']: r['fingerprint'] for r in modules},
             'declarations': {r['id']: r['annotation'] for r in rows(manifest, 'annotations')}}
    def build(sources, annotations):
        return capture(sources, entry=manifest['entry'], root=manifest['root'],
                       lineage=manifest['lineage'], revision=manifest['revision'],
                       context=manifest['context'], annotations=annotations)
    snapshot = build(texts, attrs)
    encoded = encode_snapshot(snapshot)
    assert encoded == encode_snapshot(build(texts, attrs))
    assert hashlib.sha256(encoded).hexdigest() == manifest['snapshot_sha256']
    counts = manifest['counts']
    assert counts['domain_records'] == len(records)
    assert counts['occurrences'] == len(snapshot.data['occurrences'])
    assert counts['assertions'] == len(snapshot.data['assertions'])
    units = {}; contracts = set(); assessed = set()
    required = {'proposed_path', 'interface_purpose', 'conceptual_inputs', 'conceptual_outputs',
                'owns', 'lifecycle', 'forbidden_work', 'acceptance_meaning', 'complexity_contract', 'status'}
    def links(assign):
        value = assign.value.slice
        return [x.id for x in (value.elts if isinstance(value, ast.Tuple) else [value])]
    for r in records:
        cls = next(c for c in ast.parse(texts[r['module']]).body if isinstance(c, ast.ClassDef) and c.name == r['record'])
        assignments = {a.targets[0].id: a for a in cls.body if isinstance(a, ast.Assign)}
        if r['kind'] in {'SourceFile', 'AcceptanceCase'}:
            assert required <= assignments.keys(), r['record']
            assert 'inproposal' in assignments
            units[r['record']] = {'path': ast.literal_eval(assignments['proposed_path'].value),
                                  'deps': links(assignments['uses']) if 'uses' in assignments else [], 'kind': r['kind']}
            if 'assesses' in assignments:
                assessed.update(links(assignments['assesses']))
        if r['kind'] == 'BoundaryContract':
            assert {'preconditions', 'postconditions', 'prohibited', 'producer', 'consumer', 'requires'} <= assignments.keys()
            contracts.add(r['record'])
    assert len(units) == counts['proposed_files']
    assert len({u['path'] for u in units.values()}) == len(units)
    assert all(u['path'] != 'src/main.rs' for u in units.values()), 'No standalone Rust CLI required'
    rule_owners = {}; rule_tests = set()
    for r in records:
        cls = next(c for c in ast.parse(texts[r['module']]).body if isinstance(c, ast.ClassDef) and c.name == r['record'])
        assigns = {a.targets[0].id: a for a in cls.body if isinstance(a, ast.Assign)}
        if 'owns_rules' in assigns:
            for rule in links(assigns['owns_rules']):
                assert rule not in rule_owners, ('duplicate rule owner', rule)
                rule_owners[rule] = r['record']
        if 'tests_rules' in assigns:
            rule_tests.update(links(assigns['tests_rules']))
    expected_rules = {r['record'] for r in records if r['kind'] == 'RuleAllocation'}
    assert expected_rules == rule_owners.keys() and expected_rules <= rule_tests
    assert len(contracts) == counts['boundary_contracts']
    assert contracts <= assessed, contracts - assessed
    active = set(); done = set()
    def visit(name):
        assert name not in active, ('dependency cycle', name)
        if name in done:
            return
        active.add(name)
        for child in units[name]['deps']:
            assert child in units
            if units[name]['kind'] != 'AcceptanceCase':
                assert units[child]['kind'] != 'AcceptanceCase'
            if name != 'PythonBinding' and units[name]['kind'] != 'AcceptanceCase':
                assert child != 'PythonBinding', 'Rust core must not depend on the Python adapter'
            visit(child)
        active.remove(name); done.add(name)
    for name in units:
        visit(name)
    def rejected(sources, annotations):
        try:
            build(sources, annotations)
        except GyldError:
            return
        raise AssertionError('Invalid capture accepted')
    stale = dict(texts); stale[manifest['entry']] += '\n# changed\n'; rejected(stale, attrs)
    key = next(k for k, text in texts.items() if 'producer = Producer[' in text)
    wrong = dict(texts)
    wrong[key] = 'from draft_proposal import OwnerBrief\n' + re.sub(r'producer = Producer\[[^\]]+\]', 'producer = Producer[OwnerBrief]', wrong[key], count=1)
    changed = copy.deepcopy(attrs); changed['source_pins'][key] = fingerprint(wrong[key]); rejected(wrong, changed)
    assert all(len(p.read_text().splitlines()) <= 150 for p in BASE.rglob('*') if p.is_file() and p.suffix in {'.py', '.json'})
    print('PASS: typed capture, repeat encoding, pins, record index, file/interface completeness and draft authority')
    print('PASS: acyclic proposed dependencies; core independent of tests/Python implementation; every boundary linked to proposed acceptance cases')
    print('PASS: stale source and wrong boundary producer rejected; no file exceeds 150 lines')
    print(json.dumps(counts, sort_keys=True))

if __name__ == '__main__':
    verify()
