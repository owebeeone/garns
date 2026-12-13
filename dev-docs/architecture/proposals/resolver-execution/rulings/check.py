"""Validate the separate decisions against the unchanged execution proposal."""
import json
from pathlib import Path
from gyld.authoring import capture
from gyld.model import encode_snapshot

BASE = Path(__file__).resolve().parent
PLAN = BASE.parent
attrs = json.loads((PLAN / 'annotations.json').read_text())
sources = {
    'execution_' + name: (PLAN / (name + suffix)).read_text()
    for name, suffix in [('concepts', '.py'), ('baseline', '.gyld.py'), ('decisions', '.gyld.py')]
}
attrs['source_pins'] = {key: attrs['source_pins'][key] for key in sources}
attrs['declarations'] = {key: value for key, value in attrs['declarations'].items()
                         if key.split(':')[0] in sources}
sources['december'] = (BASE / 'december.gyld.py').read_text()
attrs['source_pins']['december'] = '572c8bfbebc78e71340ecf41108db1b904aa25c533bae39011c579b666658310'
for name in ('Decision', 'Resolves', 'OwnerReview', 'DependencyAtom', 'DiagnosticCompatibility', 'DecemberReview'):
    key = 'december:' + name
    attrs['declarations'][key] = {'key': key}
attrs['declarations']['december:Resolves'].update(
    owner={'sort': 'occurrence', 'accepts': 'december:Decision'},
    roles={'targets': {'sort': 'occurrence'}}, mode='observed')


def build():
    return capture(sources, entry='december', root='DecemberReview', lineage='garns-resolver-rulings',
                   revision='1', annotations=attrs,
                   context={'semantics': 'GY-IC@0.2', 'implementation_authority': 'none'})


snapshot = build()
if encode_snapshot(snapshot) != encode_snapshot(build()):
    raise ValueError('Unstable ruling capture')
data = snapshot.data
labels = {row['id']: data['catalogue']['definitions'][row['definition']]['label']
          for row in data['occurrences']}
links = [(labels[a['owner']['occurrence']], labels[t['occurrence']])
         for a in data['assertions'] if a['source']['qualified_slot'].endswith('.resolves')
         for t in a['roles']['targets']['refs']]
if sorted(links) != [('DependencyAtom', 'DependenceUnit'), ('DiagnosticCompatibility', 'Diagnostics')]:
    raise ValueError(links)
print('Verified both decision links and repeatable capture.')

sources['structured'] = (BASE / 'structured.gyld.py').read_text()
attrs['source_pins']['structured'] = '9be14d57127b62e57bcbbcf2da15155e7074fdacf78bd01f7598b1af17ec3569'
for name in ('Guides', 'MachineAudience', 'ExistingOutput', 'MachineGuidance', 'StructuredOutput'):
    key = 'structured:' + name
    attrs['declarations'][key] = {'key': key}
attrs['declarations']['structured:Guides'].update(
    owner={'sort': 'occurrence', 'accepts': 'execution_concepts:Policy'},
    roles={'targets': {'sort': 'occurrence'}}, mode='observed')
guidance = capture(sources, entry='structured', root='StructuredOutput',
                   lineage='garns-structured-output', revision='1', annotations=attrs,
                   context={'semantics': 'GY-IC@0.2', 'implementation_authority': 'none'})
if sum(a['source']['qualified_slot'].endswith('.guides') for a in guidance.data['assertions']) != 1:
    raise ValueError('Expected one DR-8 guidance link')
print('Verified structured diagnostics guidance.')

del sources['structured']
del attrs['source_pins']['structured']
attrs['declarations'] = {k: v for k, v in attrs['declarations'].items() if not k.startswith('structured:')}
sources['depth'] = (BASE / 'depth.gyld.py').read_text()
attrs['source_pins']['depth'] = '3ab2efb40b274ae39cefccbe28e2a91997d00e6bf79f8af37fe01e46064b1830'
for name in ('DepthDirection', 'DepthPolicy', 'DepthReview'):
    key = 'depth:' + name
    attrs['declarations'][key] = {'key': key}
depth = capture(sources, entry='depth', root='DepthReview',
                lineage='garns-depth-review', revision='1', annotations=attrs,
                context={'semantics': 'GY-IC@0.2', 'implementation_authority': 'none'})
nodes = {o['id']: depth.data['catalogue']['definitions'][o['definition']]['label']
         for o in depth.data['occurrences']}
resolved = [(nodes[a['owner']['occurrence']], nodes[t['occurrence']])
            for a in depth.data['assertions'] if a['source']['qualified_slot'].endswith('.resolves')
            for t in a['roles']['targets']['refs']]
if resolved != [('DepthPolicy', 'DepthCharge')]:
    raise ValueError(resolved)
print('Verified depth decision link.')

from hashlib import sha256
del sources['depth']
del attrs['source_pins']['depth']
attrs['declarations'] = {k: v for k, v in attrs['declarations'].items() if not k.startswith('depth:')}
sources['comparison'] = (BASE / 'comparison.gyld.py').read_text()
attrs['source_pins']['comparison'] = 'b43d4d0ae5065ed8b21c5fb92490c331a1483b10aba2f4437815f1ffb1834ac5'
for name in ('ComparisonReview', 'AliasEquivalence', 'MacTiming', 'WallTime', 'ComparisonReviewRecord'):
    key = 'comparison:' + name
    attrs['declarations'][key] = {'key': key}
comparison = capture(sources, entry='comparison', root='ComparisonReviewRecord',
                     lineage='garns-comparison-review', revision='1', annotations=attrs,
                     context={'semantics': 'GY-IC@0.2', 'implementation_authority': 'none'})
defs = comparison.data['catalogue']['definitions']
nodes = {o['id']: defs[o['definition']]['label'] for o in comparison.data['occurrences']}
resolved = [(nodes[a['owner']['occurrence']], nodes[t['occurrence']])
            for a in comparison.data['assertions'] if a['source']['qualified_slot'].endswith('.resolves')
            for t in a['roles']['targets']['refs']]
if resolved != [('AliasEquivalence', 'Equivalence')]:
    raise ValueError(resolved)
timing = next(d for d in defs.values() if d['label'] == 'MacTiming')['source']['authoring']['properties']
if sha256((PLAN / timing['probe']).read_bytes()).hexdigest() != timing['sha256']:
    raise ValueError('Benchmark differs from the measured input')
print('Verified transparent alias ruling and benchmark source.')
