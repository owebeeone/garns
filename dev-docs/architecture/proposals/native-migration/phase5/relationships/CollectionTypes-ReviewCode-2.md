# CollectionTypes — CODE-AXIS REVIEW 2

**Review object:** GWZ 4a03186858cdba12cb7d120c76968fb4de4a49fc, GARNS 456d308684ad7c509ca882e85e3bbfda34bfb58c, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/collectiontypes.gyld.py`  
**Baseline:** GWZ 011da8a, GARNS 724ea75. Focused committed diffs since d7a9307 and bb919db.  
**Date:** 2026-12-22  
**Axis:** Code, interfaces and compatibility. Independent, adversarial, read-only. No reliance on the parallel review. Filed verbatim by the lane owner.

**Verdict: GO** — one local P2 closed. No new findings.

## 0. Evidence base

Verified both revisions at start and finish. Reviewed `CollectionTypes-RemPlan.md`, DRAFT, `native/resolver/src/resolved_graph/import.rs:1950–1980` and `tests/test_recursive_union.py:75–106`. Ran all six recursive tests against the isolated installed candidate. All passed.

## Problem, requirement provenance, and scope

Owner-authorized recursive collections require finite links and rejection of unguarded imported cycles. The previous importer skipped malformed union packs. Local validation and synthetic regression tests address the demonstrated bypass without changing transport, parser, dependencies, SQL or existing expectations.

## 1. Closure table

| Finding | Replay and evidence | Status |
|---|---|---|
| Code P2-1 | Published `type J = list[J] \| null`, replaced null with J, duplicated the union argument pack and set length to `"2"`. Import now raises `E_GRAPH_FORMAT: expected one union alternatives pack`. | Closed, local |

## 2. Invariant analysis

Reversed alternatives, an object-valued recursive declaration and a three-alternative union rejected the same mutation. Intact graphs round-tripped. Tests covered bare families, declaration identity, direct argument substitution, hidden list packs, generic checking, independent missing names and unguarded cycles.

## 3. Risks and next action

The amended full unit receipt was unavailable during review. Confirm broader gate receipts when merging verdicts. Generic publication and application parity remain separate limitations. This verdict covers the focused correction only.
