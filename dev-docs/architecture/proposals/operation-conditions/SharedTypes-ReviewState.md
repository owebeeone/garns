# SharedTypes — STATE-AXIS REVIEW

**Review object:** `shared-types.gyld.py` DRAFT and GARNS changes at `2d80e0a0e65edc5ee9b8b6a1f224561e626fb54c`
**Baseline:** GARNS `241b0d9`, member diff and snapshot files
**Date:** 2026-12-25 UTC
**Axis:** Independent, adversarial, read-only graph replay review. Peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings. I pre-commit to GO on closure of both.

## 0. Evidence base

`git rev-parse HEAD` matched before and after. Read architecture README, shared-types rules, operators graph gate, native diff, `test_native_shared_types.py` lines 1–142. Ran synthetic Python probes via `run-garns-tests`.

## Problem, requirement provenance, and scope

Owner requested cross-module identity and round trips after consumer-local lookup failed. GARNS publication, import, tests and evidence suffice. Dependencies remain reference-only.

## 1. Findings

### [P2-1] Replay assumes canonical spelling

`import/enums.rs:120–145` indexes literal paths. Import `common` as `C`, use `C.Shared.Stage` and `C.Shared.Stage.Ready`. Export succeeds, import returns `E_GRAPH_FORMAT`. Selecting `Shared as S` also fails. Preserve and replay alias ownership. Require byte-identical round trips for both.

### [P2-2] Destination type unchecked

`import.rs:1874–1879` permits redirecting `stage.declared_type` to `backup`’s `Other.Stage` while retaining `stage = Shared.Stage.Ready`. Import accepts incompatible nominal ownership. Replay destination compatibility and require rejection of this single-edge mutation.

## 2. Invariant analysis

Unaliased selection round-tripped identically.

## 3. Risks and next action

Repair both replay gaps and repeat mutation tests.
