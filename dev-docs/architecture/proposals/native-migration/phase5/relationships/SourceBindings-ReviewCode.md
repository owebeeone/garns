# SourceBindings — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/sourcebindings.gyld.py`, GARNS `7b5d04c3b6cfe1da0d38a055d75cce71203666cd`, GWZ `0c5cf9e8fcc15e0d0f6b37370f0c99873c5cebc6`  
**Baseline:** GARNS `27caf14`, GWZ `e7387a7`, committed diffs.  
**Date:** 2026-12-22 AEDT  
**Axis:** Publication, interfaces and compatibility. Independent, adversarial, read-only. No reliance on the concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three local P2 findings. I pre-commit to GO on a revision resolving P2-1 through P2-3 as specified.

## 0. Evidence base

Verified both HEADs before and after. Read the DRAFT, combined runtime verdict and both third-round reports, changed Rust code, `source_bindings.rs` 1–172 and `runtime_parity.rs` 470–652. Ran isolated installed Python snapshots, both reports, serialization, import and mutations. Installed 255 and unit 1,235 passed. Rust still running. Application reader recorded 26 failures.

## Problem, requirement provenance, and scope

The owner requested checked existential bindings survive publication and independent resource validation. The previous detached alias and sharing failures justify Rust publication/import corrections. Existing graph links suffice for the following localized corrections. No parser, SQL, dependency or expectation changes needed.

## 1. Findings

All reproductions use `source_bindings.rs`’s `graph(prefix, members, path)` scaffold. Both reports pass and live serialization succeeds. Unchanged import fails `E_GRAPH_FORMAT: redirected existential source`. These are uncovered compositions of supported reads, without evidence of previously successful import.

### [P2-1] World aliases skip detached transitions

`runtime/query.rs:153–158` restricts traversal to file roots. Use prefix `module N {public shared inherit m} create N as n`, members `alias n as copy`, path `copy.Links`. The graph omits sharing evidence. Follow checked receivers across world aliases. Test this and replace sharing with `public alias m.Links as L` using `copy.L`.

### [P2-2] Detached inheritance loses intermediate members

`runtime/query.rs:175–201` records only direct aliases and terminal sharing. Use prefix `module B {public create M as inner} create B as b module N {public shared inherit b} create N as n`, empty members, `n.inner.Links`. Retain inherited component transitions and inherited alias declarations. Also test replacing B’s creation with `public alias m.Links as Alt` and reading `n.Alt`.

### [P2-3] Intermediate lookup loses visibility selection

`import.rs:1941–1943,2070–2076` discards competing intermediate candidates before using checked ownership. Use prefix `module B {public create M as inner} create B as b create B as c`, members `module N {public shared inherit b shared inherit c} create N as x`, `x.inner.Links`. Switching public visibility correctly switches live ownership from b to c. Validate both paths against retained selection and reject sibling redirects.

## 2. Invariant analysis

Prior Code P2-6 and State P2-2 exact reproductions closed. All 17 supplied examples round-tripped. Resource swaps failed correctly. Visited scopes bound traversal.

## 3. Risks and next action

Remediate together and rerun intact and redirected cases. Phase 5 remains open.
