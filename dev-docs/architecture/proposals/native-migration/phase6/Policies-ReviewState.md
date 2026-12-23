# Policies — STATE-AXIS REVIEW

**Review object:** Phase 6 candidate m, GWZ `89b10c36dd54ff25f958bd58808c20055b053dbc`, garns `5e5f53c4fe1be916bee19850db921c69a5d5cffd`  
**Baseline:** GWZ `072dc5b849a2e21b7c996e686596a257a0b996e6`, garns `2f491f2141a3151a9a048133e04b144514766c24`  
**Date:** 2026-12-24 AEDT  
**Axis:** State and graph recovery. Independent, adversarial, read-only, peer-blind. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block.

## 0. Evidence base

Verified both tuples and GWZ pin at start and end. Read workspace instructions, architecture index, `inputverdict.gyld.py`, `policies.gyld.py`, complete committed diff via `git show/diff`, and both new tests. Ran in-memory `resolve_application_sources` and `import_graph_json` probes with m’s `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner requested six previously unsupported selected cases. `policies.gyld.py` requires retained dependencies and selected provider identities. Native resolver, tests, Gyld and pin changes fit authorization. Local importer checks suffice. Grammar, Python, SQL, applications and dependencies remain reference-only.

## 1. Findings

### [P2-1] Contextual view dependencies escape lexical validation

`import/evidence.rs:27–31,80–94` skips source declarations. In `selected_policies.rs:111–124`’s two-instance view, redirect only the `depends` path at column 211 from `w.app.S` to `w.other.S`. Import succeeds although `from S` still reads `app.S`. Redirecting only `from` at column 254 also succeeds. Validate both unqualified paths against their selected scope and reject each mutation independently.

### [P2-2] Evidence type chains trust redirected intermediate types

`import/evidence.rs:122–159` checks method and enum consistency against mutable types within a world. Duplicate A as `other` as in `selected_policies.rs:90–109`. Import accepts both attacks independently:

- In `PROOF_PREDICATE`, redirect `app.Caller.proof.details.declared_type` and its call to `other.Evidence` and `other.Evidence.valid`.
- In `MEMBER_PREDICATE`, redirect `app.Host.permits.action.details.base_type`, argument result type and variant to `other.Action` and `other.Action.go`.

Bind locally declared signature and formal types to their selected provider. Reject both coordinated mutations while preserving explicit qualified references.

## 2. Invariant analysis

All six originals round-trip byte-identically. Isolated proof method, policy and context field redirects failed closed. No durable writes changed.

## 3. Risks and next action

Add these negative controls and re-review the importer. Wider unused-field provenance remains separate.
