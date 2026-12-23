# NativeFmt — STATE-AXIS REVIEW

**Review object:** GARNS `229648b..4b8de118e12e86260a46878cdac40b483e7a5c5d`, implementation candidate  
**Baseline:** GWZ `bd15f150be3eb49efa3e0bb70bf5e92642422494`, GARNS as above, immutable `git show`  
**Date:** 2026-12-23  
**Axis:** Write recovery and comment preservation. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — One P1 and one P2. I pre-commit to GO upon resolving both as specified.

---

## 0. Evidence base

Both commits verified with `git rev-parse` at entry and exit. Inspected workspace rules, architecture index, formatter plans and verdicts, `_fmt.py:35–177`, syntax `format/mod.rs:34–449`, `layout.rs:65–223`, CLI and native tests. No execution.

## Problem, requirement provenance, and scope

Owner authorized opt-in formatting and unconditional operator replacement. Approved `d22693c` M3/M5 require explicit targets and partial-write reporting. Both defects are local CLI implementation errors. No architectural, dependency or migration changes needed.

## 1. Findings

### [P1-1] Empty argument redirects writes

`garns/_fmt.py:57–61` substitutes `<stdin>` for `""` but opens it as a path. On POSIX, create `<stdin>` containing `module M{}` and invoke `fmt --write ''`. It replaces an unrequested file. Reserve the label for `None`. Regression must return 2 and preserve that file.

### [P2-1] Interruption loses replacement accounting

`_fmt.py:104–116,173` misses `KeyboardInterrupt`. Inject it before the second rename. The first replacement persists without M5’s recovery report. Handle interruption across commit and bookkeeping, reconciling uncertain rename outcomes. Test interruptions immediately before and after rename against actual paths and cleanup.

## 2. Invariant analysis

Batch validation precedes staging. Duplicate identities and changed originals fail closed. Comment guards reject ambiguous LF absorption.

## 3. Risks and next action

The documented final rename race remains. Correct both CLI defects and rerun recovery tests.
