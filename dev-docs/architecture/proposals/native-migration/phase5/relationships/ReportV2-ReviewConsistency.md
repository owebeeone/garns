# GARNS frontend report v2 — CONSISTENCY-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/relationships/{reportneeds,reportv2}.gyld.py`, assessment and draft amendment, 22 December 2026  
**Baseline:** GWZ dad969e → 94440e270bb6b0c337f880b6c7f4abaf7ddde982, GARNS b37fc8a → f2acf343cc9a5e5782f640181b2e0dafa988323f. Committed diff and `git show HEAD:README.md`. Both HEADs verified unchanged before and after.  
**Date:** 22 December 2026  
**Axis:** Consistency and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings. No local or architectural blocker.

---

## 0. Evidence base

Read both records throughout, workspace instructions, architecture index, QualityR3Part1, R5, R6, December DiagnosticCompatibility, application D-32(a) and CompleteVsPassed, PythonConsumerProduct, migration plan Switch, relationships switch, references and referencesverdict. Checked `tools/report_harness.py` 255–293, corpus tests 61–91, validation CLI 35/61, resolver 460/861, selected tests and `_commands.py`.

## Problem, requirement provenance, and scope

The owner agreed to change the contract and reduce scope after discussion of v1 retirement. Historical receivers inflate edge counts from one to six on the method probe. Corpus users need specialization identity and read completeness. Restoring every hop or adding tracing would exceed demonstrated needs. The decision bounds the break to report contracts and comparisons. Only GARNS records and managed workspace metadata changed. Product and dependencies remain reference-only. No infrastructure prerequisite.

## Surface

Cold installed root, check and analyze help identified `check PATH --json` and `analyze --json`, defaults, separate diagnostics and proposal removal. Help alone lacks installation and uninstall instructions. Committed README 5–17 supplies both. Ordinary stdout needs no undo. README 79–96, 116 and 142–145 describe existing behavior. Acceptance requires coordinated migration. No new controls.

## 2. Invariant analysis

Version rejection prevents silent mixed reads. Retained endpoint identity, selections and diagnostic notes survive omission of effort logs. Historical set normalization cannot excuse missing outcomes. Pending, strict exits and blocked coverage remain distinguishable. Graph and performance gates survive.

## 3. Risks and next action

Unknown external v1 readers may break. Review exact wire examples, reader rejection and per-field migration before implementation acceptance.
