"""Read-only reproduction of this capture through existing Gyld, not a warning engine."""
from pathlib import Path
import argparse
import ast
import copy
import hashlib
import json
import re
import subprocess
from gyld.authoring import capture
from gyld.model import GyldError, encode_snapshot, fingerprint


def rows(base, manifest, key):
    spec = manifest[key]
    folder = base / spec['directory']
    expected = {str(n) + '.json' for n in range(1, spec['count'] + 1)}
    assert {p.name for p in folder.glob('*.json')} == expected, key
    return [row for n in range(1, spec['count'] + 1)
            for row in json.loads((folder / (str(n) + '.json')).read_text())]


def check_record_index(modules, sources, records):
    expected = set()
    for row in modules:
        path = row['path']
        if path in {'capture/types.py', 'capture/relations.py', 'capture/current.gyld.py'} or path.startswith('capture/index/'):
            continue
        for node in ast.parse(sources[row['module']]).body:
            if isinstance(node, ast.ClassDef):
                expected.add((node.name, ast.unparse(node.bases[0]), path))
    observed = [(r['record'], r['kind'], r['file']) for r in records]
    assert len(observed) == len(set(observed)), 'Duplicate record-index entry'
    assert len({r['record'] for r in records}) == len(records), 'Ambiguous record name'
    assert set(observed) == expected, 'Record index disagrees with authored declarations'
    assert all(isinstance(r.get('topic'), str) and r['topic'] for r in records), 'Missing topic'


def verify(base, negative=False, repo=None):
    manifest = json.loads((base / 'manifest.json').read_text())
    roots = manifest.get('evidence_roots', {})
    repo = repo or Path(roots.get('implementation', base.parents[2]))
    sources = {}
    pins = {}
    modules = rows(base, manifest, 'module_shards')
    for row in modules:
        data = (base / row['path']).read_bytes()
        assert hashlib.sha256(data).hexdigest() == row['sha256'], row['path']
        sources[row['module']] = data.decode()
        pins[row['module']] = row['fingerprint']
    records = rows(base, manifest, 'record_shards')
    check_record_index(modules, sources, records)
    annotations = {'format': 'gyld.authoring.v1', 'source_pins': pins,
                   'declarations': {r['id']: r['annotation']
                                    for r in rows(base, manifest, 'annotation_shards')}}
    for row in rows(base, manifest, 'document_shards'):
        document_root = Path(roots['workspace']) if row['id'] in roots.get('local_document_ids', []) else repo
        assert hashlib.sha256((document_root / row['path']).read_bytes()).hexdigest() == row['sha256'], row['path']
    recorded = rows(base, manifest, 'source_pin_shards')
    listing = subprocess.check_output(
        ['git', 'ls-files', '-z', '--cached', '--others', '--exclude-standard'], cwd=repo
    ).decode().split('\0')
    observed = []
    for rel in sorted(set(listing)):
        path = repo / rel
        if not rel or rel.startswith('dev-docs/architecture/') or not path.is_file():
            continue
        code = rel.startswith(('native/', 'garns/', 'tools/'))
        code = code and path.suffix in {'.rs', '.py', '.toml', '.lark', '.lock', '.json'}
        golden = rel.startswith(('tests/', 'native/resolver/tests/'))
        golden = golden and rel.endswith('.resolved.garns.json')
        if not (code or golden):
            continue
        data = path.read_bytes()
        observed.append({'path': rel, 'sha256': hashlib.sha256(data).hexdigest(),
                         'bytes': len(data)})
    assert observed == recorded, 'Recorded source inventory/content has changed'
    identity = hashlib.sha256(json.dumps(recorded, sort_keys=True,
                                         separators=(',', ':')).encode()).hexdigest()
    assert identity == manifest['context']['source_content_identity']
    assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo,
                                   text=True).strip() == manifest['context']['head']

    def build(texts, attrs):
        return capture(texts, entry=manifest['entry'], root=manifest['root'],
                       lineage=manifest['lineage'], revision=manifest['revision'],
                       context=manifest['context'], annotations=attrs)

    snapshot = build(sources, annotations)
    actual_counts = {'domain_records': len(records), 'occurrences': len(snapshot.data['occurrences']),
                     'assertions': len(snapshot.data['assertions']), 'authoring_modules': len(sources),
                     'pinned_source_files': len(recorded)}
    assert actual_counts == manifest['counts'], 'Manifest counts disagree with actual capture'
    encoded = encode_snapshot(snapshot)
    assert hashlib.sha256(encoded).hexdigest() == manifest['encoded_snapshot_sha256']
    assert encode_snapshot(build(sources, annotations)) == encoded
    if negative:
        broken_index = copy.deepcopy(records)
        broken_index[0]['file'] = 'capture/does-not-exist.gyld.py'
        try:
            check_record_index(modules, sources, broken_index)
        except AssertionError:
            pass
        else:
            raise AssertionError('Broken record index accepted')
        changed = dict(sources)
        changed[manifest['entry']] += '\n# changed input\n'
        try:
            build(changed, annotations)
        except GyldError:
            pass
        else:
            raise AssertionError('Stale source annotations accepted')
        module = next(m for m, text in sources.items() if 'cites = Cites[' in text)
        changed = dict(sources)
        changed[module] = re.sub(r'(cites = Cites\[)[A-Za-z0-9_]+',
                                 r'\1UnknownEvidence', changed[module], count=1)
        attrs = copy.deepcopy(annotations)
        attrs['source_pins'][module] = fingerprint(changed[module])
        try:
            build(changed, attrs)
        except GyldError:
            pass
        else:
            raise AssertionError('Unresolved evidence link accepted')
        module = next(m for m, text in sources.items() if 'produces = Produces[' in text)
        changed = dict(sources)
        changed[module] = re.sub(r'produces = Produces\[[^\]]+\]', 'produces = Produces[NativeCompletion]', changed[module], count=1)
        attrs = copy.deepcopy(annotations)
        attrs['source_pins'][module] = fingerprint(changed[module])
        try:
            build(changed, attrs)
        except GyldError:
            pass
        else:
            raise AssertionError('Outcome accepted where a Deliverable is required')
        print('PASS: broken index, stale annotations, unresolved evidence and wrong product type rejected')
    print('PASS:', len(snapshot.data['occurrences']), 'occurrences;',
          len(snapshot.data['assertions']), 'assertions; repeatable snapshot')
    print('PASS: document pins and selected dirty-source inventory match')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--negative', action='store_true')
    arguments = parser.parse_args()
    verify(Path(__file__).resolve().parent, arguments.negative)
