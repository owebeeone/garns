"""Compile pinned Gyld proposal and project a readable spec; no codec tests implied."""
from pathlib import Path
import argparse
import ast
import copy
import hashlib
import json
from gyld.authoring import capture
from gyld.model import GyldError, encode_snapshot, fingerprint

BASE = Path(__file__).resolve().parent

def compile_spec():
    manifest = json.loads((BASE / 'manifest.json').read_text())
    sources = {}
    for row in manifest['modules']:
        data = (BASE / row['path']).read_bytes()
        assert hashlib.sha256(data).hexdigest() == row['sha256'], row['path']
        sources[row['module']] = data.decode()
    annotation_data = (BASE / 'annotations.json').read_bytes()
    assert hashlib.sha256(annotation_data).hexdigest() == manifest['annotations_sha256']
    attrs = {'format': 'gyld.authoring.v1',
             'source_pins': {key: fingerprint(value) for key, value in sources.items()},
             'declarations': json.loads(annotation_data)}
    def build(texts, annotations):
        return capture(texts, entry=manifest['entry'], root=manifest['root'],
                       lineage=manifest['lineage'], revision=manifest['revision'],
                       context=manifest['context'], annotations=annotations)
    snapshot = build(sources, attrs)
    encoded = encode_snapshot(snapshot)
    assert encoded == encode_snapshot(build(sources, attrs))
    assert hashlib.sha256(encoded).hexdigest() == manifest['snapshot_sha256']
    for row in manifest['evidence']:
        assert hashlib.sha256(Path(row['path']).read_bytes()).hexdigest() == row['sha256']
    changed = dict(sources)
    changed[manifest['entry']] += '\n# stale source\n'
    try:
        build(changed, copy.deepcopy(attrs))
    except GyldError as error:
        assert error.code == 'SOURCE_PIN_MISMATCH'
    else:
        raise AssertionError('Stale source accepted')
    assert manifest['context']['implementation_authority'] == 'none'
    assert all(len(p.read_text().splitlines()) <= 150 for p in BASE.glob('*')
               if p.is_file() and p.suffix in {'.py', '.json'})
    return manifest, snapshot

def render(snapshot):
    data = snapshot.data
    definitions = data['catalogue']['definitions']
    lines = ['# Taut shared-reference serialization — draft specification one', '',
             'Generated from compiled Gyld records. Unreviewed; no implementation authority.', '',
             'Canonical entry: [specification.gyld.py](specification.gyld.py).', '',
             'Covers Python, Rust, C++, Go, Java, Kotlin, Swift, JavaScript and TypeScript;',
             'CBOR and JSON; canonical resolved-graph payloads. AST adoption remains open.', '']
    modules = json.loads((BASE / 'modules.json').read_text())
    order = ['SharedReferenceSpecification']
    for module, path in modules.items():
        if module not in {'graph_spec_concepts', 'graph_spec_identity', 'graph_spec_root'}:
            order.extend(node.name for node in ast.parse((BASE / path).read_text()).body
                         if isinstance(node, ast.ClassDef))
    by_name = {definitions[o['definition']]['label']: definitions[o['definition']]
               for o in data['occurrences']}
    for name in order:
        definition = by_name[name]
        props = definition.get('source', {}).get('authoring', {}).get('properties', {})
        if not props:
            continue
        lines += ['## ' + definition['label'], '', definition.get('description', ''), '']
        for key, value in props.items():
            if not isinstance(value, str):
                value = json.dumps(value, ensure_ascii=False)
            lines += ['**' + key.replace('_', ' ') + ':** ' + value, '']
    return '\n'.join(lines)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--write', action='store_true', help='write generated view and receipt')
    args = parser.parse_args()
    manifest, snapshot = compile_spec()
    rendered = render(snapshot)
    output = BASE / 'Specification.md'
    if args.write:
        output.write_text(rendered)
        receipt = {'format': 'taut-reference-spec-verification.v1',
                   'scope': 'proposal structural checks only; no encoder/decoder implementation tests',
                   'snapshot_sha256': manifest['snapshot_sha256'],
                   'occurrences': len(snapshot.data['occurrences']),
                   'assertions': len(snapshot.data['assertions']),
                   'checks': ['typed capture', 'repeat encoding', 'module/annotation/evidence pins',
                              'stale-source rejection', 'authored file bounds', 'generated projection'],
                   'generated_sha256': hashlib.sha256(rendered.encode()).hexdigest()}
        (BASE / 'verification.json').write_text(json.dumps(receipt, indent=2) + '\n')
    else:
        assert output.read_text() == rendered, 'Generated view stale'
        receipt = json.loads((BASE / 'verification.json').read_text())
        assert receipt['generated_sha256'] == hashlib.sha256(rendered.encode()).hexdigest()
        assert receipt['snapshot_sha256'] == manifest['snapshot_sha256']
    print('PASS: pinned Gyld capture, typed links, determinism, stale-source rejection and generated spec')
    print(len(snapshot.data['occurrences']), 'occurrences;', len(snapshot.data['assertions']), 'assertions')
    print('No reference codec, nine-language conformance or freeze implementation is claimed')

if __name__ == '__main__':
    main()
