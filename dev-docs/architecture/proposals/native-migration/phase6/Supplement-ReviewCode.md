# Supplement — CODE-AXIS REVIEW

**Review object:** GWZ `3e9385d35fec02ae0f79b7dec2fcbab7acea1301`, garns `3084cf3bc5d85b9b65c3bf0c569582e4b0db5709`, candidate  
**Baseline:** GWZ `ca0a7fd99b5d431400b81744387a091842f627fc`, garns `3cbdc984f095261cc2890635732a2010ceb1adc8`, via git diff/show  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings. I pre-commit to GO on a revision resolving both as specified.

---

## 0. Evidence base

Verified both tuples and pin before and after. Read workspace instructions, architecture index, review-loop, Supplement, SelectedPass, QualifiedVerdict, all changed hunks, `selected_extended.rs:1–165` and `extended.rs:1–454`. Probed the installed candidate with `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner authorized eleven selected compiler gaps after qualified ownership repair. Native analysis, graph publication/import, tests, Gyld and pin stayed within scope. Local binding corrections suffice. Grammar, Python, applications, SQL and dependencies remain reference-only.

## 1. Findings

### [P2-1] Publication captures unrelated module declarations

`build/publication.rs:906–916,970–971`, `extended.rs:85–100`. Insert `public record x {n:Text}` inside 50.1’s module. Strict check and analysis succeed. Publication links the `every` variable to record `x`, then import fails `unbound predicate element`. Analogous collisions with `kind`, `item`, `receipt` fail reimport in 79.1, 83.1/2, 85.2. `original`, `name`, `id` break publication in 74.1, 75.1, 81.1 respectively. Give checked local and field bindings precedence over fallback lookup. Require exact round trips for all collisions.

### [P2-2] Import accepts invented input references

`extended.rs:102–112,353–414`, `import.rs:930–935`. In 85.2 change only `input.value`’s expression from `view="structural"` to `view="name"` with `name_details.referenced_declaration.ref` pointing to Work. Import and export succeed. Likewise 83.1 `input.values` → R and 81.1 `attempts_remaining` → Q. These fabricate dependencies without rewriting syntax. Enforce expected structural or locally bound paths and reject all three mutations.

## 2. Invariant analysis

Eleven positives, eleven negatives, three exercised controls and repeated-instance round trips behaved as specified. All 28 existing name-edge substitutions failed. Additional incompatible element, filter, task and workflow types failed.

## 3. Risks and next action

Existing substitutions miss fabricated edges. Remediate both findings together and replay the controls. Phase exit remains separate.
