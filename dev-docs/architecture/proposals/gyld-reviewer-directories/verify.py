"""Read-only structural verification of this proposal, not the proposed enhancement."""
from pathlib import Path
import copy
import hashlib
import json
from gyld.authoring import capture
from gyld.model import GyldError, encode_snapshot, fingerprint

BASE = Path(__file__).resolve().parent

def verify():
    manifest = json.loads((BASE / 'manifest.json').read_text())
    texts = {}
    for row in manifest['modules']:
        data = (BASE / row['path']).read_bytes()
        assert hashlib.sha256(data).hexdigest() == row['sha256'], row['path']
        texts[row['module']] = data.decode()
    declarations = {}
    for relative in manifest['annotations']:
        rows = json.loads((BASE / relative).read_text())
        for row in rows:
            assert row['id'] not in declarations
            declarations[row['id']] = row['annotation']
    attrs = {'format': 'gyld.authoring.v1',
             'source_pins': {k: fingerprint(v) for k, v in texts.items()},
             'declarations': declarations}
    def build(sources, annotations):
        return capture(sources, entry=manifest['entry'], root=manifest['root'],
                       lineage=manifest['lineage'], revision=manifest['revision'],
                       context=manifest['context'], annotations=annotations)
    snapshot = build(texts, attrs)
    encoded = encode_snapshot(snapshot)
    assert encoded == encode_snapshot(build(texts, attrs))
    assert hashlib.sha256(encoded).hexdigest() == manifest['snapshot_sha256']
    for row in manifest['evidence']:
        assert hashlib.sha256(Path(row['path']).read_bytes()).hexdigest() == row['sha256'], row['path']
    changed = dict(texts)
    changed[manifest['entry']] += '\n# stale source\n'
    try:
        build(changed, copy.deepcopy(attrs))
    except GyldError as error:
        assert error.code == 'SOURCE_PIN_MISMATCH'
    else:
        raise AssertionError('Stale source accepted')
    assert manifest['context']['implementation_authority'] == 'none'
    assert all(len(p.read_text().splitlines()) <= 150 for p in BASE.rglob('*')
               if p.is_file() and p.suffix in {'.py', '.json'})
    print('PASS: proposal capture, typed links, repeat encoding, source/evidence pins, stale-source rejection and file bounds')
    print('Proposal only; directory loader, composition and enhancement acceptance tests are not implemented or proven')
    print(len(snapshot.data['occurrences']), 'occurrences;', len(snapshot.data['assertions']), 'assertions')

if __name__ == '__main__':
    verify()
