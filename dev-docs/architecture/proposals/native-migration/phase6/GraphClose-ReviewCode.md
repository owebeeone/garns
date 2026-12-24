# GraphClose — CODE-AXIS REVIEW

**Review object:** GWZ `3073a91054a4d50a19c467de058203040978d21e`, garns `a5ae5fb6d96bf264bbcff0d72a31e458c27f2e8b`, Phase 6 candidate  
**Baseline:** GWZ `d68697d9c1dddf6ce11fb48fb7ddfcd0b1e39553`, garns `dc75bdbe854a501931911f8d970fd6d6e84ba32c`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only. Parallel review remains blind. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified both tuples and pins before and after. Used `git show/diff`, Phase 6 `graphclose` and `retirementverdict`, candidate `graphs` log and `clean/bin/python -IB` probes.

## Problem, requirement provenance, and scope

Owner requested five graph repairs and structure lint cleanup. Preserve redirection rejection. Local importer corrections suffice. Compiler, ledger path, tests and records are authorized. Applications, grammar, Python API, SQL and dependencies remain unchanged.

## 1. Findings

### [P2-1] Query binding overrides its creation

`native/resolver/src/resolved_graph/import.rs:3014–3034` trusts query bindings independently of enclosing module arguments. In `context_graphs.rs`’s direct fixture add `public create Reads[second] as other`. Copy `app.other.find.bindings` onto `app.read.find`, redirect expression references from `first.Data/Rows` to `second.Data/Rows`. `from_graph_json` accepts despite `app.read.Reads` retaining `first`. Validate against owning creation and reject this mutation.

### [P2-2] Detached nested provider requires nonexistent direct inventory

`import.rs:3036–3042` requires a names entry even when only descendants have entries. Move `create Bundle as first` outside `world App` in the nested fixture. Published JSON fails import with `redirected qualified query selection`. Recognize exact detached component paths, retain collision checks and require byte-identical round-trip plus sibling rejection.

## 2. Invariant analysis

All 13 logged graphs passed. Direct and wrapped method inputs round-tripped. Codec redirection failed correctly.

## 3. Risks and next action

Rerun both counterexamples after repair.
