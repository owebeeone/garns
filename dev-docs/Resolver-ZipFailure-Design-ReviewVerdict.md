# Canonical zip-failure design — review verdict

Status: **accepted at GARNS `440f704ae90c1d085a0f0dcb087783811f5eed6b`, workspace `b4d5fffdc352b803dd8097fe9ad8f2505e606868`, reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`, after `Resolver-ZipFailure-Design-ReviewConsistency.md` and `Resolver-ZipFailure-Design-ReviewSafety.md` both reported GO. This accepts the design only.**

## Scope and authority

The operator authorized reviewing the proposed retained pack-length/shape-proof design after the old implementation object's architectural stop. This is a new documentation-only object; it neither resets the old implementation's remediation counter nor silently resumes source work. Editable components were GARNS developer documents and GWZ checkpoint metadata. Rust sources/tests, Taut, parser, grammar, dependencies, phase-three consumers, push and release remained reference-only.

The original implementation remains NO-GO. Its enabled ownership regression is unchanged and has not been rerun or represented as passing during this task. Design acceptance does not close State P2-2 / corresponding Code P2-2 or certify runtime behavior.

## Verdict merge and ledger

| Round | Reviewed GARNS revision | Consistency | Safety | Result |
| --- | --- | --- | --- | --- |
| 1 | `440f704a` | GO; zero P0–P3 | GO; zero P0–P3 | Design accepted; no remediation required. |

Two fresh peer-blind reviewers inspected the same settled design and supporting implementation as reference. Both verified all three repository HEADs before and after review. They ran no builds/tests, wrote no files and did not consult the current peer report. Their complete reports are filed verbatim. Prompts were generated from the canonical review-loop template and are filed alongside them. Both independently checked problem provenance and component-level authority.

Findings by discovery phase: zero design findings; zero escaped design defects established by this review. This is not a guarantee of absence. No blind-discovery claim is made for the previously supplied implementation counterexample.

## Accepted design responsibilities

- Retain every participating concrete pack's length and separate input-relative Shape proof for one failed zip operation. Deduplicate using existing lexical planner identity, not equal pack contents. Preserve operation identity and diagnostic origin.
- Carry an exhaustive structured failure cause through source answers, canonical records and transparent projections. Keep local evidence distinct from canonical recipes. A legacy evidence union or diagnostic-only adapter cannot silently replace the structure.
- Classify at an owning semantic boundary after projection, using the appropriate permission basis before extra probe decoration. Different fixed lengths require Hard; otherwise existing permitted-rejection rules apply. Preserve ordinary failure behavior, successful lexical interfaces, D-25 and hard boundaries.
- Keep one canonical alias producer. Use immutable shared facts and lazy forwarding views, with all projection/metadata work counted under unchanged growth limits.
- Preserve pending behavior, mandatory sibling checks, resource retirement, diagnostic codes/positions, and graph JSON. No Taut/schema/API change is proposed.

## Evidence and limits

The design-only enumeration checked 55,608 mismatching assignments for 2–6 packs, lengths 0–2 and every Boolean eligibility mask. The fixed-length scan agreed with the independent all-unequal-pairs predicate. Both reviewers independently checked the rule's reasoning and its scope limits. This is abstract mathematical evidence only: it does not verify actual projected permissions, carrier completeness, runtime complexity or implementation closure.

Both reviews examined the actual selected-pair loss, current alias storage/projection, partial planner, token decoration and carrier seams. They found no design violation against the controlling causal requirements. Residual implementation risks are loss in diagnostic-only adapters, incorrect permission reconstruction, premature caching and repeated proof traversal. The design makes their tests and measurements explicit acceptance gates.

Verification for this documentation task: the only implementation-tree comparison is read-only; `git diff 18d714c -- native` is empty. No implementation or generated file changed. The accepted design body remains the reviewed text; its later status marker and this verdict are evidence-only updates.

## Next authorized decision

Present the accepted design to the operator. The next implementation task must be explicitly authorized or confirmed, then inventory all carriers, introduce typed structured transport, preserve facts through alias projection, use the single caller classifier, and pass the design's ownership/sharing/pending/resource/growth gates. No implementation, push or release is performed by this review task.

Process: `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`. No additional agents or review axes were dispatched. The final evidence checkpoint may advance HEADs; it changes documentation and GWZ metadata only, and does not alter the reviewed implementation tree.
