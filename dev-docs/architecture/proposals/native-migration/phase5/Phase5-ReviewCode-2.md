# GARNS Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/result.gyld.py`, DRAFT, round 2  
**Baseline:** GWZ `afa1950084bbdc8988f795609dda2bc4c39bbb41`, GARNS `fc73ccb6b3962bafe1400138cd132e6daae86570..22f4b0182d470103eb22963a1ac5f97f3dd6a407`. Verified both heads before and after.  
**Date:** 20 December 2026  
**Axis:** Code and Surface. Independent, adversarial, peer-blind, read-only.

**Verdict: NO-GO** — two P2 blockers, one P3.

## Surface

Read top-level and three command helps and committed README cold. Command placement fits syntax, library and application work. Paths required except analyze defaults to `main.garns`. Human diagnostics, 30-second timeout, cache disabled, pending allowed and JSON, tree and proposal output off are stated. Simulated `python -m garns analyze --write-renamer-proposals` then remove generated files. Help supplies that undo, with package installation/removal external. README installation fails the first-day walkthrough.

## 0. Evidence base

Read workspace instructions, architecture index, application requirements, outcomes, Switch, Phase 4 verdict, candidate, prior Code review and remediation, committed diff statistics and paths below. Python 3.13 `-B` discovery passed switch_review (6), native_switch (8), switch_goldens (1 covering 22), library_check (21). In-memory snapshot probes below.

## Problem, requirement provenance, and scope

Owner authorized native production routing and parser surface removal. Switch fidelity and NativeCompletion retain other behavior. Rust must validate selected signatures and publish checked facts. Existing bindings support direct tests. No dependency, driver, additional verifier or infrastructure change required.

## 1. Findings

### [P2-5] Structural publication incomplete (existing architecture)

`native/parser/src/resolved_graph.rs:141–149,175–184` still returns empty requirements and target scopes and absent base types. Discovery errors persist in concepts_graph (17), target_naming (3), template_acceptance (2), postgresql_probe (9). Publish actual checked facts through both live and imported views and require these suites passing.

### [P2-6] Operation signature checks diverge (local)

`native/resolver/src/resolved_graph/build/library.rs:466–473` excludes parameterized operations. `library/analysis/calls.rs:65–83,384` reads types alone. For `world App {record R {x:Integer} operation P(r:Text default missing) {effects {new R {x=1}}}} create App as app build mainBuild {world app}`, analysis passes complete, exit 0, contrary to `tests/test_frontend.py:188`. Duplicate `r:R,r:R` also passes. Valid `r:R` fails check as unsupported. Share parameter validation, resolve defaults and reject duplicates. Regress all three on both routes.

### [P3-1] Obsolete onboarding (local)

Committed README lines 14,86–95 installs only Lark and advertises removed APIs and fallback. Correct the quick start and smoke-test installation, source parsing and uninstall.

## 2. Invariant analysis

| Prior ID | Closure evidence |
|---|---|
| P2-1 | Closed false success. Missing source rejected both ways. Direct construction passes. `from` remains unsupported. |
| P2-2 | Closed reproductions. Unused rule and authority rejected, explicit view passes. |
| P2-3 | Closed. Implicit row passes both routes. |
| P2-4 | Closed. Numeric 5,000-digit native and CLI regression passes. |
| P2-5 | Open. Unique constraint round-trip passes, broader consumers fail. |

## 3. Risks and next action

No new architectural root. Hold Switch for native remediation and repeat remaining parity, variadic, installation and performance gates.
