# InheritedSource 2 — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/inheritedsource.gyld.py`, GARNS `748c71cb71901280117cc7583a40419289445270`, GWZ `7a149c8890db8e94664752294669308ada5caecc`

**Baseline:** GARNS `02f9094`, GWZ `5363a73`, focused revision since `c9ada37` and `464dba0`, committed diffs.

**Date:** 2026-12-22 AEDT

**Axis:** Code, ownership and transport compatibility. Independent, adversarial, read-only. No reliance on concurrent review. Filed verbatim by the lane owner.

**Verdict: GO** — zero open focused findings. Local correction verified.

---

## 0. Evidence base

Verified both HEADs at start and finish. Reviewed the DRAFT, prior source binding verdict, `InheritedSource-RemPlan.md`, committed changes in `runtime/query.rs:144–229`, `import.rs:1986–2068`, `source_bindings.rs:341–424` and the previously inspected publication and runtime callers. Native `git diff --check` clean. Whole-member check flags Markdown hard breaks in verbatim prior reports.

Ran isolated installed Python snapshots and JSON mutations. All 25 supplied cases across `examples`, `more`, `remainder` and `paired` recovered equal states. Logs showed 13 source binding, 19 runtime parity, 255 installed and 1,235 unit passes. Corpus still reported 26 failures. Broader native testing was concurrent.

## Problem, requirement provenance, and scope

The owner requested retaining selected inherited existential receivers through graph recovery. The first revision retained the terminal alias but lost the choice between two inherited creations named x. Existing component links suffice to distinguish them. The importer verifies the recovered declaration targets that exact component. This local Rust retention and validation change, tests, records and managed pins remain authorized. No parser, SQL, dependency, language or expectation changes required.

## 2. Invariant analysis

| Prior finding | Independent replay |
|---|---|
| Code P2-1 | Closed. `x.L` and `t.x.L` selected `m.Links` or `m.Others` according to public inheritance. Four intact graphs recovered. All 12 independent component, alias and resource redirects failed. |
| SourceBindings State 4 P2-1 | Remains closed. `x.L` and `a.x.L` recovered in both orders. All eight independent redirects failed. |

Replacing either ambiguous head with every other path-bearing declaration failed in 46 attempts. Removing the component link rejected ambiguous graphs while preserving recovery of unambiguous prior forms. Forwarded aliases, extra inheritance, nested receivers, sibling reads and deeper paths recovered.

## 3. Risks and next action

Track lexical alias collisions and world declaration inventory separately. Moving creations inside the world reproduced the inventory failure even after replacing the existential expression with `true`, independently of this correction. File focused acceptance after outstanding checks and the independent verdict. No Phase 5 waiver.
