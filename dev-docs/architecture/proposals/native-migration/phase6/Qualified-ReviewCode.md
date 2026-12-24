# Qualified ownership — CODE-AXIS REVIEW

**Review object:** Candidate GWZ `277d06286d96611ce379e1f83e2913b28b543ffa`, garns `8bd2c31fa5683b4a315a431d7955a870fa8dbdcb`  
**Baseline:** GWZ `02313b9e77aad4816ab02120c50572e8f7c2a0e6`, garns `cc477fe60ad3745dc3ff7a42e2980021ff90136a`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code, compatibility and scope. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — One P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Verified immutable tuples and pin twice. Read complete `git diff`, both prior Gaps reviews, `gapverdict.gyld.py`, ownership records, `publication.rs:640–726`, `import.rs:1135–1240,1330–1375,3133–3150`, `selected_gaps.rs:161–188` and `selected_ownership.rs`. Inspected installed CLI help and ran in-memory wheel probes using `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner authorized qualified-provider repair, synthetic tests, Gyld and GWZ pin. Equal creation prefixes previously allowed provider substitution. The existing graph supports independent receiver evidence without dependency, schema or CLI changes. Replacing unrelated historical authority exceeds that mandate.

## 1. Findings

### [P2-1] New record displaces the earlier ownership decision

`phase6/ownership.gyld.py:1–13` replaces the 22-case scope and evidence. Follow `ownershipverdict.gyld.py:1` through `ownershiprepair.gyld.py:1` to reach an unrelated decision. This silently retargets canonical evidence contrary to root `AGENTS.md`. Restore the baseline file byte-for-byte. Give the qualified record and reviews distinct filenames. Verify the historical chain and review files remain unchanged and the new record links to the gaps hold.

## 2. Invariant analysis

Prior P2-7 and P2-10 closed. Both directions rejected independent head, label, terminal and parent swaps. Distinct files, same-file modules, repeated identical instantiation, generic bindings, cross-file inheritance and exported aliases passed strict checking, analysis and JSON round-trip with exercised sources.

## 3. Risks and next action

Coordinated receiver swaps between indistinguishable instances remain possible as documented. Older qualified graphs need republication. Repair the record collision before acceptance.
