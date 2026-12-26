# GARNS architecture capture

**Authored Gyld records here are the canonical account for captured requirements,
architecture, decisions and status.** Authority depends on each record's provenance,
scope and lifecycle; drafts do not grant implementation approval. See the root
workspace [AGENTS.md](../../../AGENTS.md) and [Dev Docs index](../README.md).

[Self-representation probe](probes/self-representation/findings.gyld.py) records the projector bootstrap, the interpreted template subset and open questions about self-hosting. The [experiment report](../GarnsYidlAstichi.md) explains the evidence.

[Operation conditions](proposals/operation-conditions/guards.gyld.py) records static precondition checking, graph evidence and the open question about arithmetic across units.

The [operator overload draft](proposals/operation-conditions/operators.gyld.py) covers ordered integer intent signatures and the arithmetic cases. The [review verdict](proposals/operation-conditions/operatorverdict.gyld.py) records the compatibility correction and both independent reviews. The owner subsequently authorized [compiler implementation and review](proposals/operation-conditions/implementation.gyld.py). See [implementation acceptance](proposals/operation-conditions/acceptance.gyld.py) and the [review corrections](proposals/operation-conditions/OperatorImplementation-RemPlan.gyld.py).

[Typed constants and committed reads](proposals/operation-conditions/percentages.gyld.py) records the percentage calculation and host contract. See [verification and independent review](proposals/operation-conditions/percentage-acceptance.gyld.py).
[Operation writes](proposals/operation-conditions/writes.gyld.py) covers updates through required identities and bindings of inserted rows. See [verification and independent review](proposals/operation-conditions/write-acceptance.gyld.py).
[Shared types](proposals/operation-conditions/shared-types.gyld.py) describes cross-module graph publication. See the [review and verification results](proposals/operation-conditions/shared-acceptance.gyld.py).

[Backend Host API requirements](proposals/backend-host/requirements.gyld.py) cover runtime evaluation, database adapters, pooling and asynchronous cleanup for the proposed Python host.

[End-user guide plan and delivery record](proposals/user-guide/plan.gyld.py) links to
the [reader guide](../../docs/guide/README.md). Both start with
typed configuration. One stream covers service startup settings, machine fleets
and shared Wi-Fi profiles. The other covers database configuration as the primary
specialization. The plan includes a validation exercise for each chapter.

[Resolver redesign execution proposal](proposals/resolver-execution/execution.gyld.py)
maps the reviewed November design to [assignments](proposals/resolver-execution/foundation.gyld.py).
Read the [baseline](proposals/resolver-execution/baseline.gyld.py), [original questions](proposals/resolver-execution/decisions.gyld.py),
[DR-2 and DR-8 decisions](proposals/resolver-execution/rulings/december.gyld.py), [structured diagnostics](proposals/resolver-execution/rulings/structured.gyld.py),
[depth policy](proposals/resolver-execution/rulings/depth.gyld.py) and [alias equivalence and timing](proposals/resolver-execution/rulings/comparison.gyld.py).
The [December mandate](proposals/resolver-execution/phase1/mandate.gyld.py) authorises Phase 1 only.
Read the [Phase 1 outcome](proposals/resolver-execution/phase1/outcome.gyld.py) and [follow-ups](proposals/resolver-execution/phase1/followups.gyld.py).
Earlier reviews [1](proposals/resolver-execution/phase1/review.gyld.py), [2](proposals/resolver-execution/phase1/round2.gyld.py), [3](proposals/resolver-execution/phase1/round3.gyld.py), [4](proposals/resolver-execution/phase1/round4.gyld.py) and [5](proposals/resolver-execution/phase1/round5.gyld.py) preserve the rejected revisions.
The [Phase 2 mandate](proposals/resolver-execution/phase2/mandate.gyld.py) records the later instruction to proceed through the standalone kernel gate.
Read the [initial kernel candidate](proposals/resolver-execution/phase2/candidate.gyld.py) with its [first review and registration correction](proposals/resolver-execution/phase2/review.gyld.py).
The [Phase 2 outcome](proposals/resolver-execution/phase2/outcome.gyld.py) records the replay correction, both independent approvals and the standalone gate results.
Read the [remaining limitations](proposals/resolver-execution/phase2/followups.gyld.py) before planning the engine slice.
**[Compact resolver dependencies](proposals/resolver-execution/compact/result.gyld.py)** now pass all 102 workload pairs under the original limits. The [evidence check](proposals/resolver-execution/compact/check.py) verifies the local GWZ revisions and accepts the original growth, order, timing and comparison receipts.

