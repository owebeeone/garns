# DefaultArms — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/defaultarms.gyld.py` and implementation at GARNS 7a126d0a65af2d63d98c050c599ac1239bee653c, GWZ 84051fe779a27d254e82592dcbcc7df6fb011ea5.  
**Baseline:** GARNS 6c27902, GWZ ae7fab7. Committed diffs and `git show HEAD:`. Both HEADs verified before and after.  
**Date:** 2026-12-23  
**Axis:** State retention and fail-closed admission. Independent, adversarial, read-only. Peer-blind. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read workspace rules, architecture index, CarrierRules C1, DRAFT, `arms.rs` 1–278, `defaults.rs` 690–845, `library.rs` 680–750 and `test_default_arms.py` 1–53. Log `t` passed four tests. `scan` and `final` each contain 150 diagnostics. Ran isolated installed candidate probes.

## Problem, requirement provenance, and scope

Owner authorized exact union defaults and length-permitted blanks. The localized Rust proof addresses 30 reported failures. Unknown shapes must retain prior admission per DRAFT rules. No dependency or infrastructure prerequisite. Applications, parser, SQL and production Python remain untouched.

## 1. Findings

### [P2-1] Format restrictions disappear under intent admission

`defaults/arms.rs:170–201` projects formats directly to Text. With `format F:Text {max_bytes 1} intent B:F requires length($)<=2 record R {x:B default "ab"}`, check → analyze → check all succeed despite two bytes. `optional[B]` also succeeds. Direct `F` rejects. Decline this proof for unsupported format properties. Regress both wrappers with `"ab"` and `"é"`, retaining unrestricted-format blank success.

## 2. Invariant analysis

Constrained aliases and out-of-range numeric defaults remained rejected across repeated calls. No durable writes changed.

## 3. Risks and next action

Reverify format admission before acceptance. Full suites unconfirmed.
