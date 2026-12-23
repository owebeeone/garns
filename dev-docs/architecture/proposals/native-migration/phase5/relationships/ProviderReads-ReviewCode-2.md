# ProviderReads — Code-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/providerreads.gyld.py`, GWZ `a9c1974a32a90d6f4ca8fb61832ce45d89b30f10`, GARNS `8a06ef7d54ba8546b16fc7319347352a2755242e`.
**Baseline:** GWZ `8baaac8`, GARNS `e4a0dd0`. Reviewed committed remediation against `5795e19`.
**Date:** 2026-12-23
**Axis:** Independent, adversarial, read-only Code review. Parallel axis unseen. Filed verbatim by lane owner.

**Verdict: GO** — one local finding closed. No new findings.

## 0. Evidence base

Verified both HEADs before and after. Read DRAFT, remediation plan, `analysis/calls.rs:1202–1209` and `query_proofs.rs:189–226`. Probed refreshed installation with analysis, strict library checking and repeated analysis. Focused log passed 20 tests.

## Problem, requirement provenance, and scope

Owner-authorized context-read verification exposed missing selected provider dependencies. Idempotent registration before dependency insertion corrects the traversal ordering within native resolution and regression coverage. Applications, dependencies, schema and Python implementation remain unchanged. No new prerequisites.

## 1. Prior findings

| ID | Disposition | Verification |
|---|---|---|
| P2-1 | Closed | Both equally parameterized instances retain distinct service references in direct dependencies and closure. Selected references match corresponding library references. |

## 2. Invariant analysis

Direct and parenthesized calls each produced five library reads and two selected reads. The generic definition stayed open. Concrete instances were fully instantiated. The original single-world counterexample also passed. Repeated analysis preserved identities without duplicate edges. All reports passed v2 validation.

## 3. Risks and next action

Proceed to aggregate verification. The separate unbound-template application assertion remains outside this correction.
