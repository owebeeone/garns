# GARNS Phase 5 publication — CODE-AXIS REVIEW

**Review object:** `phase5/publication/result.gyld.py`, DRAFT  
**Baseline:** GWZ `b5427c487e529d2578ffdd7afe965210c94e58ac`, GARNS `9b6b861524b68cf52d70b2a1e5a830a2934b7323..f2e7604951253271d984185255195c3407085cd6`. Verified before and after.  
**Date:** 20 December 2026  
**Axis:** Code. Independent, adversarial, peer-blind, read-only.

**Verdict: NO-GO** — one local P2.

## Surface

Rechecked README and four help screens. Simulated build, install, analyze, proposal removal and uninstall. Defaults and lifecycle unchanged. Installation requires README.

## 0. Evidence base

Read Publication-RemPlan-3 and importer/test diff. CPython 3.13 passed 64 publication, golden and historical consumer tests.

## Problem, requirement provenance, and scope

Owner requires equivalent checked consumer views. Switch requires structural validation. The importer can enforce literal presence without external changes or reevaluation.

## 1. Findings

### [P2-4] String literal validation depends on removable type — local

`native/resolver/src/resolved_graph/import.rs:634` checks strings only when typed. Replace IsLong’s body with `text=="abc"` in the Label example. Live SQL succeeds. Delete the string expression’s `literal`, set `view="structural"` and `result_type=null`. Import succeeds, then SQL raises `ProbeUnsupported: unsupported expression syntax string`. Require a text value for runtime string syntax independently of optional type. Test rejection alongside unchanged SQL.

## 2. Invariant analysis

| Prior | Closure |
|---|---|
| P2-1 | Shared provider identities preserved. |
| P2-2 | Foreign validation owner rejected. |
| P2-3 | Original foreign parameter reproduction rejected. |

## 3. Risks and next action

Stop the exception round. Record unresolved string parity and hold Switch.
