# Inverse lookup — CODE-AXIS REVIEW

**Review object:** GARNS 7b0d2e60e840050deaf35c7fd5b6a3c7c9a198f1, `phase5/relationships/lookup.gyld.py` draft  
**Baseline:** 449cd061eb16c7c4798d1624e6aaeb6593153f71, current GWZ 0e6c19cd01727ce2fac5e76e0b53cbafa217e1cb, both heads verified twice  
**Date:** 2026-12-21  
**Axis:** Code and graph surface. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| Code P2-1 | Continue without row | Both spellings returned E_MEMBER, q → Children, E_INVERSE_AMBIGUOUS for zero/one/two | Closed |
| State P2-1 | Detect stripped links | Original Rows.id and Rows.kids rejected, collision below survives | Partial |

## Changed-range analysis

Navigation now conditionally checks direct fields. Import adds suffix inference. Tests and records match dispositions. No architectural change.

## 0. Evidence base

Read both reports, remediation plan and complete `git diff`. Six assigned modules passed 89 tests. Independently mutated public graph JSON.

## Problem, requirement provenance, and scope

Owner requires exact selected lookup with ordinary precedence. Lookup transport requires restored projection links. Rust analysis, import and tests suffice. No new dependencies or ordering changes justified.

## 1. Findings

### [P2-2] Matching source name bypasses projection validation

`import.rs:1759` exempts any suffix naming the source. In App use `ROWS + CHILD + READ`, replacing `kids` throughout with `Children`. Remove path result type and postfix name_details, making postfix structural. Import accepts untyped `Rows.Children`. The graph identifies sibling resources `app.Rows` and `app.Children`, with no component Rows qualifying Children. Adding a sibling alias `kids` for Children likewise bypasses the original case. Use retained owner/path evidence to exclude impossible qualifiers. Regress both while retaining legitimate qualified reads.

## 2. Invariant analysis

Qualified alias controls round-tripped.

## 3. Risks and next action

Correct this local restoration gap. Typed publication and ordering remain separate.
