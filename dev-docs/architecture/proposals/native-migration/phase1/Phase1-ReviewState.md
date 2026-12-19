# Phase 1 inventory — State-axis review

**Review object:** `garns/dev-docs/architecture/proposals/native-migration/phase1`, committed candidate  
**Baseline:** GWZ `1d7612115600b2296b1adfd0aad20d6bce5f7e91`, GARNS `3df9311ac85908bec8818bee4dd6dfff01f61a52`. Both HEADs matched before and after inspection. Scoped `git diff HEAD` was empty.  
**Date:** 19 December 2026  
**Axis:** Evidence integrity, failure and replay. Independent, adversarial, read-only. No peer report consulted.

**Verdict: GO** — One P3 follow-up. No blocking findings.

## 0. Evidence base

Read workspace instructions, architecture index, application requirements, purpose outcomes, plan, verdict and all six candidate files. Inspected parser dispatch, loader caching, resolver and analyzer report boundaries, renamer tests, scheduler rows 884–887 and both replay drivers. `python3 -B dev-docs/architecture/proposals/native-migration/phase1/verify.py` passed 19 routes, 85 sources, 54 variadic decisions, 28 samples and four medians. No builds or timing reruns.

## Problem, requirement provenance, and scope

The owner requested Phase 1 evidence before replacing Python semantics. Inventory explicitly preserves parser compatibility questions and distinguishes historical behavior from independent native expectations. The temporary archive workaround avoids changing dependencies or product sources. No unsupported prerequisite found.

## 1. Findings

### [P3-1] Measurement output loses workload identity

`measure.py:77–81` omits the workload column required by `samples.txt` and `verify.py`. Concatenating both documented runs produces unverifiable rows. Manual labeling permits swapped attribution. Prefix every sample and median with `mode_name`. Confirm concatenated output passes the existing sample checks in a temporary copy.

## 2. Invariant analysis

Failed child processes abort collection. Stage arithmetic excludes nested report time. Verification checks sample counts, ordering, totals and medians. The three variadic gaps remain individually unpromoted. Interrupted probes cannot overwrite committed expectations.

## 3. Risks and next action

Record P3-1 before future comparisons. Parser disposition and speed thresholds remain owner decisions.
