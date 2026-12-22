# EdxDefaults — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/edxdefaults.gyld.py`, GWZ `1946ebdbcd43ded7a6f9ff2d745331a38be77655`, GARNS `f0da6692a3ee7f454e09bde65c6dc4d9331d6a3e`  
**Baseline:** GWZ `398e233`, GARNS `4747734`, committed diffs and `git show HEAD:`  
**Date:** 2026-12-23 AEDT  
**Axis:** Durable state and evidence integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — one P3, no blockers.

---

## 0. Evidence base

Both HEADs verified before and after. Read workspace instructions, architecture index, review-loop, draft, diffs, four pinned upstream sources at AUDIT ranges plus enterprise/models.py:192, and syntax, static, hist, reader and both final logs. Recomputed upstream, changed artifact and GWZ lock hashes. All matched.

## Problem, requirement provenance, and scope

Owner authorized tightening translated examples after strict checking exposed seven incompatible defaults. Local signature changes suffice. Only examples, evidence, Gyld and managed metadata changed. Compiler, providers, dependencies and upstream remain reference-only. No additional prerequisite.

## 1. Findings

### [P3-1] Site return excluded from citation

`openedx/AUDIT.md:110` cites 173–191. Reading those lines stops at `get_or_create`, omitting `return site.id` at 192. Extend through 192, refresh the audit digest and verify both returns within the cited range.

## 2. Invariant analysis

Both ordered text lists, two optional historical AutoFields, optional bounded honor mode and optional integers 5 and 86400 match storage. Ownership, invocation, optionality and live identities remain unchanged. Diagnostics fell 150→136, exactly seven per mode. Unrelated allowlist failures persisted at 33 and 359→360. No runtime writes introduced.

## 3. Risks and next action

Reader still reports 21 failures. Record focused acceptance only.
