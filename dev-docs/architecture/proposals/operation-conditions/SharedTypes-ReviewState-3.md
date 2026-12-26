# SharedTypes — STATE-AXIS REVIEW 3

**Review object:** `shared-types.gyld.py` DRAFT remediation at `b7ffd0fc383e519cf53d773ff39d3da9126d320a`  
**Baseline:** `a175e3685106945095b487dbc96e6e777a916fa6`, GARNS `241b0d9`  
**Date:** 2026-12-26  
**Axis:** Independent, adversarial, peer-blind, read-only graph replay review.

**Verdict: GO** — all three State findings closed.

## 0. Evidence base

HEAD matched before and after. Read `SharedTypes-RemPlan-2.gyld.py` and `git show HEAD`, including `import.rs:2855–2880`, `import/enums.rs:163–192` and `test_native_shared_types.py:179–200`. Ran synthetic probes through `run-garns-tests` against the revised debug build.

## Problem, requirement provenance, and scope

Owner requested durable cross-module identities and graph round trips. Combined link erasure lost checked identity. Local importer validation addresses this using retained syntax and membership evidence. No dependency or infrastructure changes required.

## 2. Invariant analysis

| Finding | Closure evidence |
|---|---|
| P2-1 | Closed. Same-file, selected, package-qualified and renamed imports round-tripped byte-identically. |
| P2-2 | Closed. All four destination redirects rejected. |
| P2-3 | Closed. All four combined erasures rejected. |

All twelve additional single-link erasures and same-enum `Ready` to `Done` redirects returned `E_GRAPH_FORMAT`.

## 3. Risks and next action

Nested field collision probes failed publication equally with and without matching variant names, leaving that unsupported case untested. Accept the scoped State correction.
