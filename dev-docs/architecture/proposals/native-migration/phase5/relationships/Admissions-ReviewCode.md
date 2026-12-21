# Admissions — Code-AXIS REVIEW

**Review object:** GARNS a793438f95133c4eb78cec207d9032fce118b6e9, GWZ 13bdbfb82b9d417b94fe6a1251638f6ab55e4130. DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/admissions.gyld.py`, 22 December 2026.  
**Baseline:** GARNS 8f4c873, GWZ 508fa90. Committed diffs and source inspection. Both HEADs verified before and after.  
**Date:** 22 December 2026  
**Axis:** Rust provenance, binding and diagnostic compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings blocking the 31-script correction.

---

## 0. Evidence base

Read workspace instructions, architecture index, review-loop skill, `rules`, `rulesverdict`, `forwardingverdict`, `admissions` and RustResolver-DecisionRequests lines 154, 260–292. Inspected both diffs, `binding.rs` 129–390, `db/capture.rs` 106–377, `db/diagnostics.rs` 1–114, library recording and both conformance scripts. Installed `python -I -B native/conformance/phase6/check_admissions.py` passed both tests. Independently printed all 44 live diagnostic note chains and source excerpts. Supplied logs report 866 projected scripts, 1,156 unit and 177 installed tests passing.

## Problem, requirement provenance, and scope

The owner requested fixing the 31 cases identified after Rules. D-23(b) and PackDiagnostics govern missing origins and explanations. Row 935 previously collapsed two failures. Rust must distinguish uses before publication. An adapter-only correction cannot recover discarded origins. Binding, relative traces, library ordering, tests and expectation overlays fall within authority. No dependency or infrastructure prerequisite, parser, SQL, historical input or language change identified.

## 2. Invariant analysis

Projection retains the original failure class and dependency. Compound causes avoid single-row replacement. Row 411 identifies the second M and callable One. Row 909 retains Args. Row 935 distinguishes Wrong and Hidden across orders and JSON import. Repeated identical values retain separate two-hop origins.

## 3. Risks and next action

Separate follow-up outside these scripts: replacing `true` in 914 with `V.Flag` from `module V { public alias Flag=true }` loses Flag’s declaration note both directly and forwarded. `capture.rs` 350–359 recovers plain names only when scalar substitution erases identity. Investigate retaining qualified alias provenance before broader D-23 acceptance. This does not block the named scripts. File focused acceptance only.
