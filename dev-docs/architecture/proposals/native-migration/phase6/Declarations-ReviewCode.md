# Declarations — CODE-AXIS REVIEW

**Review object:** GWZ `1a080a478022befa516994f0374d598c835fef2e`, garns `518600e53c27fe03e132453263b51f999685e52a`, Phase 6 checkpoint
**Baseline:** GWZ `a58f049269009baf53df505a0efa46effbc190a4`, garns `47e28905a32fa6a26b362f8ca561df518073489b` via `git show` and `git diff`
**Date:** 2026-12-23
**Axis:** Code. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings. I pre-commit to GO on a revision resolving both as specified.

---

## 0. Evidence base

Verified both tuples and pins twice. Read all six changed files, `DeclarationCoverage`, grammar 98–110 and `decl/src/cst.rs` 94–118. Probed candidate wheel in memory with `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner authorized 61 declaration differences, tests and review. Native checks, synthetic tests, evidence and pin suffice. Dependencies remain reference-only. No infrastructure prerequisites.

## 1. Findings

### [P2-1] Token modifiers evade bare-field admission

`library.rs:448–451` counts nodes, excluding tokens. In `simple_templates.rs`’s Host wrapper, both checks return 0 for

```garns
trait F[type T] {} specialize trait F[Text] {item:Text key optional} public alias Chosen=F[Text];
```

This admits unchecked forms beyond `declarations.gyld.py:7`. Reject direct modifier tokens. Test `optional`, `key`, `immutable` individually and combined against a bare positive control.

### [P2-2] Selected analysis erases open trait guards

`library.rs:1626–1644` suppresses previously retained obligations (baseline 1577–1597). In the same wrapper, use

```garns
trait F[value N:Integer] requires evaluate(N>0) {}
```

Library returns 3. Analysis returns 0 without obligations and checked publication succeeds despite no binding. Restore pending open trait guards per `declarations.gyld.py:6`. Correct `simple_templates.rs:35–68` to assert selected incompleteness and `E_INCOMPLETE` publication here.

## 2. Invariant analysis

False family guards failed across kinds. Applied trait publication remained unsupported.

## 3. Risks and next action

Rerun focused controls and differential after correction.
