# Inverse lookup — CODE-AXIS REVIEW

**Review object:** GARNS 449cd061eb16c7c4798d1624e6aaeb6593153f71, `phase5/relationships/lookup.gyld.py`, draft  
**Baseline:** GARNS eeded967335f91e5c75cd8f698896b5fc6f69930, GWZ 761a00a22b747ad50963b6b513dbad332406d618, `git diff` and working files. Both heads verified twice.  
**Date:** 2026-12-21  
**Axis:** Code and graph surface. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## 0. Evidence base

Read graph API docs cold, exercised `from_documents`, `resolve_application_sources` and `from_graph_json`. Reviewed navigation.rs 1–394, publication.rs 400–433, import.rs 659–795 and 1636–1718, tests and relationship investigation/verdict. All 87 prescribed unittest cases passed.

## Problem, requirement provenance, and scope

Owner requires visible exact-endpoint lookup after ordinary field precedence. FRONTEND_STRUCTURE.md 76–85 and historical resolver support this. Rust analysis, publication, import and tests are authorized. No dependency, parser, ordering or backend changes needed for the lookup correction.

## 1. Findings

### [P2-1] Missing row terminates inverse search

`build/library/analysis/navigation.rs:319` requires a record even to search incoming relationships. In `test_inverse_lookup` use `“world App {public resource Rows {identity Text} ” + CHILD + READ + “}” + ROOT` with ordinary Python quotes. Both check and analyze return `E_MEMBER`. Replacing READ with `query q(p:identity[Rows]){select {p.kids}}` gives `E_NAME`. Historical Python accepts both. Rust accepts declarations alone. A concrete endpoint has one visible match. Treat absent row as no direct field and continue inverse search. Test both spellings and dependency, plus zero and two matches.

## 2. Invariant analysis

Four-file replay correctly reported ambiguity. Alias, private provider, distinct instance, field precedence and damaged-link tests passed.

## 3. Risks and next action

Correct P2-1 locally. Typed-identity publication already fails without queries (`E_GRAPH_UNSUPPORTED`). Track separately alongside the existing ordering hold.
