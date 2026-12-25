# Operation writes — Code-axis review, round 2

**Review object:** `3bf8dd4a5025aefbcbe91bf1bf25c38cdec15e76`, `operation-conditions/writes.gyld.py` (draft)  
**Baseline:** GARNS `cfa8170`, SRE `aba4fdf`, previous snapshot `08702b3`  
**Date:** 2026-12-25  
**Axis:** Graph compatibility and identity resolution. Independent, adversarial, read-only. Filed verbatim by lane owner.

**Verdict: GO** — Both prior P2 findings closed. No new findings in the scoped diff.

## 0. Evidence base

Snapshot HEAD matched before and after. Read `git show HEAD`, `import/insertions.rs:25–198`, `test_native_operation_writes.py:13–68`, the draft and merged remediation plan. Replayed synthetic cases against the rebuilt release using Python resolution and JSON import.

## Problem, requirement provenance, and scope

The owner requested closing three static write diagnostics, rerunning both examples and independent review. The draft requires exact selected identities and focused graph round trips. Local importer corrections and regression tests address demonstrated failures within scope. No new prerequisites or dependency changes.

## 1. Closure table

| Finding | Result | Evidence |
|---|---|---|
| P2-1 | Closed | Redirecting `Entries` to same-row `More` failed with `E_GRAPH_FORMAT` for local, qualified and nested consumers. |
| P2-2 | Closed | `detail.account = fresh` exported and reimported byte-for-byte. |

## 2. Invariant analysis

Local and qualified constructors retained identical JSON. Unknown related patch fields failed import. A binding colliding with a declaration in its own component failed, while a name belonging only to another component remained available.

## 3. Risks and next action

Full examples were outside this focused replay. Accept the Code-axis corrections.
