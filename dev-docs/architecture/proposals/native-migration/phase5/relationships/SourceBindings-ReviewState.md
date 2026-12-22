# SourceBindings — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/sourcebindings.gyld.py`, GARNS `7b5d04c3b6cfe1da0d38a055d75cce71203666cd`, GWZ `0c5cf9e8fcc15e0d0f6b37370f0c99873c5cebc6`  
**Baseline:** GARNS `27caf14`, GWZ `e7387a7`, committed diffs  
**Date:** 2026-12-22 AEDT  
**Axis:** Checked provider state and JSON recovery. Independent, adversarial, read-only. No reliance on the concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, architecture index, controlling DRAFT, `combinedruntimeverdict.gyld.py`, both prior round-three reviews, production diff, `runtime_parity.rs` 470–652 and `source_bindings.rs` 1–172. Ran isolated installed Python snapshots, check, analyze, live publication, JSON reimport and mutations. Logs showed 255 installed and 1,235 unit passes, Rust still running and 26 application assertion failures.

## Problem, requirement provenance, and scope

Owner requested retaining checked existential bindings through publication and independent resource validation on import. Earlier detached aliases and qualified shares lost identity. Both findings demonstrate unchanged checked graphs failing recovery within that mandate. These are additional combinations of the prior gap, without evidence of a regression. Local Rust binding retention, importer adjustments and synthetic tests suffice. No dependency, parser, SQL or expectation changes needed.

## 1. Findings

### [P2-1] World aliases suppress detached provider capture

`build/library/analysis/runtime/query.rs:153–158` gates all capture on a file-level head. In `source_bindings.rs`’s graph helper use prefix `module N {public shared inherit m} create N as n`, members `alias n as foo`, source `foo.Links`. Both reports pass. Live JSON contains `demo.foo` and `n.N` but lacks the share. Unchanged import fails `E_GRAPH_FORMAT: redirected existential source`. Adding a separate query reading `n.Links` restores recovery. Follow checked receivers through local aliases. Require round-trip with and without that extra query and reject redirection to `demo.Items`.

### [P2-2] Detached sharing retains only the terminal resource owner

Same file 175–201. Use prefix `module N {public create M as inner public alias inner.Links as L} create N as n module A {public shared inherit n} create A as a`, empty members. Test `a.inner.Links` and `a.L` separately. Both reports pass and unchanged imports fail as above. The former loses `a` entirely. The latter synthesizes `a.inner` without `L`. Retain inherited intermediate creation and alias transitions. Require both round-trips and sibling redirect rejection.

## 2. Invariant analysis

Prior Code P2-6 and State P2-2 exact reproductions closed. All 17 supplied examples round-tripped byte-identically. Fifteen resource redirects failed import, including opposing visibility cases. Visited scopes bound sharing traversal.

## 3. Risks and next action

Remediate both capture omissions together and re-review. Phase 5 remains open.
