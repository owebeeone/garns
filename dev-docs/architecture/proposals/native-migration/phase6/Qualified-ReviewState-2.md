# Qualified ownership — STATE-AXIS REVIEW 2

**Review object:** GWZ `1f67fd53befd7784adc2f054d140fd0288ee5672`, garns `47b2e51217babdc2c727e4911a665c1c3f3cb199`, revised candidate  
**Baseline:** GWZ `02313b9e77aad4816ab02120c50572e8f7c2a0e6`, garns `cc477fe60ad3745dc3ff7a42e2980021ff90136a`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph recovery and retained evidence. Independent, adversarial, read-only. Parallel re-review unseen. Filed verbatim by lane owner.

**Verdict: GO** — P2-1 closed. No open findings.

## 0. Evidence base

Verified tuples and GWZ pin twice. Used `git show`, `diff`, `ls-tree` and `rev-parse`. Read `Qualified-RemPlan.md`, `qualified.gyld.py` and the historical repair citation.

## Problem, requirement provenance, and scope

The owner authorized focused provider repair. Root `AGENTS.md` requires preserved historical provenance. Separating the records repairs the citation within scope. No dependency changes required.

## 1. Closure

| Finding | Independent verification |
|---|---|
| P2-1 | Closed. Zero baseline diff for `ownership*.gyld.py` and `Ownership*`. Original subject blob `10614a96ff7cb31cd675b65ab67e47c413f4bde5` restored. `qualified.gyld.py` cites `gapverdict.gyld.py`. New reports use `Qualified-` names. |

## 2. Invariant analysis

The native tree at both `8bd2c31f` and `47b2e512` is `e417772aa8bdb6cbe119b5d60d14d77b70fd89d4`. Prior live and malformed-import results, including P2-10 closure, apply unchanged. No probes rerun.

## 3. Risks and next action

Affected old graphs require republication. Accept this checkpoint only. Phase exit remains separate.
