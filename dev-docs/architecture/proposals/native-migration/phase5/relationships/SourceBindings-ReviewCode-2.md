# SourceBindings — CODE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/sourcebindings.gyld.py`, GARNS `80473297441486fbdca912c48a4ba2e513b5316e`, GWZ `c668f1f0bdc954a40519f93c6553fdc85097d25f`  
**Baseline:** GARNS `27caf14`, GWZ `e7387a7`, committed diffs including remediation since `7b5d04c`.  
**Date:** 2026-12-22 AEDT  
**Axis:** Publication, engine call graph and import compatibility. Independent, adversarial, read-only. No reliance on the concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified both HEADs before and after. Read committed README, DRAFT, combined verdict, prior reports and remediation plan, production diff, `source_bindings.rs` 1–243 and `runtime_parity.rs` 470–652. Ran installed isolated Python snapshots, check, analyze, serialization, import and mutations. All 35 supplied examples round-tripped byte-identically. Logs showed 255 installed and 1,235 unit passes, Rust still running and 26 application failures.

## Problem, requirement provenance, and scope

Owner requested retaining checked existential providers and validating independent resource links. Detached bindings justify engine alias retention and Rust graph changes. Existing links permit local corrections. No parser, dependency, SQL or expectation changes needed. New failures combine supported forms without evidence of prior successful import.

## 1. Findings

Use `source_bindings.rs`’s `graph(prefix,members,path)` scaffold. Both reports pass and live serialization succeeds.

### [P2-4] Intermediate sharing ignores the checked provider

`import.rs:2076–2085,2102,2122–2131`. Prefix `module B {public create M as inner} create B as b create B as c module N {public shared inherit b shared inherit c} create N as x`, members `module D {public shared inherit x} create D as d`, path `x.inner.Links`. Unchanged import rejects both visibility orders. The shared marker supplies no candidate filter.

Replace `create B as c` with `module C {public create M as second} create C as c` and make both shares public. Intact import passes. Redirect only the intermediate expression’s reference from `x.b` to `x.c`. Import accepts the contradictory provider. Constrain inherited selection to the marked provider and test both intact orders and this redirect.

### [P2-5] Equivalent alias targets appear ambiguous

`import.rs:1929–1944`. Prefix `module B {public alias m.Links as Ref} create B as b create B as c`, members `module N {public shared inherit b shared inherit c} create N as x`, path `x.Ref`. Both visibility orders reject unchanged JSON because distinct alias IDs forward the same target. Compare checked target identity across inherited aliases. Test both orders, `public alias m as via` with `x.via.Links`, and unequal-target redirects.

## 2. Invariant analysis

| Prior ID | Replacement reviewer replay | Closure |
|---|---|---|
| Code P2-1 | `copy.Links`, `copy.L` | Closed |
| Code P2-2 | `n.inner.Links`, `n.Alt` | Closed |
| Code P2-3 | Both visibility orders and intermediate/resource swaps | Closed |
| Combined Code P2-6 / State P2-2 | File aliases, nested creation and qualified sharing | Closed |

Visited scopes bound traversal.

## 3. Risks and next action

Remediate both importer cases and re-review. Phase 5 remains open.
