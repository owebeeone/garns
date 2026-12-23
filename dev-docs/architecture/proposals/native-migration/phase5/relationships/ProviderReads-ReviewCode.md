# ProviderReads — Code-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/providerreads.gyld.py`, GWZ `095f3952b9ae7deccecde818d98ccbf769068435`, GARNS `5795e19f3c3cc4633cf0363116fe2e906608f0a6`.
**Baseline:** GWZ `8baaac8`, GARNS `e4a0dd0`, committed diffs.
**Date:** 2026-12-23
**Axis:** Independent, adversarial, read-only Code review. Parallel axis unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO upon verified closure.

## 0. Evidence base

Verified both HEADs before and after. Inspected changed files, selected traversal and Python reference dependency collection. Installed-release probes exercised both modes and v2 validation. Focused log passed 20 tests.

## Problem, requirement provenance, and scope

The owner authorized context-read publication and verification. ProviderReads requires the provider in direct and transitive dependencies. Native reporting and synthetic tests fit scope. No external prerequisites.

## 1. Findings

### [P2-1] Selected traversal drops provider dependencies

`analysis.rs:688–693` calls `call_sites` before `visit` initializes the read at `library.rs:590`. Consequently `report.rs:67–69` silently returns when `calls.rs:1205` records the provider.

Place `signature Lookup {function lookup(key:Text):Text} requires context service:Lookup query read(key:Text) {show service.lookup(key)}` in a selected world. Library checking records service. Analysis completes with empty direct and closure lists and `fully_instantiated=false`.

Initialize the selected read before recording dependencies or defer insertion. Extend the existing equal-instance test to selected analysis and assert distinct provider references in both lists.

## 2. Invariant analysis

Library reporting preserved equal-argument instance identities and left the generic definition open. Both reports passed structural v2 validation despite the semantic omission.

## 3. Risks and next action

Correct traversal ordering and repeat both-mode verification.
