# Inverse lookup — CODE-AXIS REVIEW 3

**Review object:** GARNS 9bbce3d64776d15a3cd5766da51953dc30271072, `phase5/relationships/lookup.gyld.py` draft  
**Baseline:** GARNS eeded967335f91e5c75cd8f698896b5fc6f69930, GWZ 5ad3566c050a47fb6347292ffc97c945b8df5de6. Both heads verified twice.  
**Date:** 2026-12-21  
**Axis:** Code and graph surface. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — zero findings.

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| Code P2-1 | Continue without row | Both spellings gave E_MEMBER, Children dependency, ambiguity for zero/one/two | Closed |
| State P2-1 | Require projection links | Stripped Rows.id and Rows.kids rejected | Closed |
| Code P2-2 | Remove name exemption | Matching Children and sibling kids alias corruptions rejected | Closed |
| State P2-2 | Explicit discriminator | Both bridge qualifiers restored, stripped xyz rejected | Closed |

## Changed-range analysis

Since 7b0d2e6, projection arm, regenerated bindings, writer, importer, tests and evidence replace spelling inference as planned. Existing arm numbers preserved. No new architectural cause.

## 0. Evidence base

Read graph API docs cold, both plans, four reports, investigation, verdict, diffs, navigation.rs 1–391, publication.rs 400–443 and import.rs 659–831, 1636–1724. Six assigned modules passed 90 tests.

## Problem, requirement provenance, and scope

Owner authorized correcting erroneous E_MEMBER for visible exact matches. Alias collisions demonstrated why spelling inference failed. Rust lookup and graph transport, bindings and tests suffice. No external prerequisite.

## 2. Invariant analysis

Four-file replay identified both creators. Private providers remained hidden, public aliases deduplicated. `from_documents` and `resolve_application_sources` retained Children and parent through JSON restoration. Damaged parameter, direction and type links failed import.

## 3. Risks and next action

Accept focused lookup only. External enumeration ordering remains separately blocked.
