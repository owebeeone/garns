# Policies — CODE-AXIS REVIEW

**Review object:** Phase 6 candidate m, GWZ `89b10c36dd54ff25f958bd58808c20055b053dbc`, garns `5e5f53c4fe1be916bee19850db921c69a5d5cffd`  
**Baseline:** GWZ `072dc5b849a2e21b7c996e686596a257a0b996e6`, garns `2f491f2141a3151a9a048133e04b144514766c24`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only, peer-blind. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three P2 findings block.

## 0. Evidence base

Verified commits and GWZ pin twice. Read workspace instructions, architecture index, `policies.gyld.py`, `inputverdict.gyld.py`, entire committed diff and both new tests. Used candidate `clean/bin/python -IB` with `parse_application_documents`, strict check, analysis, checked JSON and native reimport. All six `selected_policies.rs` controls round-tripped.

## Problem, requirement provenance, and scope

The owner commissioned six unsupported selected cases. `SelectedContracts` requires checked evidence, retained dependencies and identical reimport. Native resolver, tests, Gyld and pin changes fit. Local corrections suffice. Grammar, Python, applications, SQL and dependencies remain reference-only.

## 1. Findings

### [P2-1] Method arguments bypass lexical and syntax checks

`build/library/analysis/runtime/protocol.rs:227–251` looks up the first token directly in the enum. In `MEMBER_PREDICATE`, change `P()` to `P(go:Text)`. Both checks exit zero. Import rejects a missing parameter reference. Independently rename variant and argument `go` to `true`. Both checks succeed and import rejects an inconsistent expression view. Require an unshadowed variant path or type-check the actual operand. Regress both with rejection before publication.

### [P2-2] View importer mistakes query aliases for providers

`import/evidence.rs:25–30,75–77` applies module lookup throughout the view. Rename alias `s` and its uses in `POLICY_VIEW` to `Allowed`. Both checks exit zero. Import reports `missing evidence edge`. Respect query scope and require identical round-trip while retaining authority redirection rejection.

### [P2-3] Publication drops dependency-only clauses

`build/publication.rs:253–258` retains full syntax only with authority. Remove `authority {Allowed}` from `POLICY_VIEW`. Both checks and import succeed, yet JSON loses `KW_DEPENDS`. Preserve the declaration whenever dependencies exist. Assert both dependency edges survive reimport.

## 2. Invariant analysis

Changed override types, shadowed receivers, non-Boolean methods and wrong predicate arity failed closed.

## 3. Risks and next action

Repair these three boundaries together and replay the counterexamples. No phase exit.
