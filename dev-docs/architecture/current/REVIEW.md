# Architecture capture gap review

Reviewed 3 November 2026. This reviews capture revision one and records the authorised
capture-only remediation in revision two. It is not a new GARNS implementation
review, an architecture adoption ruling or a phase-three completion verdict.

The named Gyld findings in `capture/findings/capture_review.gyld.py` hold the captured
account; this note records the review method and reproduction evidence.

## Inputs and boundary

Inspected the capture vocabulary, assembly/index structure, decisions, responsibilities,
work packages, requirements/coverage summaries, evidence, limitations and source pins.
Cross-checked the architecture review, greenfield proposal, comparison, adopted capture
practice and saved typed-View enum finding. This is a principal-source/relationship
audit, not independent re-adjudication of all 187 causal ledger rows or every language
rule. Full requirement-to-test coverage remains explicitly unknown.

Only architecture capture data, navigation, this report and verification metadata/tooling
changed. No production source, tests, goldens, dependencies, Gyld core, original reviews
or first-phase authored capture/evidence changed. No subagents, new external reviewers,
commits or pushes were used. Authorisation to capture a recommendation does not adopt it.

## Findings and disposition

| Finding | Evidence and impact | Capture disposition |
| --- | --- | --- |
| C1: navigation | Parent README described phase one without linking the current account; the two workspace directories differ. | Added current-capture navigation. |
| C2: missing products | Revision one had 18 work packages, no Deliverable kind/records and no Produces links. Product content, consumer, representation and acceptance were not separately inspectable. | Added ten product definitions and product links for all work packages, including the proposed checked-result responsibility. |
| C3: incomplete traceability | Principal requirements/checks/evidence were not linked through products; no work package served the SchemaUsability outcome. | Added MustMeet, RequiredCheck, Assesses and scenario links; native acceptance now serves schema usability. Full obligation-to-test mapping is still unassessed. |
| C4: omitted comparison detail | Per-declaration checked results, JSON-shaped facts, implicit demand policy, synthetic-row placement and identity_owner dual use were not separate subjects. | Captured qualified findings, an unresolved definition and a proposed bounded responsibility. No global engine refactor selected. |
| C5: index validation hole | A temporary copy with a record index pointing to a nonexistent file still passed the original verifier. | Verifier now checks record entries against parsed declarations, unique names and manifest counts. A negative test rejects the reproduced corruption. |
| C6: recent process detail | Major-work recognition, repeated digestion/churn, model disclosure and limits on quota attribution were incompletely captured. | Added attributed retrospective records; no per-agent billing estimate or model reassignment invented. |
| C7: unlinked known finding | The typed-View enum issue was source-pinned only as an artifact, without a finding/impact/acceptance link. | Added exact reported policy, exclusions, authority qualification and required controls; getter handoff gaps remain qualified observations. |

Six findings have capture-level corrections. C3 is partially addressed: principal
links exist, but the whole requirement/evidence matrix has not been adjudicated.
These corrections make gaps inspectable; they do not prove the implementation.

## Preserved authority and unresolved choices

- Pending roots and generic dependencies remain required by D-32(a). A narrower
  requirement needs an explicit owner amendment.
- The accepted occurrence-declaration encoding remains the baseline. Explicit use
  records and returned receipts are recommendations awaiting disposition.
- Typed boundary outcomes and explicit demand policies remain design detail to settle;
  recording them does not replace every scheduler result type.
- Surface status, token-comparison admission and widened library shapes remain open.
- The enum finding reports lane-owner authorisation. This capture does not silently
  elevate that assertion into an independently verified project-owner ruling.
- No model, source-use representation, synthetic-row placement or new dependency was
  selected by these capture edits. Historical test passes remain tied to their scope.

## Verification and preservation

Before edits, the existing helper reproduced 426 occurrences and 499 assertions,
matched document/source pins, and rejected stale annotations/unresolved evidence.
All 367 original capture files were preserved byte-for-byte in
`evidence/revisions/capture-r1.tar.gz`; its receipt includes content hashes.

Revision two has 465 domain records, 466 occurrences, 621 assertions and 215 authoring
modules. The selected 484 application/tool/golden source pins were not refreshed.
The helper reproduces the encoding, verifies the record index and counts, and rejects
broken index paths, stale annotations, unresolved evidence and an Outcome used where
a Deliverable is required. See `verification.json` for the exact input hashes.

No Rust or Python application test was run for this capture review. The README and
authoring files retain explicit limits: current-source schema acceptance, production
cutover, full semantic coverage and automatic warning execution are not established.
