"""Read-only checks for proposal revision one. Requires Gyld and the cited Git objects."""
import argparse
from collections import Counter
from graphlib import TopologicalSorter
from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess

from gyld.authoring import capture
from gyld.model import GyldError, encode_snapshot

BASE = Path(__file__).resolve().parent
MEMBER = BASE.parents[3]
ROOT = MEMBER.parent
ANNOTATIONS = '4b1cf3e9c71b70eb0042ac46bac3a992bf904c08683867fdc66010476ddf85a0'
EVIDENCE = '5aaa89eb33184006af35c804ba5c12ba4eda215a79e370f9e3ba10c1360c88a8'
SNAPSHOT = '46b8e9a2838478ced68105974b58240d5d2dc3fb39c0e3241d4a18cd374154cc'


def require(condition, message):
    if not condition:
        raise ValueError(message)


def pinned(data, digest, name):
    require(sha256(data).hexdigest() == digest, f'Changed input {name}')
    return data


def compile_plan():
    attrs = json.loads(pinned((BASE / 'annotations.json').read_bytes(), ANNOTATIONS, 'annotations'))
    sources = {'execution_concepts': (BASE / 'concepts.py').read_text()}
    for path in BASE.glob('*.gyld.py'):
        name = path.name.split('.')[0]
        sources['execution_' + ('root' if name == 'execution' else name)] = path.read_text()

    def build(inputs):
        return capture(inputs, entry='execution_root', root='ResolverExecution',
                       lineage='garns-resolver-execution', revision='1', annotations=attrs,
                       context={'semantics': 'GY-IC@0.2', 'status': 'proposal',
                                'implementation_authority': 'none'})

    snapshot = build(sources)
    raw = pinned(encode_snapshot(snapshot), SNAPSHOT, 'compiled proposal')
    require(raw == encode_snapshot(build(sources)), 'Unstable capture')
    try:
        build(dict(sources, execution_root=sources['execution_root'] + '\n# changed\n'))
    except GyldError as error:
        require(error.code == 'SOURCE_PIN_MISMATCH', str(error))
    else:
        raise ValueError('Stale source accepted')
    return snapshot.data


def evidence(records):
    data = json.loads(pinned((BASE / 'evidence.json').read_bytes(), EVIDENCE, 'evidence'))
    ids = [key for row in records.values() for key in row.get('pins', '').split()]
    require(Counter(ids) == Counter(data['files'].keys()), 'Missing or duplicate evidence IDs')
    texts = {}
    for key, file in data['files'].items():
        repo = ROOT if file['from'] in {'root', 'lane', 'reviewed'} else MEMBER
        rev = data['refs'][file['from']]
        raw = subprocess.check_output(['git', '--no-lazy-fetch', 'show', rev + ':' + file['path']], cwd=repo)
        texts[key] = pinned(raw, file['sha256'], key).decode()
    zero = records['PhaseZero']
    for key, ref, stage in [('reviewed_lock', 'reviewed', 'reviewed'), ('lock', 'lane', 'delivery')]:
        require(zero[stage + '_root'] == data['refs'][ref], key)
        require('commit: ' + zero[stage + '_member'] in texts[key], key)
    require(zero['delivery_member'] == data['refs']['exit'], 'Unexpected delivery member')
    require(records['Design']['identity'] == data['files']['design']['sha256'], 'Design drift')
    return texts['design'], len(ids)


