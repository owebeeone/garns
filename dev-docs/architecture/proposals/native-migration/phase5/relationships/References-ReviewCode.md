# References — CODE-AXIS REVIEW

**Review object:** GARNS 6f955dc21f60b71a1616d214932821a2f5912101, GWZ 1c2dbbbc8e04694c3ca2e5626cf2c82195c89b97, DRAFT `phase5/relationships/references.gyld.py`, 2026-12-22  
**Baseline:** GARNS 69362c4, GWZ d8a6925 via `git diff`, historical GARNS 554569b via `git show`.  
**Date:** 2026-12-22  
**Axis:** Code, interfaces and source fidelity. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision that resolves P2-1 as specified.

---

## 0. Evidence base

Verified both HEADs before and after inspection. Read workspace rules, architecture index, DRAFT, Switch report reproduction, resolver diff, `analysis/references.rs` 1–492, `navigation.rs` 300–424, historical `frontend/references.py` 1–240, `collection_types.py` 12–44 and `model.py` 86–98. Installed and unit logs report 182 and 1,161 passes. Ran all four in-memory `test_reference_report.py` cases and synthetic installed-release probes with `-I -B`.

## Problem, requirement provenance, and scope

The owner requested restoration of missing metadata and grouping. Atomic writes exposed duplicate consumer edges and unstable handles. Selected Rust analysis can publish these facts locally. Tests and evidence fit authorization. Parser, dependencies and backend remain reference-only. No infrastructure prerequisite or scope expansion is justified.

## 1. Findings

### [P2-1] Direct field projection attributes the relation access to the field

`analysis/navigation.rs:403–420` passes the entire path to `references.rs:9–22`, which takes the last dot. Using test constants, analyze `DATA[:-2] + ' query read() {select {Rows\n.id}}} world App {create Data[Text] as d}' + ROOT`. Analysis completes, but the Rows edge reports 2:1 instead of 1:121. Likewise `d.Rows.id` points to `.id` instead of `.Rows`. This violates the DRAFT’s first authored use requirement for an existing edge. Capture the resolved relation prefix position for direct projections, preserving inverse navigation semantics. Assert both multiline and qualified cases.

## 2. Invariant analysis

Digest reconstruction, owner links, nested applications, repeated writes, distinct instances and Unicode file identities survived probes.

## 3. Risks and next action

Correct projection locations and rerun focused review. Full census and Switch acceptance remain open.