The [earlier engine review](proposals/resolver-execution/final/result.gyld.py) recorded 98 passing pairs and four growth failures before the kernel change. Its [checkpoint](proposals/resolver-execution/final/check.py) remains historical. The [comparison helper](proposals/resolver-execution/final/compare.py) repeats the original timings or checks the constructor result directly.

**[Phase 6 retains the excluded reference engine](proposals/resolver-execution/phase6/review.gyld.py).** All 831 independently supported scripts passed. The [case review](proposals/resolver-execution/phase6/check.py) verifies 986 decisions and records 155 gaps, including 27 superseded captures. The next step in the schedule was the [deferred performance work](proposals/resolver-execution/rulings/performance.gyld.py).

**[Phase 5 passed](proposals/resolver-execution/phase5/outcome.gyld.py).** The [facade](proposals/resolver-execution/phase5/facade.gyld.py), [single product switch](proposals/resolver-execution/phase5/switch.gyld.py) and [work checks and test renames](proposals/resolver-execution/phase5/work.gyld.py) are committed in the local redesign workspace. The reference engine remains excluded pending independent review. The final performance checks are still required.

**[Phase 4 passed under the amended schedule](proposals/resolver-execution/phase4/outcome.gyld.py).** The owner moved the unfinished 1,024-argument measurement to the final performance task. The [step evidence](proposals/resolver-execution/phase4/steps.gyld.py) identifies the clean integrated revision, independent reviews and full comparison. The [timing record](proposals/resolver-execution/phase4/timing.gyld.py) covers 101 completed pairs and one unfinished shared-constructor check. Use the [bounded runner](proposals/resolver-execution/phase4/bounded.py) for new measurements. The [four owner approvals](proposals/resolver-execution/phase4/approval.gyld.py) cover the nine intended outcomes, union identity and deferred performance work. The [post-approval verification](proposals/resolver-execution/phase4/verification.gyld.py) documents the [full comparison](proposals/resolver-execution/phase4/replay.py) and outstanding checks. The [first candidate review](proposals/resolver-execution/phase4/review.gyld.py) and [growth evidence](proposals/resolver-execution/phase4/measurement.gyld.py) preserve the earlier hold and identify the ten measurements still required at that review. See the [single-pair replay](proposals/resolver-execution/phase4/measure.py), [continuation mandate](proposals/resolver-execution/phase4/mandate.gyld.py) and [original performance amendment](proposals/resolver-execution/rulings/performance.gyld.py).
The [original Phase 3 report](proposals/resolver-execution/phase3/outcome.gyld.py) preserves the failed growth gate, [candidate and review history](proposals/resolver-execution/phase3/candidate.gyld.py) and [benchmark evidence](proposals/resolver-execution/phase3/comparison.gyld.py).
The [timing helper](proposals/resolver-execution/phase3/timing.py) runs the [resolve-only comparison](proposals/resolver-execution/phase3/timing.rs) on the pinned local pair.
Verify from this directory with the local Gyld sources and resolver-redesign checkout.
```sh
export PYTHONPATH=/Volumes/projects/limbo/gyld-wz/gyld/src
python3 -B proposals/resolver-execution/verify.py --schedule
python3 -B proposals/resolver-execution/rulings/check.py
python3 -B proposals/resolver-execution/phase1/check.py /Volumes/projects/limbo/garns-wz-resolver-redesign
python3 -B proposals/resolver-execution/phase2/check.py /Volumes/projects/limbo/garns-wz-resolver-redesign
python3 -B proposals/resolver-execution/phase3/check.py /Volumes/projects/limbo/garns-wz-resolver-redesign
python3 -B proposals/resolver-execution/phase4/check.py /Volumes/projects/limbo/garns-wz-resolver-redesign
python3 -B proposals/resolver-execution/phase5/check.py /Volumes/projects/limbo/garns-wz-resolver-redesign
python3 -B proposals/resolver-execution/phase6/check.py /Volumes/projects/limbo/garns-wz-resolver-redesign
python3 -B proposals/resolver-execution/final/check.py /Volumes/projects/limbo/garns-wz-resolver-redesign
python3 -B proposals/resolver-execution/compact/check.py /Volumes/projects/limbo/garns-wz-resolver-redesign
```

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
