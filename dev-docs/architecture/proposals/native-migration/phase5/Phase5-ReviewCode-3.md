# GARNS Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/result.gyld.py`, DRAFT, round 3  
**Baseline:** GWZ `ff1c8cb6d8bfa99589003d0b7cb666997febd4ba`, GARNS `fc73ccb6b3962bafe1400138cd132e6daae86570..fdc9b3dae910a965c36571746b305fa32ad13517`. Verified before and after.  
**Date:** 20 December 2026  
**Axis:** Code and Surface. Independent, adversarial, peer-blind, read-only.

**Verdict: NO-GO** — two recurring P2 blockers.

## Surface

Read committed README and all four helps cold. Verb placement fits. Paths required except analyze defaults to `main.garns`. Human diagnostics, 30-second timeout, pending allowed, cache disabled, tree/JSON/proposals off. Simulated `python -m garns analyze --write-renamer-proposals` then remove generated files. Package lifecycle external to help. README supplies wheel build, uv install, parse and uninstall.

## 0. Evidence base

Read workspace rules, architecture index, application requirements, outcomes, Switch, Phase 4 verdict, candidate, prior Code review and remediation, committed diff and paths below. Python 3.13 `-B` discovery passed native_switch (8), switch_review (8), switch_goldens (22 fixtures), library_check (21).

## Problem, requirement provenance, and scope

Owner requires Rust-only production routing and parser surface removal. NativeCompletion and NativeFacts preserve other semantics. Existing bindings reproduced defects. Corrections belong in GARNS. No external driver, dependency change or duplicate verifier required.

## 1. Findings

### [P2-5] Structural publication incomplete (architectural)

`native/parser/src/resolved_graph.rs:141–149,175–184` hardcodes empty requirements, scopes and absent base types. Reproduced errors in concepts_graph (17), target_naming (3), template_acceptance (2), postgresql_probe (9). Publish checked facts through live and imported views. Require these suites passing.

### [P2-6] Parameter blocks bypass validation (local)

`native/resolver/src/resolved_graph/build/library/analysis/calls.rs:76–94` checks direct defaults only. Substitute `r:Text {default missing}` in `test_switch_review.py::test_operation_signatures`. Both routes return 0 without diagnostics, violating `garns/frontend/semantics.py:472–477,727–739`. Validate parameter modifiers in Rust. Regress unresolved, mistyped and valid nested defaults both ways.

## 2. Invariant analysis

| Prior ID | Fresh closure check |
|---|---|
| P2-5 | Open despite constraint round-trip success |
| P2-6 | Direct missing and duplicate rejected, valid accepted. Nested variant open |
| P3-1 | Documentation corrected. Installation simulated only |

## 3. Risks and next action

No new architectural root. Hold Switch pending both corrections and outstanding parity, variadic, installation and performance gates.
