# Admissions — STATE-AXIS REVIEW

**Review object:** DRAFT `garns/dev-docs/architecture/proposals/native-migration/phase5/relationships/admissions.gyld.py` at GARNS `a793438f95133c4eb78cec207d9032fce118b6e9`, GWZ `13bdbfb82b9d417b94fe6a1251638f6ab55e4130`  
**Baseline:** GARNS `8f4c873`, GWZ `508fa90`. Read committed diffs and corresponding source. Both heads verified unchanged at start and finish.  
**Date:** 2026-12-22 AEDT  
**Axis:** State, cache reuse, propagation and replay. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings for the focused correction.

---

## 0. Evidence base

Read workspace instructions, architecture index, review-loop, D-23, rules, rulesverdict, forwardingverdict and admissions. Inspected `binding.rs` 129–390, `db/capture.rs` 18–370, library recording at 253, runner, tests and both admission scripts. Installed isolated `check_admissions.py` passed both tests. Supplied logs show 866 projected scripts passing, 1,156 unit and 177 installed tests passing. Raw replay has 69 differing scripts, consistent with the previous 30 plus 31 captured and eight reviewed changes.

## Problem, requirement provenance, and scope

The owner authorized correcting 31 scripts. D-23(b) and PackDiagnostics require actionable argument positions and related context. Previously 935 collapsed two distinct failures at one expansion. Relative Rust binding traces and library note preservation address that loss before aggregation. Altering only expected positions would leave publication broken. Changes remain local to authorized components and evidence. No infrastructure prerequisite or external dependency change.

## 2. Invariant analysis

Repeated failing roots in both orders across the 39 affected scripts matched projected diagnostics live and after import. Nested equal values and forwarded excess retained separate owners and both hops. Library 935 distinguished 7:79 and 7:119, 909 included Args, and 934 retained B’s family-signature error separately. No new durable writes or recovery protocol.

## 3. Risks and next action

Separate publication limitation at `resolved_graph/build.rs:716` prevents mixed batches containing unsupported siblings. Isolated 607/608 Good, 609 Good and 646 Surface each return `E_GRAPH_UNSUPPORTED`. This does not block the diagnostic correction. Track those result forms separately before wider Switch acceptance.
