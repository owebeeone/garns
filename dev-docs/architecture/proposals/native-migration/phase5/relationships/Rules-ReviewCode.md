# Rules — CODE-AXIS REVIEW

**Review object:** GWZ `bfdbb770ee851f8dd8f920dd46bfa714fedc6046`, GARNS `cc7e8cd55a6158e10b4db5f3e5e70d722bebb09d`, `garns/dev-docs/architecture/proposals/native-migration/phase5/relationships/rules.gyld.py` DRAFT, 2026-12-22.  
**Baseline:** GWZ `b36a450`, GARNS `ec5bffa`. Read committed sources via `git show HEAD:` and inspected diffs and local references.  
**Date:** 2026-12-22 AEDT  
**Axis:** Code, semantic provenance and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings for this audit.

---

## 0. Evidence base

Verified both HEADs unchanged at start and finish. Read the workspace instructions, architecture index, review-loop skill, DRAFT lines 1–27, `assessment.py` 1–239, `test_assessment.py` 1–45, `review.py` 1–98 and `switch.py`. Inspected captured programs, operator decisions 270–277, CausalContract 309, LanguageH1, PackDiagnostics, ReviewBasis cells, comparator and historical tests including `g6au_retained_requirements.rs` 448–510 and `template_sources.rs` 511–533.

`python3 -B native/conformance/phase6/test_assessment.py` passed four tests. `assessment.py --log` matched all 124 rows against the supplied `newrun`, whose SHA256 matched Sources.replay. I did not rebuild Rust.

## Problem, requirement provenance, and scope

The owner requested rule-based triage because matching captured results can preserve wrong diagnostics. The changes stay within Gyld, conformance evidence and tests plus managed GWZ metadata. Frozen captures, dependencies and production remain reference-only. Local projections allow review without changing historical expectations or requiring infrastructure work. No unauthorized prerequisite surfaced.

## 2. Invariant analysis

Checked each MODEL query’s actual source token against its nominal result independently of the hardcoded request lists. No discrepancy appeared. Inspected all CORRECT programs. Case 935 requires distinct origins despite the shared expansion site. Case 411’s second argument is a proposed excess anchor. Case 934 B retains separate signature treatment. The fallback branches agree with historical assertions. Frozen hashes and the prior 835-case view prevent silent promotion.

## 3. Risks and next action

Replay agreement excludes exact wording and cannot establish production presentation. Keep the gaps open and verify diagnostic provenance through production adapters before revising expectations.
