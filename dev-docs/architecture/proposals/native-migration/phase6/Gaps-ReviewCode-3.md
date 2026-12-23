# Gaps — CODE-AXIS REVIEW 3

**Review object:** Candidate gaps-q2, GWZ `5c4e5d33ea0e6982799c44abbf46948ec37b21ef`, garns `7fea13f3f6b1faaeaee5dcbc6f0359eb96a19b56`  
**Baseline:** GWZ `d4e1f99c2927e924cef73ea6a9c595111f128992`, garns `51eba30e2dc100744ac4eaf0992ad33462031161`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — three P2 failures within the existing qualified-selection provenance problem.

---

## 0. Evidence base

Verified tuples and pin twice. Read `git diff`, phase6 Gyld records, `Gaps-RemPlan-2.md`, publication 431–503,675–695 and import 1347–1366,2805–2826,3095–3103. Replayed candidate `clean/bin/python -IB` probes. All examples below passed strict checking and analysis.

## Problem, requirement provenance, and scope

Owner-requested qualified selection protection and `gaps.gyld.py` require valid alias round trips and redirect rejection. Native resolver, tests, Gyld and pin remain authorized. No dependency change justified.

## Prior-finding closure

| Finding | Replay |
|---|---|
| P2-3 | Single imported creation passes. Namespace collisions remain. |
| P2-4 | Both visibility orders and direct shared read pass. |
| P2-2 | Fixed intent still round-trips. |

## 1. Findings

### [P2-3] Import suffix loses namespace

`import.rs:2805–2826` drops the qualifier. Import files A and B as F and G. Each exports `create M as m` with public source S. Select `F.m.S` and `G.m.S` separately. Reimport rejects both-provider graph. Preserve file-qualified identity and test both redirects.

### [P2-5] Bound source and view aliases rejected

`publication.rs:678–692` supplies a marker but `import.rs:3098` excludes bound sources/views. In `selected_gaps.rs:49`, add `public alias app as alt` and select `alt.V`. Reimport reports redirected selection. Accept marker-validated sources/views and rerun alias and sibling controls.

### [P2-6] External fallback accepts wrong declaration

`import.rs:1357–1365` checks only module ownership when resolution fails. Export `alias m.S as X` and `alias m.T as Y` for two sources on m. Select `F.X` and `F.Y`. Changing only X’s path reference from S to T imports successfully. Require exact alias-target evidence and reject this mutation.

## 2. Invariant analysis

Direct selections, single imports, fixed identities and shared existential controls round-tripped.

## 3. Risks and next action

These are manifestations of existing lexical binding loss. Stop acceptance and resolve qualified-selection evidence before proceeding.
