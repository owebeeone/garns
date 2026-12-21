# Inverse lookup — CODE-AXIS REVIEW 4

**Review object:** GARNS 215a79ff55ab38b7d39ed0aa656e996d3769512b, `phase5/relationships/lookup.gyld.py` draft  
**Baseline:** GARNS 9bbce3d64776d15a3cd5766da51953dc30271072, GWZ 76737143efae13e92c28bae83f158d1f2f3c3196. Both heads verified twice.  
**Date:** 2026-12-21  
**Axis:** Code and graph surface. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — zero open findings.

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| Code P2-1 | Continue without row | Cardinality and dependency tests passed | Closed |
| State P2-1 | Require projection links | Both stripped projections rejected | Closed |
| Code P2-2 | Remove spelling inference | Collision mutations rejected | Closed |
| State P2-2 | Preserve aliases | Both bridge qualifiers restored, stripped xyz rejected | Closed |
| State P2-3 | Follow unnamed shares | Original replay returned p.Children live and restored, then ambiguity identifying p and second | Closed |

## Changed-range analysis

Local provider traversal, regression tests and evidence only. No transport change or new architectural cause.

## 0. Evidence base

Read `git diff 9bbce3d HEAD`, both round-three reports, Lookup-RemPlan-3, navigation.rs 48–224 and library.rs 392–398. Six assigned modules passed 91 tests on rebuilt extension.

## Problem, requirement provenance, and scope

Owner requires counting visible exact providers. Unnamed shares lack symbol entries. Local traversal using existing scheduling addresses silent misselection within authorized Rust scope. No external prerequisite.

## 2. Invariant analysis

Independent probes confirmed public nested shares supplied inverse matches. Private and protected external shares stayed hidden.

## 3. Risks and next action

Accept focused lookup only. Separately investigate ordinary `F.y.Children` returning E_MEMBER when Y publicly shares x and X publicly shares p. The inverse succeeds, so this does not block the correction. Enumeration ordering remains separately blocked.
