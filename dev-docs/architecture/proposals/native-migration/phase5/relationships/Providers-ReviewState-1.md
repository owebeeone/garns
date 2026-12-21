# Providers — STATE-AXIS REVIEW

**Review object:** GARNS cece13b12e966c3682b1e6720339374b99d0ad11, `phase5/relationships/providers.gyld.py`, candidate.  
**Baseline:** GARNS 528f7ce, GWZ e5342ba2b84905ddbc21e99f41db3cca43b70cc3. Read via `git diff 528f7ce..HEAD` and direct inspection. Both HEADs verified unchanged before and after review.  
**Date:** 2026-12-21  
**Axis:** State, fail-closed lookup and publication fidelity. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings within scope.

---

## 0. Evidence base

Read workspace instructions, architecture index, providers, verdict and lookupverdict records, `reference.rs` around 250, `members.rs` 1–390, graph `analysis.rs` 637–655 and `publication.rs` 1–125. All 96 tests passed across the six specified unittest modules using the supplied release extension. Additional in-memory probes below.

## Problem, requirement provenance, and scope

The owner requested closure of shared visibility, transitive lookup and standalone identity alias failures. The two prior verdicts document missing public paths and publication depending on incidental fields. Local Rust requester propagation, provider scheduling and applied-type interning address those failures within authorized components. No new infrastructure or dependency prerequisite. Parser, external projects and retirement remain untouched.

## 2. Invariant analysis

Reversing sibling order preserved rejection of nested conflicting providers and acceptance of repeated identical providers. Hidden and missing nested branches contributed no match. Two Data instances kept distinct alias resource paths live and after import. Forward declarations, inherited aliases and shared external providers round-tripped. No new durable writes or restart transitions.

## 3. Risks and next action

Separately investigate `alias d.Rows as rr` inside App. Analysis succeeds, publication raises `E_GRAPH_UNSUPPORTED` even without an identity alias, preventing that name-alias graph independently. Check contextual name-alias retention before Switch. Accept this focused correction only.
