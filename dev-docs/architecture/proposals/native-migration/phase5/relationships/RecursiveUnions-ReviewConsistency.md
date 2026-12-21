# RecursiveUnions — CONSISTENCY-AXIS REVIEW

**Review object:** GARNS f034a6c65b40a387c704bdf3a921b57a11f4eea2, `dev-docs/architecture/proposals/native-migration/phase5/relationships/recursiveunions.gyld.py`, DRAFT, 22 December 2026. Root b29d0459ab79a297992a4313b739324c48605c0b.  
**Baseline:** GWZ a75cecf and GARNS f1c3ebb via `git show` and `git diff`.  
**Date:** 22 December 2026  
**Axis:** Consistency against controlling records. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no findings for owner consideration of this draft.

---

## 0. Evidence base

Verified both revisions before and after inspection. Read workspace instructions, architecture index, draft lines 1–37, ConditionsVerdict, parity Evidence, QualityR3 Rule 5, AliasEquivalence, DepthPolicy, PhaseFourReview and OwnerApproval. Compared Python 554569b `templates.py` lines 36–55 and 378–405 with supplied bodies, h, conditions and unionprobe outputs. Inspected count.py without rerunning it.

## Problem, requirement provenance, and scope

The owner requests Python-first design review. Routing alone still rejects Python-accepted collection recursion and null alternatives. Architecture evidence alone changed. Product and dependencies remain reference-only. No infrastructure prerequisite emerged.

## 2. Invariant analysis

Removing guarded edges leaves `J | list[J]` cyclic and exposes nested independent loops. Forwarded identity and list wrappers differ after substitution. Changing bindings remain depth-bounded. Optional-only progress stays unresolved. The draft reserves stricter union rejection for owner approval and preserves direct-loop diagnostics.

## 3. Risks and next action

Lexical counts establish no resolved identities. Obtain the owner’s unguarded-union decision before enforcement.
