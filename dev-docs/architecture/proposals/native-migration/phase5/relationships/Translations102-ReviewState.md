# Translations102 — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/translations102.gyld.py` and translation changes  
**Baseline:** GWZ d804b44..0358a43451a6b9e177b013b7fdd26bfcd57761b6, GARNS 1f6ce3e..ebd947cb361848e209527437773714a7e2038fe3. Verified both HEADs before and after.  
**Date:** 2026-12-22  
**Axis:** Durable evidence and relationship fidelity. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — zero in-scope findings.

## 0. Evidence base

Read both Gyld ledgers, committed diffs, inventories, mappings, `test_relationship_translations.py` lines 1–61 and `test_public_applications.py` lines 133–148. Compared SHA-256 against committed blobs. Logs `trtests`, `syntax`, `au`, `hafinal` show two regression passes, syntax success and three successful audits each. `log` totals 104 remaining diagnostics.

## Problem, requirement provenance, and scope

Owner authorized repairing D2–D4 translations, tests, documentation and evidence. Scalar carriers lost nominal targets and direct collections duplicated joins. Existing declarations and external contracts suffice. Compiler, dependencies, upstream sources and SQL remain untouched. No additional prerequisites.

## 2. Invariant analysis

Checked concrete one-to-one uniqueness, including OAuth nullable links, migration records, application access, Casbin and Silk. Tactical lines 5–25 and 2680–2706 preserve distinct endpoint roles, both profile traversal directions and unique pairs. Active memberships use selected users. All changed pins match. GWZ lock and marker agree. No runtime mutation added.

## 3. Risks and next action

Separate pre-existing local issue in `coverage.json` lines 197 and 200. Tactical `mesh_provider_inventory.py` and `select_inventory.py` hashes begin `d85fa221` and `9fba484c`, failing comprehensive accounting before audit. Both unchanged since baseline. Investigate provenance separately before repinning. Proceed to the compiler gate.