def check_schedule(records, links, design, show):
    jobs = {key: row for key, row in records.items() if 'steps' in row}
    require(all(row.get(k) for row in jobs.values() for k in ('owner', 'output', 'accept')), 'Incomplete handoff')
    graph = {name: set() for name in jobs}
    for source, targets in links:
        graph[source].update(targets)
    require({name for name in graph if not graph[name]} == {'Mandate'}, 'Unexpected start')
    used = set().union(*graph.values())
    require(set(graph) - used == {'Retirement'}, 'Unconnected handoff')
    plan = design.split('### Phase 1: design closure')[1].split('## 5. Fallback')[0]
    expected = re.findall(r'^\| ([1-6]\.\d+[a-z]?) ', plan, re.M)
    assigned = [step for row in jobs.values() for step in row['steps'].split() if step[0].isdigit()]
    require(len(expected) == len(set(expected)) == 47 and Counter(expected) == Counter(assigned),
            'Missing or duplicate assignment')
    TopologicalSorter(graph).prepare()
    positions = {name: i for i, name in enumerate(jobs)}
    for name, deps in graph.items():
        require(all(positions[dep] < positions[name] for dep in deps), f'Out of order: {name}')
    if show:
        print('Proposal only. Dependencies indicate handoffs, not permission to start.')
        for name in jobs:
            row = jobs[name]
            print(f"{name}  [{row['steps']}]  {row['owner']}  <- {', '.join(sorted(graph[name])) or 'owner decision'}")
    return len(jobs), len(expected)


def performance_schedule(records, show):
    """Apply the later owner ruling separately from the frozen proposal."""
    attrs = json.loads((BASE / 'annotations.json').read_text())
    sources = {'execution_concepts': (BASE / 'concepts.py').read_text(),
               'execution_baseline': (BASE / 'baseline.gyld.py').read_text(),
               'performance': (BASE / 'rulings/performance.gyld.py').read_text()}
    attrs['source_pins'] = {k: v for k, v in attrs['source_pins'].items() if k in sources}
    attrs['declarations'] = {k: v for k, v in attrs['declarations'].items() if k.split(':')[0] in sources}
    attrs['source_pins']['performance'] = '45638b5781faf93d52542e8ad01ad2d34ef7eac1b49d79f0c12857a03ff424bb'
    for label in ('PerformanceDirection', 'Deferral', 'FinalPerformance', 'PerformanceSchedule'):
        key = 'performance:' + label
        attrs['declarations'][key] = {'key': key}

    def build():
        return capture(sources, entry='performance', root='PerformanceSchedule',
                       lineage='garns-performance-schedule', revision='1', annotations=attrs,
                       context={'semantics': 'GY-IC@0.2', 'implementation_authority': 'none'})

    snapshot = build()
    require(encode_snapshot(snapshot) == encode_snapshot(build()), 'Unstable schedule ruling')
    rows = {d['label']: d['source']['authoring']['properties']
            for d in snapshot.data['catalogue']['definitions'].values()}
    final = rows['FinalPerformance']
    require(final['after'] == 'Retirement' and records[final['after']]['steps'] == '6.2', 'Final handoff')
    require(rows['Deferral']['scope'].split() == ['scheduler/work:peel', 'scheduler/causal_work:x14_projected'],
            'Unexpected deferral scope')
    if show:
        print(rows['Deferral']['next'])
        print(f"FinalPerformance  [project close]  {final['owner']}  <- {final['after']}")
        print(final['output'])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--schedule', action='store_true', help='print proposed owners and prerequisites')
    args = parser.parse_args()
    data = compile_plan()
    definitions = data['catalogue']['definitions']
    slots = sorted(data['occurrences'], key=lambda o: o['source']['line'])
    nodes = {o['id']: definitions[o['definition']] for o in slots}
    records = {d['label']: d['source']['authoring'].get('properties', {}) for d in nodes.values()}
    links = []
    for edge in data['assertions']:
        if edge['source']['qualified_slot'].endswith('.follows'):
            owner = nodes[edge['owner']['occurrence']]['label']
            targets = [nodes[r['occurrence']]['label'] for r in edge['roles']['targets']['refs']]
            links.append((owner, targets))
    design, count = evidence(records)
    jobs, steps = check_schedule(records, links, design, args.schedule)
    performance_schedule(records, args.schedule)
    print(f"{len(nodes)} occurrences, {len(data['assertions'])} assertions, {count} evidence pins")
    print(f'{steps} steps assigned once across {jobs} packages and gates. Structural checks only.')


if __name__ == '__main__':
    main()
