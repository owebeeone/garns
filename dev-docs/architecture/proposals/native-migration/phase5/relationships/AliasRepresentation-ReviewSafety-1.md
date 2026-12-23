# AliasRepresentation — SAFETY-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/aliasrepresentation.gyld.py` at GARNS `e05f3406922e822a41ad20d589f796188cf78fd6`, GWZ `96302cc169eb319595f078a3210f7242b60668b3`  
**Baseline:** GARNS `c9b2395`, GWZ `008bccd`. Committed diff and source inspection.  
**Date:** 2026-12-23  
**Axis:** Publication, malformed imports and identity safety. Independent, adversarial, read-only. No reliance on the parallel review. Filed verbatim by the lane owner.

**Verdict: GO** — one P3 coverage finding.

---

## 0. Evidence base

Both HEADs verified unchanged before and after. Read workspace and member instructions, architecture index, review-loop, Switch/Review, result Authority, checkpoint, report/read/performance rulings, routes G/B/J and committed README. Inspected kernel `terms.rs` 73–157, `store.rs` 222–240, graph `build/library/aliases.rs` 1–151, `build/publication.rs` 182–260, `import.rs` 49–103, 203–225, 1498–1564, 3632–3700 and `text.rs` 580–683. No builds.

## Problem, requirement provenance, and scope

Owner requested design review against five R12 failures. Switch requires sharing, structural validation and round trips. Import relaxation alone leaves four publication failures. Existing alias references, environments and contextual IDs support the proposed graph-local remedy. Architecture and review evidence only. Product, tests and dependencies remain reference-only. No infrastructure prerequisite.

## 1. Findings

### [P3-1] Missing identity-cycle control

`Criteria.one`, `Representation.traversal/import_rules`. Redirect `Same[T]`’s argument to itself while retaining T as target. Existing import cycle validation skips alias arguments, whereas portable identity construction rejects this dependency. The target-cycle test misses the distinction. Explicitly test rejection before access with `E_GRAPH_FORMAT`, retaining legal guarded records.

## 2. Invariant analysis

C1 (Code/State 1) separates live formal proof from structural parameter acceptance. C2 (Code 2) independently schedules unused and reordered actuals. C3 (Code 3) protects grouping and both union orders. C4 (Code 4) traverses symbolic packs without guessing selection. C5 (State 2) keys sharing by provider, binder and arguments, excluding consumer order. Imported sharing checks supplement cached-byte reserialization.

## 3. Risks and next action

Record P3 for future verification. Missing provenance requires explicit disposition. All five product issues and Phase 5 remain open.

## Safety addendum — P3-1

**Design verdict remains GO.** Both pinned HEADs remained unchanged. The supplied probe confirms a current importer defect. `Representation.traversal` already requires identity-cycle detection. The draft’s gap is explicit import coverage.

**Closure control:** Export `x:Same[Integer]`, redirect its sole argument to the alias itself, and preserve `alias_target = Integer`. Require `from_graph_json` to reject with `E_GRAPH_FORMAT` before exposing any view. Retain successful unmodified reimport and guarded recursive records. Record the confirmed product defect separately for Phase 5 disposition.
