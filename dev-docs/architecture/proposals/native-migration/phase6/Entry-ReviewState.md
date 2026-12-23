# RetirementEntry — STATE-AXIS REVIEW

**Review object:** DRAFT `native-migration/phase6/entry.gyld.py` at GARNS `1e0cb4e899d9639c387279d7d5223f8a8c23e0d8`, GWZ `cf0ab36deb612bffb97bbdae621a192b025758db`  
**Baseline:** GARNS `f88e5cda108dfbe9c015f4f07fd76d95b09f3658`, GWZ `ee1052e1a088bfeef2820ba106968dc321bfff42`, via `git diff`  
**Date:** 2026-12-23  
**Axis:** Fail-closed migration evidence. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Both pins and proposal hash stable at start and end. Read Review, Retirement, Switch GO, entry, test/tool delta and `corpus_captures.rs` 1–245. Logs passed 1,432 unit, 533 routes, seven public, three boundary and two Rust tests.

## Problem, requirement provenance, and scope

Owner authorized Phase 6. Replace private Python consumers while preserving assertions. Only tests, tooling, evidence and GWZ pin changed. Product, grammar, formatter and dependencies remain reference-only. Local scanner correction suffices.

## 1. Findings

### [P2-1] Literal `__import__` edges escape detection

`tools/check_native_boundary.py:45–56` ignores `fromlist` and `level`, violating Inventory.boundary’s literal-loader check. In-memory `garns/check.py` with package initializer yielded empty consumers-only findings for both calls. Isolated installed Python loaded `garns.frontend`.

```python
__import__("garns", fromlist=["frontend"])
__import__("frontend", globals(), locals(), ["Resolver"], 1)
```

Resolve literal positional and keyword levels and fromlist children for builtin loaders, including aliases. Require both controls to fail source and wheel scans.

## 2. Invariant analysis

Swapped bindings and reversed optionality exercise both Rust replacements. Blocked inheritance tests retain their oracle. No new persistent writes.

## 3. Risks and next action

Repair and rerun boundary controls. Preserve deletion hold pending parity and audit disposition.
