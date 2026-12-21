# PublicParity — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/parity.gyld.py` at GARNS b7eeb82bd2a58612dfce2a4dc61dd61e2e3bf853, GWZ 369037ddb3bfe5e826c41e49aa9bca2a08e715b1  
**Baseline:** GARNS 047f80f, GWZ 161c51a, committed diffs and `git show`  
**Date:** 2026-12-22  
**Axis:** Code, independent, adversarial, read-only and peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — three local P2 findings.

## 0. Evidence base

Verified both HEADs at start and finish. Read workspace rules, architecture index, committed README, implementationv2verdict, draft, changed code/tests and supplied run summaries. Probed installed release via isolated `snapshots` stdin. Import conclusions follow Rust control flow, without executing the importer.

## Problem, requirement provenance, and scope

Owner requested historical parity beginning with declaration and query failures. This increment legitimately changes native checks and graph handling. Equivalent live/imported checked results and explicit unsupported diagnostics require local corrections. No parser, dependency, SQL or infrastructure work needed.

## 1. Findings

### [P2-1] Source spelling mistaken for parameter

Use `tests/test_public_parity.py`’s `read` fixture with `q(Rows:Text)` and `from Rows as r where r.id == Rows show r.id`. Check and analysis pass. Wire has distinct resource and parameter edges. `import.rs:817–827` requires the source to reference the parameter, contradicting 889–901. Distinguish source position or reject ambiguity before publication. Test this exact round trip or explicit rejection.

### [P2-2] Unsupported calls enter checked reads

`from Rows as r where length(r.id) == 1 show r.id` passes both modes and publishes a call path. `runtime/query.rs:127–138` accepts it through runtime checking, but `import.rs:889–891` requires Name. Reject deferred calls explicitly before success and test both modes.

### [P2-3] Operand relation identity unchecked

Add another resource over Row. In `from Rows as r show r`, redirect only the whole-row operand’s name edge to that resource. `import.rs:892–908` checks category alone, permitting a result from an unselected resource. Require operand relation identity against the clause source. Reject this mutation and retain intact round trips.

## 2. Invariant analysis

Duplicate parameters and dynamic projection labels failed correctly. Static labels matching parameters passed.

## 3. Risks and next action

Remediate locally and re-review. All 26 corpus failures remain separate Phase 5 work.
