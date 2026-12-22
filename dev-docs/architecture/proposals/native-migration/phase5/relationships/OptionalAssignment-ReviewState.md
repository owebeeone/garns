# OptionalAssignment — STATE-AXIS REVIEW

**Review object:** DRAFT optionalassignment.gyld.py, GARNS 8403406e9707fb37e2727de94827ecaf9daabab1, GWZ 436f6917c1f85129cac43324ed1489fa99b05a2b  
**Baseline:** GARNS 92e724f, GWZ fe22469, committed diffs and `git show`  
**Date:** 2026-12-22  
**Axis:** State transitions and fail-closed publication. Independent, adversarial, read-only. Peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings.

## 0. Evidence base

Verified both SHAs before and after. Read workspace rules, architecture index, DRAFT, numericdefaultsverdict, changed Rust, test_optional_assignment.py and eight passing test receipts. Probed installed release with isolated Python.

## Problem, requirement provenance, and scope

Owner authorized resolving spurious selected alias obligations and directional optional assignment while retaining comparisons and nominal identity. Local resolver fixes suffice. Dependencies, parser, host and SQL remain untouched. No additional prerequisites.

## 1. Findings

### [P2-1] Presence narrowing erases nominal identity

`runtime.rs:454–456,1097–1103` strips constrained wrappers. With `type I=Integer requires $>0 predicate p(x:I)=true predicate q(y:optional[I])=y!=null and p(y)` both checks fail E_ARGUMENT_KIND. Changing `x` to Integer passes. Same inversion with optional destinations. Preserve declared payload identity during guard narrowing. Test all four destinations under both guards.

### [P2-2] Predicate locals lose comparison behavior

`runtime.rs:365,1112–1131` now retains nominal locals but carrier conversion misses constrained types. `type I=Integer requires $>0 predicate q(y:I)=y>0` fails E_TYPE in both modes. Baseline runtime_operand stripped the wrapper. Restore carrier semantics for comparisons separately from assignment. Test ordering and equality against literals.

## 2. Invariant analysis

Nested unused and applied aliases, grouped null and repeated optional constructors round-tripped. No durable writes introduced.

## 3. Risks and next action

Repair both local defects and rerun focused review. Constrained declaration import remains separately deferred.
