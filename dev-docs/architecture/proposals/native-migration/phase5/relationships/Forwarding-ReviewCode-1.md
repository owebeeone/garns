# Forwarding — CODE-AXIS REVIEW

**Review object:** GARNS `18f8333046a0d0cfc3d794d3ca8188b71182506c`, `phase5/relationships/forwarding.gyld.py` DRAFT, 2026-12-21  
**Baseline:** GWZ `c6a6ccde1ffbbb067fe94ac242cc5f0dbe3222d7`, GARNS `05e6f53f1f3d80aa02c17522afeaf57d7981d82f`. Read root files and `git diff`. Both heads verified before and after.  
**Date:** 2026-12-21  
**Axis:** Code and graph surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings.

---

## 0. Evidence base

Read graph `__init__.py` and `api.py` cold, workspace instructions, architecture index, forwarding and both relationship verdicts, variadic result, LanguageH1 lines 15–46, December DiagnosticCompatibility, rules T-L006/D-23/DR-8, reviews.tsv:927 and capture, review.py, variadic.py, switch.py:1–57 and test_switch_goldens.py:108–135. All ten `test_switch_goldens` tests passed. In-memory projection verified 831→834→835. Exercised all six public root permutations live and imported.

## Problem, requirement provenance, and scope

Owner requested Switch gap reconciliation. The historical bracket-only error lacks D-23 provenance. LanguageH1 and the owner’s forwarding ruling justify correcting this expectation while preserving DR-8 comparison. Local evidence and regression changes suffice. Original captures, adjudications, production interfaces, inverse ordering and external dependencies remain untouched. No new prerequisites.

## 2. Invariant analysis

Direct applies Store’s Integer default. Good explicitly applies Store before capture. Both resolve to Uses. Only Bad fails because capture preserves the family. Every permutation reproduced `E_ARGUMENT_KIND`, actionable `Store[]`, `/p/main.garns` 4:122 and ordered Test, Bad, M, Store, Xs, forwarding origins 4:1, 4:102, 2:13, 1:1, 3:16, 3:51. Import preserved these facts. No interface changes.

## 3. Risks and next action

Read-only review excluded building the replay runner. Confirm full replay before counting row 927. The remaining 151 gaps and broader Switch decision stay separate.
