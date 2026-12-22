# InheritedSource — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/inheritedsource.gyld.py`, GARNS `c9ada3716887bf9373b6d168cfc3a2a5315e46c6`, GWZ `464dba0ce47995b52eb25f8fd81ae3eb7e8e0775`  
**Baseline:** GARNS `02f9094`, GWZ `5363a73`, committed `git diff` and `git show`.  
**Date:** 2026-12-22 AEDT  
**Axis:** Code, call sites and transport compatibility. Independent, adversarial, read-only. No reliance on concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. The original State 4 P2-1 example closes.

---

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, review-loop, architecture index, committed README, DRAFT, sourcebindingsverdict, State 4, `runtime/query.rs` 142–244, `runtime.rs` 615–645, `calls.rs` 113–128, `facade.rs` 111–127, `publication.rs` 356–418, `import.rs` 1844–2140, `source_bindings.rs` 1–384 and `runtime_parity.rs` 514–652. Ran isolated installed snapshots and JSON mutations. Logs showed 255 installed and 1,235 unit passes, 19 runtime parity cases OK, Rust still running, 26 corpus failures.

## Problem, requirement provenance, and scope

The owner requested checked inherited first-component retention through graph recovery. Earlier lexical gating dropped the terminal alias. Following the checked receiver repairs the original example. The remaining failure also involves the inherited first component itself, within authorized Rust retention, validation and tests. It appears latent in baseline, with no evidence of regression. No parser, dependency, SQL or expectation change needed.

## 1. Findings

### [P2-1] The inherited receiver is traversed but its selection remains ambiguous on import

`runtime/query.rs:153–170` records only detached aliases at position zero. `import.rs:1955–1957,1986–1999,2035–2043` resolves multipart heads without provider or exact target constraints.

Keep the regression’s M, B, C and world query. Replace N and A with

```text
module A {public create B as x} create A as a
module D {public create C as x} create D as d
module E {public shared inherit a shared inherit d} create E as t
```

Use `shared inherit t` in Demo. Reverse public visibility between a and d. Both analyses pass. `x.L` correctly publishes `a.x.L` or `d.x.L` and corresponding Links or Others, yet intact import fails `E_GRAPH_FORMAT: redirected existential source`. Both `t.x.L` controls recover.

Constrain head recovery using checked receiver evidence. Test both orders, both spellings and independent redirects.

## 2. Invariant analysis

All 21 supplied examples, more and remainder cases recovered. All eight remainder mutations failed correctly. Repeated and nested uses recovered.

## 3. Risks and next action

Separate follow-up for file-level `alias b as x` colliding with inherited x. Intact import fails on the unchanged lexical alias branch. Investigate precedence separately. Address P2-1 and re-review before focused acceptance.
