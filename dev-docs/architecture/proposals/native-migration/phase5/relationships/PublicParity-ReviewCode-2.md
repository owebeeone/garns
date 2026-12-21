# PublicParity — CODE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/parity.gyld.py` at GARNS 5b97f9e82f4f3185fd0685523fd4c837710a1aa8, GWZ 4e627d148cae705156373a7f7eb8ecee01e847f1  
**Baseline:** GARNS 047f80f, GWZ 161c51a. Focused committed diffs from b7eeb82 and 369037d.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only and peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — all three local P2 findings closed. No new blocking findings.

## 0. Evidence base

Verified both HEADs at start and finish. Reviewed `PublicParity-RemPlan.md`, runtime.rs:324–330, runtime/query.rs:44–56, import.rs:876–938 and test_public_parity.py:81–116 against the original draft and implementation verdict. Ran all seven focused tests through isolated installed Python with bytecode disabled. All passed. Independently exercised original counterexamples and direct `from_graph_json` imports. Supplied installed and unit logs report 201 and 1,181 passes. Rust log was still running when inspected.

## Problem, requirement provenance, and scope

Owner-directed historical parity requires coherent checked and reimported results. Local admission checks prevent successful publication of unsupported expressions. The importer now enforces selected-resource identity directly. These changes remain within the authorized native compiler and synthetic test boundary. No parser, SQL, dependency or infrastructure changes were necessary.

## 1. Prior-finding closure

| ID | Reproduction and result | Disposition |
|---|---|---|
| P2-1 | `q(Rows:Text)` with `from Rows as r where r.id == Rows show r.id` returns E_MEMBER in both reports and blocks graph publication. | Closed |
| P2-2 | `where length(r.id) == 1 show r.id` returns E_NATIVE_REPORT_UNSUPPORTED in both reports and blocks publication. | Closed |
| P2-3 | Redirecting `show r` to Others over the same Row fails import with E_GRAPH_FORMAT. | Closed |

## 2. Invariant analysis

Intact graphs round-tripped byte-for-byte. Separately redirecting both resource and receiver for each projection in the filter, labelled output and ordering also failed import with the expected resource mismatch.

## 3. Risks and next action

Historical `length` support remains deferred. Reader evidence still reports 26 failures. Record focused acceptance and continue parity work before Phase 5 exit.
