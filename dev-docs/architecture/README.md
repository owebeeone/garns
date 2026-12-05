# GARNS architecture capture

**Authored Gyld records here are the canonical account for captured requirements,
architecture, decisions and status.** Authority depends on each record's provenance,
scope and lifecycle; drafts do not grant implementation approval. See the root
workspace [AGENTS.md](../../../AGENTS.md) and [Dev Docs index](../README.md).

[Draft Architecture One — Gyld entry point](draft-architecture-one/architecture.gyld.py) is a separate, unapproved greenfield proposal.

[Taut shared-reference serialization — draft specification](proposals/taut-shared-references/README.md)
captures the selected canonical-payload direction and proposed CBOR/JSON support
for all nine targets. Detailed wire choices remain unreviewed; AST adoption is open.

For the resolver/application state, start at the [current architecture capture](current/README.md).
The phase-one practice and its preserved inputs/evidence are described below.

## Adopted capture practice: phase one

This directory currently captures **what we are doing with Gyld, why, the governing
requirements, the capture concepts and adopted reviewer refinements**. It does not
yet inventory the actual GARNS implementation, full language requirements,
retrospective requirements, backlog or production readiness. The owner explicitly
reserved those for the subsequent phase.

The authored account is [capture/garns.gyld.py](capture/garns.gyld.py), using
[capture/garns_concepts.py](capture/garns_concepts.py) and explicit
[annotations](capture/annotations.json). These are inert inputs to Gyld's restricted
interpreter, not Python modules to import or execute. Read `CapturePurpose`,
`OwnerAdoption`, `VocabularyAdoption` and `CaptureLimitations` first. The generated
[revision-one snapshot](evidence/capture-r1.snapshot.json) is an inspection artifact,
not a second editable authority. No generated-document recipe or general warning
engine is introduced.

## What is captured

- Nine normative capture-practice requirements, including definition prerequisites,
  evidence qualification, reviewer provenance and preservation of reviewed versions.
- Nine concept groups, explicitly mapped from eight capture dimensions.
- Additional vocabulary meanings from the reasoning document: scenarios/output
  contracts, preconditions/invariants, assumptions, rationale, claims/acceptance,
  observations/source artifacts, work packages, findings and impact assessments.
- Ten attributed refinements, linked separately to their sources and the owner's
  adoption ruling. Reviewer recommendations do not approve themselves.
- Seven check specifications. R00 is an authoring protocol with a proposed thin
  check; R04 is a manual scope checklist with automation deferred. None of the
  seven is asserted to execute through this capture.
- The golden example as a retrospective illustration, not measured prevention.

The existing Gyld example distinctions inform this local vocabulary; this is not
an installed general-purpose concept library. Candidate names may eventually be
properties, traits or relations rather than independent classes. Adoption of their
meaning does not declare every suggested name a new Gyld API.

## Sources, authority and history

[evidence/sources.json](evidence/sources.json) pins the complete contents of the
original proposal, first review, separate final proposal and reasoning document.
They remain at their existing locations in the Gyld workzone. No original was
edited or copied here. The manifest also pins five inspected tool/vocabulary
references. The local paths make the current evidence references machine-specific;
this capture is not yet a portable archive of those external documents.

The later reviewer comments and owner instructions are explicitly attributed
conversation summaries inside the capture. They are not presented as independently
exported, content-pinned original transcripts. This evidence limit remains visible.

The owner's latest directions take precedence over earlier separate-pilot wording:
actual GARNS development is the trial, with no additional miniature pilot or
proof-of-utility prerequisite. Likewise, content-pin changes trigger reassessment,
not proof of a changed semantic premise. Relevant evidence may be rerun where that
is cheaper and more trustworthy than an impact argument; no blanket cheap-test
claim covers wheel builds or all acceptance checks.

The authored capture is the current account for this adopted phase-one practice.
Source documents remain provenance, including their earlier disagreements. They do
not silently become obsolete reviews of this revision. There has been no independent
review of these declarations. Future reviews must identify their exact input content
pins. Preserve an assessed revision before authoring a successor; do not update a
review's target in place.

## Reproduce structural capture

Use the existing Gyld source checkout; no new dependency or installation is needed.
From this directory, run:

```sh
PYTHONPATH=/Volumes/projects/limbo/gyld-wz/gyld/src python3 -B - <<'PY'
from pathlib import Path
import hashlib
import json
from gyld.authoring import capture
from gyld.model import encode_snapshot

base = Path.cwd()
manifest = json.loads((base / 'evidence/sources.json').read_text())
for item in manifest['documents'] + manifest['tool_and_vocabulary_references']:
    assert hashlib.sha256(Path(item['path']).read_bytes()).hexdigest() == item['sha256'], item['path']
sources = {
    'garns_concepts': (base / 'capture/garns_concepts.py').read_text(),
    'garns_capture': (base / 'capture/garns.gyld.py').read_text(),
}
snapshot = capture(
    sources, entry='garns_capture', root='GarnsCapturePractice',
    lineage='garns-gyld-capture-practice', revision='1',
    context={
        'semantics': 'GY-IC@0.2', 'scope': 'phase-one capture practice only',
        'authority': 'OwnerAdoption',
        'excludes': ['actual GARNS situation', 'warning execution', 'prevention effectiveness'],
    },
    annotations=json.loads((base / 'capture/annotations.json').read_text()),
)
assert encode_snapshot(snapshot) == (base / 'evidence/capture-r1.snapshot.json').read_bytes()
print(len(snapshot.data['occurrences']), 'occurrences;', len(snapshot.data['assertions']), 'assertions')
PY
```

Expected: 75 occurrences (74 domain records plus root), 110 assertions. Source or
reference changes fail the pin/snapshot comparison; assess the change rather than
blindly refreshing pins. No captures, source documents or snapshots are written by
this command.

## Verification and limits

The saved capture was run twice and reproduced the snapshot byte-for-byte. All
four document pins and five tool/vocabulary reference pins matched. Negative
checks rejected changed source under stale annotations and an unresolved provenance
target even after refreshing that source's annotation pin. See the content-bound
[verification record](evidence/validation-r1.json).

This establishes structural capture, typed links, source qualification and repeatable
encoding. It does not establish the completeness of the requirements, the adequacy
of every concept, conformance to the capture policy, runnable warning support,
document-generation support or prevention effectiveness. No GARNS runtime tests or
production changes were needed or performed. No commits, pushes or agents were used.
