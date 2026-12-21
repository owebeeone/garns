# Derived scalar publication — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/derived.gyld.py` and committed candidate, 2026-12-21  
**Baseline:** GWZ `764ffef1ad8b1d002d4f9bac9cdaf3bb841c0442`, GARNS `4c1652c..1e149d6a1c1182a146611f5f608554c4f35e8aa9`, local diff and sources. Both heads verified twice.  
**Date:** 2026-12-21  
**Axis:** Restored graph integrity. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

---

## 0. Evidence base

Read workspace instructions, architecture index, derived and both verdict records, ApiCoverage16, adapter.py 253–302, fixture and diff. Prebuilt release `unittest test_graph_publication.DerivedPublication` passed both tests. In-memory mutations below succeeded unexpectedly.

## Problem, requirement provenance, and scope

Owner authorized closing Switch’s derived-scalar failure. ApiCoverage16 requires callable syntax and references. The draft requires instance-local reads. Native checking, publication, import, bindings and tests fit. Local importer checks suffice. Parser and dependencies remain reference-only.

## 1. Findings

### [P2-1] Callable discriminator bypasses ownership

`import.rs:640–670,711–719,937–980` trusts `kind` to trigger validation. In the two-instance test change `data.Row.doubled` to `function` and redirect both reads to `other.Row.value`. Import exposes both foreign identities. Grammar `record_member` (97) excludes functions. Require record-local callable paths to carry the derived category. Reject relabeling alone and with redirected reads.

### [P2-2] Operatorless computation survives restoration

`import.rs:1787–1836` counts operands only. Delete each sum’s middle PLUS syntax node and sequence item, set length to `"2"`. Import returns Integer with no operation specified. Validate alternating operands and permitted operators per grammar 204–205. Reject missing and mismatched operators while preserving valid arithmetic.

## 2. Invariant analysis

Intact grouped, negated, Boolean and Text expressions round-tripped. Direct redirection failed closed. No durable writes changed.

## 3. Risks and next action

Repair both import checks and rerun focused review. Inverse ordering remains separate.
