# Generators — Code-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/generators.gyld.py`, GWZ `985549006fe8615c7f448c16385c178c552ea0b2`, GARNS `8826b239e2e0cd7a72418d33802e6ba3ae1a5963`.
**Baseline:** GWZ `6eccdef`, GARNS `b5910bd`, committed diffs.
**Date:** 2026-12-23
**Axis:** Independent, adversarial, read-only Code review. Parallel axis unseen. Filed verbatim by lane owner.

**Verdict: GO** — no findings.

## 0. Evidence base

Verified both HEADs before and after. Read both generators, `test_inventory_generators.py:1–53`, DRAFT and evidence-index changes. Focused replay log passed. Independently replayed both generators twice using in-memory file substitutes and synthetic license evidence.

## Problem, requirement provenance, and scope

The owner authorized restoring generator reproducibility and updating checksums. Obsolete MeshCentral syntax and CAPE world references diverged from reviewed outputs. Local generator corrections address both discrepancies. Changes remain confined to generators, current evidence hashes, regression coverage and documentation. Reviewed outputs, external inputs, dependencies and compiler remain unchanged.

## 1. Invariant analysis

Both replay passes reproduced six expected files byte-for-byte after substituting the synthetic license digest. All 26 indexed Tactical RMM and CAPE artifacts matched their recorded hashes. The two committed generator hashes matched independently computed SHA-256 values.

All 42 distinct CAPE resource mappings reference `CapeApplication` and appear under the expected authority in both deployments. The PostgreSQL deployment retains SQLite for web storage.

## 2. Risks and next action

The synthetic regression verifies replay from reviewed inventories. Independent upstream discovery remains outside scope. Proceed to aggregate verification.
