# PublicParity — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/parity.gyld.py` DRAFT, GARNS b7eeb82bd2a58612dfce2a4dc61dd61e2e3bf853, GWZ 369037ddb3bfe5e826c41e49aa9bca2a08e715b1  
**Baseline:** GARNS 047f80f, GWZ 161c51a, committed diffs and `git show HEAD:`  
**Date:** 2026-12-22  
**Axis:** Graph state and recovery integrity. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified both SHAs at start and finish. Read workspace rules, architecture index, implementationv2verdict, application requirements 37–93, candidate diffs, unit and reader logs. Used installed isolated Python snapshots with `test_public_parity.py`’s Row and Rows plus another identical resource Others. Inspected live JSON and traced importer rejection statically. Direct reimport was outside permitted probes.

## Problem, requirement provenance, and scope

Owner authorized incremental compiler parity after 26 corpus failures. The graph contract requires preserving actual query roots and identities. Local Rust admission or import corrections suffice. Parser, SQL, dependencies and historical expectations remain reference-only. No infrastructure prerequisite.

## 1. Findings

### [P2-1] Source and parameter spelling collide

`runtime/query.rs:43–53,82–101` resolves the source outside parameter locals. `query q(Rows:Text) {from Rows as r show r.id}` passes check and analysis, publishing resource Rows and parameter Rows. `import.rs:817–828` requires that same source path to reference the parameter, while 889–901 requires a relation. Resolve shadowing consistently with historical scope. Test rejection before publication or exact roundtrip if legal.

### [P2-2] Deferred calls leak into published queries

`runtime/query.rs:127–144` admits `from Rows as r where length(r.id) == 4 show r.id`. Both reports succeed and JSON contains a call path. `import.rs:889–891` requires a name there, preventing recovery. Reject deferred calls explicitly before success and test both reports and publication.

## 2. Invariant analysis

Invalid callable labels failed static validation. Invalid parameter navigation failed both modes. No durable write protocol changed.

## 3. Risks and next action

Correct both admission boundaries and rerun roundtrip tests. All 26 reader failures remain outside focused acceptance.
