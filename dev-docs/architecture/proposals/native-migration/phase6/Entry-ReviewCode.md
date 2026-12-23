# RetirementEntry — CODE-AXIS REVIEW

**Review object:** DRAFT `phase6/entry.gyld.py` at GARNS `1e0cb4e899d9639c387279d7d5223f8a8c23e0d8`, GWZ `cf0ab36deb612bffb97bbdae621a192b025758db`  
**Baseline:** GARNS `f88e5cd`, GWZ `ee1052e`, via `git diff`  
**Date:** 2026-12-23  
**Axis:** Consumer equivalence and import enforcement. Independent, adversarial, read-only. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2. I pre-commit to GO on closure of P2-1 as specified.

## 0. Evidence base

Verified both revisions and proposal digest before and after. Reviewed the full member delta, Retirement, Review and Switch GO. Logs passed 1,432 unit, seven corpus, 533 route, three boundary and two Rust tests.

## Problem, requirement provenance, and scope

The owner authorized Phase 6. Legacy test dependencies impede deletion. Tests, audit tooling, evidence and GWZ pin stayed within scope. Product, grammar, formatter and dependencies remain untouched. A local scanner correction suffices.

## 1. Findings

### [P2-1] Literal `__import__` bypasses consumer enforcement

`tools/check_native_boundary.py:45–56` ignores `fromlist` and `level`, violating `Inventory.boundary`’s literal-loader coverage. In isolated candidate Python, this loaded previously absent `garns.frontend` and returned `Resolver`. Filtering `imports` through `retired` returned `[]` for `garns/resolved_graph/check.py`.

```python
__import__("garns", fromlist=("frontend",)).frontend.Resolver
```

Resolve literal positional and keyword `fromlist` and relative `level` for builtin loaders. Require source and wheel controls to flag both forms, including `__import__("frontend", globals(), locals(), (), 2)` from that path.

## 2. Invariant analysis

Rust checks both conversion directions, reversed bindings, action kind, reversed optionality and private visibility. Named inheritance retains its oracle. Blocked and checked mappings remain distinct.

## 3. Risks and next action

Recheck scanner controls. Keep deletion suspended pending recorded parity and audit dispositions.
