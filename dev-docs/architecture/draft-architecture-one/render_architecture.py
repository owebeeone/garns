"""Generate one architecture view from compiled Gyld records; supports --check."""
import argparse
import hashlib
import json
from collections import Counter, defaultdict
from render_support import BASE, OUTPUT, compile_manifest, compile_practice, render_record, link


def generate():
    draft, draft_hash = compile_manifest(BASE, draft=True)
    current, current_hash = compile_manifest(BASE.parent / 'current')
    practice = compile_practice()
    reqs = [r for r in current.values() if r['kind'] == 'Requirement']
    passages = [r for r in current.values() if r['kind'] == 'SourcePassage']
    practice_reqs = [r for r in practice.values() if r['kind'] == 'Requirement']
    unit_records = [r for r in draft.values() if r['kind'] in {'SourceFile', 'AcceptanceCase'}]
    boundaries = [r for r in draft.values() if r['kind'] == 'BoundaryContract']
    questions = [r for r in draft.values() if r['kind'] == 'DesignQuestion']
    obligation_users = defaultdict(list)
    for record in draft.values():
        for relation, targets in record['edges']:
            if relation == 'Requires':
                for target in targets:
                    obligation_users[target].append(record['record'])
    text = ['# Draft Architecture One — generated architecture and requirements', '',
            '> GENERATED VIEW. Edit the linked Gyld records and regenerate; do not maintain this as a separate plan.', '',
            '**Lifecycle: draft. Approval: none. Implementation authority: none.**', '',
            'This projects the compiled Gyld proposal and captured requirement corpus. It does not approve the architecture,',
            'certify complete requirements, or claim any Rust implementation or acceptance test exists.', '',
            '## Contents', '', '- [Coverage and limits](#coverage-and-limits)',
            '- [Proposal and provenance](#proposal-and-provenance)', '- [File/interface structure](#fileinterface-structure)',
            '- [Boundary contracts](#boundary-contracts)', '- [Draft obligations and allocations](#draft-obligations-and-allocations)',
            '- [Open design questions](#open-design-questions)', '- [Captured requirements](#captured-requirements)',
            '- [Requirement context and qualifications](#requirement-context-and-qualifications)',
            '- [Capture-practice requirements](#capture-practice-requirements)', '', '## Coverage and limits', '',
            f'The view includes all {len(unit_records)} proposed file/interface records, {len(boundaries)} boundary contracts,',
            f'{sum(r["kind"] == "Obligation" for r in draft.values())} draft obligations, {len(questions)} open design questions, {len(reqs)} captured Requirement records,',
            f'{len(passages)} source-passage continuations, and {len(practice_reqs)} capture-practice requirements.', '',
            '**Are all actual requirements captured? Not established.** These are all requirements in the selected Gyld corpus,',
            'not proof that the corpus exhausts the language, public APIs, source instructions or future consumers.', '',
            '- Detailed causal ledger cells and broader language/API material remain source-linked; a captured row identifier is not the full cell contract.',
            '- The broad captured requirements have not been individually allocated/adjudicated against every draft file and acceptance case.',
            '- Draft obligation allocations below are explicit Requires links; they are not implementation or passing evidence.',
            '- No mapping is inferred from similar names, prose mentions, source citations or old test counts.',
            '- Capture records include dated historical requirements and supersession qualifiers; they are not all new greenfield decisions.',
            '- Eight explicit definition questions remain open. Exact signatures, data layouts, wire shapes and complete coverage decisions remain unsettled.',
            '- Relative references inside captured passages are shown literally; no historical documents or references are repaired.',
            '- This validates authoring pins and compiles Gyld. It does not repair/revalidate every historical external document path after archival.',
            '- Backend implementation and private schemas are outside this frontend proposal. Python is the required access layer; no Python evaluator, fallback or oracle tests. No standalone Rust CLI is proposed.',
            '- New workspace instructions and uncaptured owner decisions still require explicit capture/adjudication; this view cannot infer them.', '',
            '## Proposal and provenance', '']
    for r in draft.values():
        if r['kind'] in {'Proposal', 'SourceArtifact'}:
            text += render_record(r)
    text += ['## Semantic ownership and design analysis', '']
    for r in draft.values():
        if r['kind'] in {'RuleAllocation', 'DesignAnalysis'}:
            text += render_record(r)
    text += ['## File/interface structure', '',
             'These are paths relative to a future Rust project. They are proposed responsibilities, not created implementation files.', '',
             '| Proposed file | Gyld record | Role |', '| --- | --- | --- |']
    for r in sorted(unit_records, key=lambda r: r['properties']['proposed_path']):
        text.append(f'| `{r["properties"]["proposed_path"]}` | [{r["record"]}]({link(r["path"])}) | {r["kind"]} |')
    text.append('')
    for r in sorted(unit_records, key=lambda r: r['properties']['proposed_path']):
        text += render_record(r)
    text += ['## Boundary contracts', '']
    for r in boundaries:
        text += render_record(r)
    text += ['## Draft obligations and allocations', '',
             'Allocation means a proposed file or contract explicitly Requires an obligation. It does not mean the obligation is satisfied.', '']
    for r in draft.values():
        if r['kind'] == 'Obligation':
            text += render_record(r)
            text += ['**Explicit draft allocation:** ' + ', '.join(sorted(obligation_users[r['record']])), '']
    text += ['## Open design questions', '']
    for r in questions:
        text += render_record(r)
    text += ['## Captured requirements', '',
             '**Owner clarification:** historical Python-oracle comparison methods are superseded; required behavior is tested against independent expectations, not the removed Python probe. See IndependentAcceptance above.', '',
             'The following source-qualified records are reproduced from the current-state Gyld corpus.',
             'They are not silently promoted to an accepted greenfield implementation plan.', '',
             '**Row-level draft allocation: not yet adjudicated for this corpus.**', '']
    for r in sorted(reqs + passages, key=lambda r: (str(r['path']), r['record'])):
        text += render_record(r)
    text += ['## Requirement context and qualifications', '',
             'These records carry contracts, invariants, boundaries, decisions and retrospective qualifications needed to interpret requirements.', '']
    kinds = {'Contract', 'Invariant', 'Boundary', 'Decision', 'Ruling', 'RetrospectiveRequirement'}
    for r in current.values():
        if r['kind'] in kinds or r['record'] in {'CoverageDeclaration', 'CaptureLimits', 'DependencyCoverage', 'PythonAcceptanceUnverified'}:
            text += render_record(r)
    text += ['## Capture-practice requirements', '']
    for r in practice_reqs:
        text += render_record(r)
    output = '\n'.join(text).rstrip() + '\n'
    assert all(f'### {r["record"]}\n' in output for r in list(draft.values()) + reqs + passages + practice_reqs)
    metadata = {'format': 'garns.generated-architecture-view.v1', 'draft_snapshot_sha256': draft_hash,
                'current_capture_snapshot_sha256': current_hash, 'captured_requirements': len(reqs),
                'source_passages': len(passages), 'capture_practice_requirements': len(practice_reqs),
                'draft_files': len(unit_records), 'boundary_contracts': len(boundaries), 'draft_obligations': sum(r['kind'] == 'Obligation' for r in draft.values()),
                'requirements_complete': 'not established', 'row_level_allocation': 'not adjudicated',
                'output_sha256': hashlib.sha256(output.encode()).hexdigest()}
    return output, json.dumps(metadata, indent=2) + '\n'

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true'); args = parser.parse_args()
    text, metadata = generate(); receipt = OUTPUT.with_suffix('.json')
    if args.check:
        assert OUTPUT.read_text() == text and receipt.read_text() == metadata, 'Generated view is stale'
        print('PASS: generated document matches compiled Gyld records and coverage counts')
    else:
        OUTPUT.parent.mkdir(exist_ok=True); OUTPUT.write_text(text); receipt.write_text(metadata)
        print(OUTPUT)
