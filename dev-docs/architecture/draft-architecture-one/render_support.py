"""Read and compile inert Gyld inputs for document projection; never import author files."""
from pathlib import Path
import ast
import hashlib
import json
import os
import re
from collections import defaultdict
from gyld.authoring import capture
from gyld.model import encode_snapshot

BASE = Path(__file__).resolve().parent
OUTPUT = BASE / 'generated/Draft-Architecture-One.md'

def rows(base, spec):
    return [row for n in range(1, spec['count'] + 1)
            for row in json.loads((base / spec['directory'] / f'{n}.json').read_text())]

def compile_manifest(base, draft=False):
    manifest = json.loads((base / 'manifest.json').read_text())
    modules = rows(base, manifest['modules' if draft else 'module_shards'])
    records = rows(base, manifest['records' if draft else 'record_shards'])
    declarations = rows(base, manifest['annotations' if draft else 'annotation_shards'])
    sources = {}
    for module in modules:
        data = (base / module['path']).read_bytes()
        assert hashlib.sha256(data).hexdigest() == module['sha256'], module['path']
        sources[module['module']] = data.decode()
    attrs = {'format': 'gyld.authoring.v1', 'source_pins': {r['module']: r['fingerprint'] for r in modules},
             'declarations': {r['id']: r['annotation'] for r in declarations}}
    snapshot = capture(sources, entry=manifest['entry'], root=manifest['root'],
                       lineage=manifest['lineage'], revision=manifest['revision'],
                       context=manifest['context'], annotations=attrs)
    digest = hashlib.sha256(encode_snapshot(snapshot)).hexdigest()
    assert digest == manifest['snapshot_sha256' if draft else 'encoded_snapshot_sha256']
    return model(snapshot, records, base), digest

def compile_practice():
    base = BASE.parent
    paths = {'garns_concepts': base / 'capture/garns_concepts.py',
             'garns_capture': base / 'capture/garns.gyld.py'}
    texts = {key: path.read_text() for key, path in paths.items()}
    attrs = json.loads((base / 'capture/annotations.json').read_text())
    snapshot = capture(texts, entry='garns_capture', root='GarnsCapturePractice',
                       lineage='garns-gyld-capture-practice', revision='1',
                       context={'semantics': 'GY-IC@0.2', 'scope': 'phase-one capture practice only',
                                'authority': 'OwnerAdoption',
                                'excludes': ['actual GARNS situation', 'warning execution', 'prevention effectiveness']},
                       annotations=attrs)
    assert encode_snapshot(snapshot) == (base / 'evidence/capture-r1.snapshot.json').read_bytes()
    records = []
    for node in ast.parse(texts['garns_capture']).body:
        if isinstance(node, ast.ClassDef):
            records.append({'record': node.name, 'kind': ast.unparse(node.bases[0]),
                            'file': 'capture/garns.gyld.py'})
    return model(snapshot, records, base)

def model(snapshot, index, base):
    data = snapshot.data
    definitions = data['catalogue']['definitions']
    occurrences = {r['id']: r for r in data['occurrences']}
    name_of = lambda ref: definitions[occurrences[ref]['definition']]['label']
    edges = defaultdict(list)
    for assertion in data['assertions']:
        owner = assertion['owner'].get('occurrence')
        if owner is None:
            continue
        targets = [name_of(ref['occurrence']) for role in assertion['roles'].values()
                   for ref in role.get('refs', []) if 'occurrence' in ref]
        edges[name_of(owner)].append((definitions[assertion['relation']]['label'], targets))
    result = {}
    for row in index:
        match = [d for d in definitions.values() if d.get('label') == row['record']]
        if not match:
            continue
        assert len(match) == 1, row['record']
        definition = match[0]
        result[row['record']] = dict(row, description=definition.get('description', ''),
                                    properties=definition.get('source', {}).get('authoring', {}).get('properties', {}),
                                    edges=edges[row['record']], path=base / row['file'])
    return result

def link(path):
    return os.path.relpath(path, OUTPUT.parent).replace(os.sep, '/')

def value(text):
    return str(text) if isinstance(text, (str, int, float, bool)) else json.dumps(text, ensure_ascii=False)

def literal_references(text):
    def replace(match):
        label, target = match.groups()
        return match.group(0) if '://' in target else f'{label} (captured reference: `{target}`)'
    return re.sub(r'\[([^\]]+)\]\(([^)]+)\)', replace, text)

def render_record(record, heading=3):
    text = [f'{"#" * heading} {record["record"]}', '',
            f'*{record["kind"]} · [Gyld source]({link(record["path"])})*', '', literal_references(record['description']), '']
    for key, item in record['properties'].items():
        text += [f'**{key.replace("_", " ")}:** {value(item)}', '']
    for relation, targets in record['edges']:
        text += [f'**{relation}:** {", ".join(targets)}', '']
    return text
