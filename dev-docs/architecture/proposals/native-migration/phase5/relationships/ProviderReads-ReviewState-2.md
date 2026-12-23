# ProviderReads — STATE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/providerreads.gyld.py`.
**Baseline:** GWZ 8baaac8..a9c1974a32a90d6f4ca8fb61832ce45d89b30f10, GARNS e4a0dd0..8a06ef7d54ba8546b16fc7319347352a2755242e. Committed diffs, tuple verified twice.
**Date:** 2026-12-23
**Axis:** Provider identity and dependency state. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — P2-1 closed. No new findings.

## 0. Evidence base

Read `ProviderReads-RemPlan.md`, `calls.rs:1202–1209` and `query_proofs.rs:190–226`. Replayed the original selected-world counterexample and reversed creation order using the refreshed second installation. Focused log `second/t` recorded 20 passes.

## Problem, requirement provenance, and scope

Owner-authorized provider evidence requires retaining selected host reads. Idempotent registration before attaching the dependency corrects the observed traversal-order failure locally. Native resolver and test changes remain within scope. Dependencies, applications, Python implementation and SQL remain reference-only.

## 1. Closure

| Finding | Result |
|---|---|
| P2-1 | Closed. Both selected equal-argument instances retain distinct providers, matching direct and closure reference IDs, and concrete status. |

## 2. Invariant analysis

Repeated analysis and library checks produced stable provider identities. Library checking preserved five distinct reads including the open declaration, which remained uninstantiated. Both selected references matched their corresponding library references. V2 validation passed in both creation orders.

## 3. Risks and next action

Confirm remaining aggregate suite results before acceptance. No architectural change required.
