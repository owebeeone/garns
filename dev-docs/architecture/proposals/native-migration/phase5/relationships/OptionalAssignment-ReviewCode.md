# OptionalAssignment — CODE-AXIS REVIEW

**Review object:** `optionalassignment.gyld.py` DRAFT, GARNS 8403406e9707fb37e2727de94827ecaf9daabab1, GWZ 436f6917c1f85129cac43324ed1489fa99b05a2b.  
**Baseline:** GARNS 92e724f, GWZ fe22469, `git diff`, committed README.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — three local P2s. I pre-commit to GO on verified closure of all three.

## 0. Evidence base

Tuple unchanged at both checks. Read workspace rules, architecture index, numericdefaultsverdict, draft, entire diff, tests 1–97 (eight passed), runtime.rs 101–267, 454–482, 850–1192. Ran installed isolated synthetic check/analyze and graph probes.

## Problem, requirement provenance, and scope

Owner authorized selected alias completion and directional optional assignment preserving comparisons and guards. Rust resolver corrections suffice. Parser, dependencies, SQL and host remain reference-only. No new surface.

## 1. Findings

### P2-1 Guard loses nominal identity

`runtime.rs:456,1097`. With `type I=Integer requires $>0 predicate p(x:I)=true predicate q(y:optional[I])=y!=null and p(y)` both modes reject proven presence (`E_ARGUMENT_KIND`). Preserve declared payload during narrowing. Test both guard directions and unguarded rejection.

### P2-2 Comparison regression

`runtime.rs:365,200–223,1129`. Same `I`, `predicate q(y:I)=y>0` and `y==0` now yield `E_TYPE`. Restore comparison carrier handling for constrained parameters while retaining nominal assignment. Regress both.

### P2-3 Implicit predicate bypasses assignment

`runtime.rs:992–998`. `predicate p(x:optional[Integer])=true type I=Integer requires p` fails `E_ARGUMENT_KIND`, whereas `p($)` passes. Apply directional checking to shorthand. Test both and reject Text.

## 2. Invariant analysis

Nested aliases and grouped derived null round-tripped with zero selected obligations.

## 3. Risks and next action

Patch locally and replay. Constrained declaration import remains separately deferred.
