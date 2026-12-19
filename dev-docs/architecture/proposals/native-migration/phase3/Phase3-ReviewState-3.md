# GARNS Phase 3 second correction — STATE-AXIS REVIEW

**Review object:** GARNS 0457fdd..e0243e1, draft phase3/result.gyld.py  
**Baseline:** GWZ 9723155703a13380bab5bc85f276ad53b78368f6 and GARNS e0243e1ffbd0dc339af5003b9383d41c923c9e6d verified unchanged before and after.  
**Date:** 2026-12-19  
**Axis:** State. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings.

## 0. Evidence base

Read workspace instructions, architecture index, application/outcomes, Library, inventory, Phase 2 verdict, both remediation plans and prior State reports. Inspected Git diff from f4e2479, library.rs 1–370 and 710–948, members.rs 1–197, CLI and tests. Supplied p3 extension passed library and reopen suites (17+1).

| Inherited State finding | Fresh reviewer replay |
|---|---|
| P2-1 | Closed, D.Bad strict 3 |
| P2-2 | Closed, nested E_MEMBER |
| P2-3 | Closed, two E_NAME |
| P2-4 | Closed, transitive access and outsider isolation |
| P2-5 | Closed, E_MEMBER and E_INSTANCE_IDENTITY |
| P2-6 | Closed, direct and aliased access both orders |

## Problem, requirement provenance, and scope

Owner requires native whole-library checking including unused errors. Library and CompleteVsPassed prohibit invented completion. Local Rust scheduling and regression tests suffice. Dependencies and drivers remain reference-only.

## 1. Findings

### [P2-7] Shared inheritance escapes validation

library.rs 258–283, 344 accepts `module M {shared inherit Missing}` and `module M {public shared inherit Missing as a}`. Direct sharing creates no symbol (declarations/syntax.rs 197–201). Resolve both paths from the owner under bindings. Assert E_NAME and exit 1.

### [P2-8] Adoption escapes validation

library.rs 258–283 skips `module M {adopt Missing using Other {}}` despite frontend/semantics.py 998–1010. Check target and profile or explicitly reject unsupported adoption. Assert failure and incomplete coverage.

## 2. Invariant analysis

Both probes passed complete with zero pending and exit 0 in both modes. FIFO controls and snapshot reuse passed.

## 3. Risks and next action

Hold Phase 3 for disposition of both false successes.
