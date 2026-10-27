"""Summarize independently reviewed source facts and actual frontend/accounting checks."""
from __future__ import annotations

import argparse
import collections
import hashlib
import json
import subprocess
from pathlib import Path

from build_inventory import HERE, ROOTS

parser = argparse.ArgumentParser()
parser.add_argument('--frontend', type=Path, required=True)
parser.add_argument('--coverage', type=Path, required=True)
args = parser.parse_args()
inventory = json.loads((HERE / 'inventory.json').read_text())
mapping = json.loads((HERE / 'mapping.json').read_text())
frontend = json.loads(args.frontend.read_text())
coverage_document = json.loads(args.coverage.read_text())
coverage = coverage_document['applications'][0]
assert frontend['passed'] and frontend['complete'] and not frontend['diagnostics']
assert coverage['passed'] and not coverage['diagnostics']
by_id = {model['id']: model for model in inventory['models']}
assert set(by_id) == {entry['source'] for entry in mapping['models']}
for entry in mapping['models']:
    model = by_id[entry['source']]
    assert set(entry['fields']) == {field['name'] for field in model['fields']}
    assert set(entry['constraints']) == {item['id'] for item in model['constraints']}
for repository in inventory['source_repositories']:
    revision = subprocess.check_output(['git', '-C', str(ROOTS[repository['id']]),
                                       'rev-parse', 'HEAD'], text=True).strip()
    assert revision == repository['revision']
    for license in repository['licenses']:
        assert hashlib.sha256((ROOTS[repository['id']] / license['path']).read_bytes()).hexdigest() == license['sha256']
for source in inventory['source_files']:
    assert hashlib.sha256((ROOTS[source['repository']] / source['path']).read_bytes()).hexdigest() == source['sha256']
widths = [(path.name, index, len(line)) for path in HERE.glob('*.garns')
          for index, line in enumerate(path.read_text().splitlines(), 1) if len(line) > 100]
assert not widths, widths
summary = {'models': len(by_id), 'fields': sum(len(model['fields']) for model in by_id.values()),
           'constraints': sum(len(model['constraints']) for model in by_id.values()),
           'model_kinds': dict(collections.Counter(model['kind'] for model in by_id.values())),
           'repositories': dict(collections.Counter(model['repository'] for model in by_id.values())),
           'canonical_resources': sum(bool(entry['target']['resource']) for entry in mapping['models']),
           'contracts': dict(collections.Counter(item['kind'] for item in inventory['contracts'])),
           'migration_modules': len(inventory['migration_authority']),
           'migration_operations': sum(len(item['operations']) for item in inventory['migration_authority']),
           'source_files': len(inventory['source_files'])}
gaps = collections.Counter(item['reason'] for entry in mapping['models']
                           for item in entry['constraints'].values() if item['status'] == 'gap')
field_gaps = [(entry['source'], name, item) for entry in mapping['models']
              for name, item in entry['fields'].items() if item['status'] == 'gap']
validation = {'command': 'python -m garns check examples/public-applications/osf --json --require-complete',
              'passed': frontend['passed'], 'complete': frontend['complete'],
              'diagnostics': len(frontend['diagnostics']),
              'dependent_obligations': len(frontend['dependent_obligations']),
              'limits': 'Static frontend admission only; no database, application, provider or task execution.'}
audit = {'schema': 'garns.public-source-audit.v1', 'application': 'osf', 'counts': summary,
         'frontend': validation, 'accounting': coverage,
         'source_revisions_and_digests_verified': True, 'all_garns_lines_at_most_100': True,
         'field_gaps': field_gaps, 'constraint_gap_reasons': dict(gaps),
         'scope': 'OSF corpus only; framework/compiler/runtime and public source clones reference-only.'}
(HERE / 'audit.json').write_text(json.dumps(audit, indent=2) + '\n')
old = json.loads((HERE / 'evidence.json').read_text())
legacy = old.get('legacy_slice_evidence', {key: old[key] for key in
    ('source_files', 'verified_model_inventory', 'claim_corrections') if key in old})
artifacts = [path for path in HERE.rglob('*') if path.is_file() and path.name != 'evidence.json'
             and '__pycache__' not in path.parts and path.suffix in {'.garns', '.json', '.md', '.py'}]
evidence = {'schema': 'garns.public-source-evidence.v1', 'application': 'osf',
            'survey_date': '2026-10-26', 'artifact_kind': 'Comprehensive current public persistence schema and explicit source/mapping ledgers',
            'source_repositories': inventory['source_repositories'], 'source_files': inventory['source_files'],
            'counts': summary, 'coverage': {'discovery': inventory['discovery'],
                'field_gaps': field_gaps, 'constraint_gap_reasons': dict(gaps)},
            'selection': mapping['selected_assembly'], 'validation': validation,
            'accounting': {'passed': coverage['passed'], 'counts': coverage['counts'],
                'selected_resource_count': len(coverage['selections']['resources']),
                'diagnostics': len(coverage['diagnostics'])},
            'findings': inventory['findings'], 'legacy_slice_evidence': legacy,
            'artifacts': [{'path': path.relative_to(HERE).as_posix(),
                           'sha256': hashlib.sha256(path.read_bytes()).hexdigest()}
                          for path in sorted(artifacts)],
            'safety_scope': 'Public application/framework code facts only; no upstream execution, installs, history imports, application outputs, study definitions, user content or secrets.'}
(HERE / 'evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
print(json.dumps({'counts': summary, 'frontend': validation, 'accounting_passed': coverage['passed'],
                  'field_gaps': len(field_gaps), 'constraint_gaps': sum(gaps.values())}, indent=2))
