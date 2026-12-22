# Literals948 — STATE-AXIS REVIEW

**Review object:** DRAFT `relationships/literals948.gyld.py`, GARNS aeb4adf853604d783080762fb07bba1b26c42eac, GWZ ffef9f34f34e4eef7e83bb5697ff9279e3a82e31  
**Baseline:** GARNS cd81cf1, GWZ 2d10bf4, committed diffs  
**Date:** 2026-12-22  
**Axis:** Checked state and roundtrip integrity. Independent, adversarial, read-only. Peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both HEADs before and after. Read architecture index, providers948verdict, parity948 A3/C3/H2 specifications, committed changes, `tests/test_literal_repairs.py` lines 1–49 and passing focused log. Ran isolated installed release probes with `-I -B`.

## Problem, requirement provenance, and scope

Owner-approved parity948 covers rejected constructors, object labels and simple conditionals. Local Rust resolution, publication, import, tests and records suffice. Parser, dependencies, application and SQL remain reference-only. No infrastructure prerequisites.

## 1. Findings

### [P2-1] Conditional graph checks discard carrier compatibility

`build/publication.rs:781–786` and `import.rs:2591–2603` require exact graph identities where runtime accepts equivalent carriers. In the test world wrapper, both examples pass check and analyze.

- `type T=Boolean record R {x:T derived z=x ? 1 : 2}` publishes JSON rejected on reimport with E_GRAPH_FORMAT.
- `type T=Text record R {x:T derived z=true ? x : "a"}` fails publication with E_GRAPH_UNSUPPORTED.

H2 requires retained expression types across publication and import. Align both checks with resolved carrier compatibility, preserving field identities. Regression-test both roundtrips and incompatible guard/branch rejection.

## 2. Invariant analysis

Wrong enums, duplicate keys, invalid values and missing untaken references failed closed. Nested primitive conditionals roundtripped.

## 3. Risks and next action

Repair P2-1 and rerun focused review. No phase exit inferred.
