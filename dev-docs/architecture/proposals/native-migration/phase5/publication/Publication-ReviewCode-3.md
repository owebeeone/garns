# GARNS Phase 5 publication — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/publication/result.gyld.py`, DRAFT  
**Baseline:** GWZ `b3d801d90def59f7b56811cb93041fea118f1f5f`, GARNS `501d2ce2f0ef2222ed5237df0c28e9e63c08bbd7..9b6b861524b68cf52d70b2a1e5a830a2934b7323`. Verified before and after.  
**Date:** 20 December 2026  
**Axis:** Code. Independent, adversarial, peer-blind, read-only.

**Verdict: GO** — focused publication correction. No open Code findings.

## Surface

Rechecked committed README and four help screens. Simulated maturin build, uv install, analyze, proposal removal and uninstall. README supplies installation instructions. Commands and lifecycle coherent. Paths required except analyze defaults to main.garns. Human diagnostics, pending allowed, 30-second parse timeout, cache, JSON, tree and proposal writing off.

## 0. Evidence base

Read Publication-RemPlan-2, `import.rs:571–670`, `import/expressions.rs:118` and test diff. Prebuilt CPython 3.13 discovery passed 64 tests across publication, goldens and four historical consumer suites.

## Problem, requirement provenance, and scope

Owner requires shared checked graph identities. Switch requires structural validation. Local importer checks enforce parameter ownership without reevaluation or dependency changes.

## 2. Invariant analysis

| Finding | Closure |
|---|---|
| P2-1 | External provider test preserved shared identities. |
| P2-2 | Redirected validation owner rejected. |
| P2-3 | Original foreign parameter reproduction rejected with E_GRAPH_FORMAT. |

Adjacent two-parameter predicate imported unchanged. Redirecting one reference to its sibling failed. Missing input, missing reference and redirected call tests passed alongside SQL checks.

## 3. Risks and next action

Record publication closure. Preserve independent Switch gates, including scheduler variadics and selected-analysis limitations.
