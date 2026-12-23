# ProviderReads — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/providerreads.gyld.py`.
**Baseline:** GWZ 8baaac8..095f3952b9ae7deccecde818d98ccbf769068435, GARNS e4a0dd0..5795e19f3c3cc4633cf0363116fe2e906608f0a6. Committed diffs, tuple verified twice.
**Date:** 2026-12-23
**Axis:** Provider identity and dependency state. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO after P2-1 closes.

## 0. Evidence base

Read changed native code, `query_proofs.rs:190–218`, execution ordering and reference collection behavior. Installed release snapshots exercised check, analyze and repeated check. All 20 focused tests passed.

## Problem, requirement provenance, and scope

Owner-authorized context-read publication requires admitted host queries to retain actual provider dependencies. The native reporting correction fits scope. Dependencies, Python semantics, applications and SQL remain reference-only.

## 1. Findings

### [P2-1] Selected analysis drops provider edges before registration

`analysis.rs:690–693` calls `call_sites` before `visit` registers reads at `library.rs:590`. Consequently `report.rs:68–70` silently drops the dependency added at `calls.rs:1205`.

Place the changed test’s two `M[Text]` creations inside selected world W. Both selected queries pass with empty direct dependencies and closure, incorrectly reporting `fully_instantiated=false`. Library reports preserve both providers.

Register selected reads before executable traversal or retain pending edges until registration. Regress both selected instances, checking distinct provider identities, closure and concrete status.

## 2. Invariant analysis

Repeated library checks preserved distinct equal-argument instances and the open formal. V2 structural validation accepted the incomplete selected reports.

## 3. Risks and next action

Correct scheduling and repeat both modes. No architectural change required.
