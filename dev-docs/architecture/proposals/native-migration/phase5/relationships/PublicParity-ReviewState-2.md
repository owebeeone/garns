# PublicParity — STATE-AXIS REVIEW, ROUND 2

**Review object:** `phase5/relationships/parity.gyld.py` DRAFT, GARNS 5b97f9e82f4f3185fd0685523fd4c837710a1aa8, GWZ 4e627d148cae705156373a7f7eb8ecee01e847f1  
**Baseline:** GARNS 047f80f, GWZ 161c51a. Focused committed diffs since b7eeb82 and 369037d.  
**Date:** 2026-12-22  
**Axis:** Checked graph state and recovery integrity. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — both local State blockers closed. No new findings in the remediation.

## 0. Evidence base

Verified both SHAs at start and finish. Reviewed `PublicParity-RemPlan.md`, `runtime.rs:324–332`, `runtime/query.rs:44–56`, `import.rs:876–939` and `test_public_parity.py:80–116`. All seven installed-candidate public parity tests passed via isolated Python and runpy. Repeated original synthetic probes with two resources sharing Row and exercised `from_graph_json` directly.

## Problem, requirement provenance, and scope

The owner requested incremental historical parity. Successful publication must preserve query roots and recoverable graphs. Local resolver admission and importer identity checks address the demonstrated failures without changing parser, dependencies, SQL or existing expectations. Historical Python accepted `length`, so explicit deferral closes the inconsistent publication defect only.

## 1. Closure table

| Finding | Reproduction and result | Status |
|---|---|---|
| State P2-1 | `q(Rows:Text) {from Rows as r show r.id}` returns E_MEMBER in both reports and graph construction. | Closed |
| State P2-2 | `where length(r.id) == 4 show r.id` returns E_NATIVE_REPORT_UNSUPPORTED in both reports and graph construction. | Closed |
| Remediation identity check | Redirecting whole-row or direct projection resource and receiver to Others fails import with E_GRAPH_FORMAT. | Verified |

## 2. Invariant analysis

Rejected programs produce no graph for reimport. Intact whole-row, field projection and parameter comparison with a parameter-named label roundtrip unchanged. Redirecting the parameter remains rejected.

## 3. Risks and next action

Accept this focused correction. Unit and Rust logs were still progressing at inspection. Reader evidence retains 26 failures. Phase 5 remains open.
