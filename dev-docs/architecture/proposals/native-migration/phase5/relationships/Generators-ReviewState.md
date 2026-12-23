# Generators — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/generators.gyld.py`.
**Baseline:** GWZ 6eccdef..985549006fe8615c7f448c16385c178c552ea0b2, GARNS b5910bd..8826b239e2e0cd7a72418d33802e6ba3ae1a5963. Committed diffs, tuple verified twice.
**Date:** 2026-12-23
**Axis:** Reproducibility, evidence integrity and write boundaries. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — no findings.

## 0. Evidence base

Read generator diffs, `select_inventory.py:12–116`, `mesh_provider_inventory.py:14–213`, `test_inventory_generators.py:1–53` and the Gyld record. Focused replay passed. Independently hashed both committed scripts and checked all 201 artifact and 69 evidence entries against the committed index. Zero mismatches.

## Problem, requirement provenance, and scope

Owner authorized correcting obsolete generator syntax and CAPE instance selection, verifying reviewed outputs, updating checksums and rerunning tests. Changes remain confined to the two writers, evidence index, isolated regression and Gyld record. Generated artifacts, compiler, dependencies and external sources remain unchanged.

## 2. Invariant analysis

All 42 CAPE default selections identify `CapeApplication`. Each authority appears exactly twice across the two deployments. The regression generates both GARNS files in temporary directories and compares inventories and mappings against reviewed bytes, accounting explicitly for synthetic license evidence. Both updated hashes match committed script contents.

## 3. Risks and next action

Existing writers perform sequential file writes. Interrupted regeneration could leave mixed outputs. Continue using isolated replay and byte comparison before replacing reviewed artifacts. This pre-existing limitation does not block the requested repair. Confirm the running aggregate suite before broader acceptance.
