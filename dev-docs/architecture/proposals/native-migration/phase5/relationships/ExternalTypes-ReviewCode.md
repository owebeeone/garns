# ExternalTypes — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/externaltypes.gyld.py`, GARNS 8d1c7c61874de85d3505a3c1b171fb47f66b124f, GWZ 91d77c85b39b33218d1b77ab6b398d1a10079ded  
**Baseline:** GARNS ebfd8e0, GWZ 1fa25aa. Committed diffs and `git show`.  
**Date:** 2026-12-22  
**Axis:** Independent, adversarial, read-only Code review. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — zero blocking findings.

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, architecture index, constant inventory, plan and verdict, `554569b` templates.py compatibility, collect.rs 81–86, reference.rs 230–239, compatible.rs 188–294, library.rs 772–787 and test_external_types.py 1–62. Inspected installed, unit, Rust, sfinal, reader and delta evidence. Ran isolated installed Python probes.

## Problem, requirement provenance, and scope

Owner authorized existing-rule corrections. Plan steps 1 and 9 address 281 erroneous constant diagnostics while retaining runtime rejection. A local intrinsic preserves the external distinction through substitution without grammar, dependency, application, SQL or public interface changes. No added prerequisites.

## 2. Invariant analysis

Direct, transparent alias and generic provider probes admitted extern targets. Ordinary targets failed direct and forwarded constraints. Substituting `external resource` through an earlier type parameter preserved discrimination. Type syntax failed as a runtime argument. Runtime Text failed at column 67 while literal Text passed. Optional field graph JSON round-tripped exactly.

## 3. Risks and next action

Separately investigate structural signature matching. `associated target X:external resource` rejected a module supplying public extern X. Historical identity checks leave expected admission uncertain. This does not establish a regression. Record focused acceptance while retaining all 26 application failures for Switch reconciliation.
