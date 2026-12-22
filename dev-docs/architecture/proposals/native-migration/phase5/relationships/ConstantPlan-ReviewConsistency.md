# ConstantPlan — CONSISTENCY-AXIS REVIEW

**Review object:** GARNS b4d19404ad252e454b111013e1f83e75b0f13390, `dev-docs/architecture/proposals/native-migration/phase5/relationships/constantplan.gyld.py`, draft, 22 December 2026. GWZ 1b0090b69faa54e40f8f628629b180d25f2acb1f.  
**Baseline:** GWZ 6cd4a9c, GARNS f929542. Committed sources via `git show`.  
**Date:** 22 December 2026  
**Axis:** Consistency against controlling records and implementation. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — one P3 follow-up. No blocking findings.

---

## 0. Evidence base

Both HEADs matched at entry and exit. Read workspace rules, architecture index, plan 1–55, constantinventory 1–34, parity, scalardefaults, uniondefaults, emptyobjects, combinedruntime, Switch/Review, application and H6 requirements. Inspected corpus tests 60–131, Python 554569b templates 72–74 and 413–464, semantics 42–54, native reference 220–249, library 303–333 and 650–701, analysis 667–671, runtime 220–281, defaults 57–72 and 187–375, scalar/types 141–185 and evaluate 231–233. No builds or corpus reruns.

## Problem, requirement provenance, and scope

Owner requested Python-first parity planning across nine observed failure groups. Type and runtime syntax reach scalar evaluation, while Python historically accepted invalid operands. Local Rust routing and contextual checking fit the separately authorized existing-rule corrections. This review covers records only. Parser, applications, dependencies, SQL and drivers remain reference-only. No additional infrastructure prerequisite or language authority established.

## 1. Findings

### [P3-1] Numeric proposal leaves exponent classification ambiguous

Lines 26–29. `grammar.lark:391` admits `9007199254740993`, `9007199254740993.0` and `9007199254740993e0`. The proposed Float64 exact-integer and rounded-fraction branches can disagree for these mathematically identical inputs. The destination checker needs a classification rule before activation. Add lexical versus mathematical integrality to the owner decision, including exponent scaling. Close with explicit acceptance and exact result expectations for all three spellings and a negative exponent.

## 2. Invariant analysis

Nine groups sum to 509 rows and 306 sites. External constraint deferral matches Python. Runtime dispatch explicitly preserves call usage despite the selected traversal’s current conditional skip. Optional recognition can reuse existing pending constructor handling. H6 remains shared. Historical rejection, unsupported publication and unresolved decisions remain distinct.

## 3. Risks and next action

Record P3-1 before numeric approval. Proceed with independently reviewed existing-rule slices only. No Switch exit implied.
