# OperationWrites — STATE-AXIS REVIEW

**Review object:** 08702b3811ae332dceacd0982ccf052fdfccbde5, `proposals/operation-conditions/writes.gyld.py` draft  
**Baseline:** GARNS cfa8170, SRE aba4fdf, snapshot files and member diff  
**Date:** 2026-12-25  
**Axis:** Retained graph replay. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — three P2 findings. I pre-commit to GO on correction of P2-1 through P2-3 as specified.

## 0. Evidence base

Snapshot HEAD matched before and after. Read architecture index, operators graph clause, writes, `import.rs` diff, `import/insertions.rs` 1–158 and both operation-write tests. Ran Python `-B` export/import mutations against `test_native_operation_writes.py` SOURCE.

## Problem, requirement provenance, and scope

Owner requested three static fixes, both examples and review. Exact ownership, valid fields and duplicate exclusion belong to GARNS replay. Local importer corrections suffice. SRE evidence authorized, dependencies reference-only. No infrastructure prerequisites.

## 1. Findings

### [P2-1] Consumer constructor trusts its edge

`insertions.rs:109–120` accepted redirecting only `Entries` constructor path to added `MoreEntries` sharing its row. Replay selects another resource. Resolve consumer syntax independently and reject this mutation.

### [P2-2] Patch ignores destination fields

Lines 76–108 accepted changing patch label `n` to absent `z`. Source reports `E_MEMBER`. Validate labels against destination and reject this mutation.

### [P2-3] Local misses declaration conflicts

Lines 50–65 accepted renaming both `fresh` tokens to `Others`. Source reports `E_DUPLICATE`. Mirror visible-name checking and reject this mutation.

## 2. Invariant analysis

Valid graphs round-tripped. Erased local evidence failed closed.

## 3. Risks and next action

Add all three rejection tests and rerun replay. Runtime deferred.
