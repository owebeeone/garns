# NativeFmt — CODE-AXIS REVIEW

**Review object:** GARNS `229648b..4b8de118e12e86260a46878cdac40b483e7a5c5d`, implementation candidate  
**Baseline:** GWZ `bd15f150be3eb49efa3e0bb70bf5e92642422494`, approved `implementation.gyld.py` at `d22693c`  
**Date:** 2026-12-23  
**Axis:** Interfaces, syntax and compatibility. Independent, adversarial, read-only. Parallel review unseen.

**Verdict: NO-GO** — two P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified both commits at entry and exit. Used `git show` and `git grep` across workspace rules, architecture index, formatter records, guide, CLI, binding, syntax modules and both test suites. No builds.

## Problem, requirement provenance, and scope

Owner requested opt-in formatting, unconditional `++` replacement and word-based wrapping. Both defects are local implementation errors. No architectural change, runtime gate, application edits or dependency changes required.

## 1. Findings

### [P2-1] Fixed modifier position misses valid defaults

`native/syntax/src/format/mod.rs:214–224` assumes `default` comes first. Grammar lines 98–105 allow `x:Text immutable default "…"`. Use 59 `a`s, one space and 60 `b`s. The formatter leaves avoidable overflow. Locate the direct default by modifier node. Test both orders for identical 60/60 splitting and stability.

### [P2-2] Leading whitespace qualifies as a word

`wrap.rs:13–18` accepts 60 leading spaces followed by 60 `a`s, producing a whitespace-only fragment. WordWrap requires breaks between words. Require a preceding word. Test this literal stays whole with overflow.

## 2. Invariant analysis

Grouping projection handles right-hand sums. Reparse checks layout and comment anchors. Batch validation precedes replacement.

## 3. Risks and next action

Correct both cases and rerun formatter regressions. Release verification remains deferred.
