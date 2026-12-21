# Runtime predicate strings — STATE-AXIS REVIEW

**Review object:** GARNS 1a2744e9baa5d0d9f9337f4c792cb617c8905d5a, `dev-docs/architecture/proposals/native-migration/phase5/relationships/strings.gyld.py` and committed candidate.  
**Baseline:** GWZ 0d8ce5fe796993086d24897560f2e80a7d2eeb7c, GARNS `git diff 11f0d05..HEAD`. Both HEADs verified unchanged at start and end.  
**Date:** 2026-12-21  
**Axis:** State retention and fail-closed publication. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings.

---

## 0. Evidence base

Read workspace and member instructions, architecture index, Strings scope and boundary, relationship and lookup dispositions, literal verdict FollowUp, entire diff, runtime.rs 1–195, publication.rs 320–480, evaluate.rs 235–266, value.rs 75–85 and test_graph_publication.py 325–384. All six specified unittest modules passed, 101 tests total. Additional in-memory probes used the supplied release extension.

## Problem, requirement provenance, and scope

Owner-directed Switch correction addresses the recorded raw-tab failure where publication dropped a literal link and SQL lowering failed. Local selected validation plus fail-closed publication matches native scalar rules. Import-only changes cannot prevent malformed live results. No new prerequisites, parser, dependency, importer, SQL or ordering changes.

## 2. Invariant analysis

Retained facts enter the symbol/environment map only after successful Boolean checking. Repeated analysis and resolution rejected a raw tab and broken surrogate following a valid comparison at column 47. Prohibited U+FEFF and U+FFFE failed directly and inside `length`. Escaped tab, literal backslash-t, paired surrogate, escaped newline and U+001F yielded matching live and restored SQL. Missing untyped links remained rejected. No durable writes or recovery transitions introduced.

## 3. Risks and next action

PostgreSQL still rejects decoded NUL within the documented representability limit. Accept this local correction only. Preserve separate Switch gates.
