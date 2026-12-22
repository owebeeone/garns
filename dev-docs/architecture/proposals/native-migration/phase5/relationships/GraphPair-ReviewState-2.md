# GraphPair — STATE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/graphpair.gyld.py`, GARNS `783adfdb7a64d3da52b3375c7d0c70db1692bf6f`, GWZ `aa436356eb38faa022f7ba90cea813703c96bc4b`  
**Baseline:** GARNS `6ed1bd0`, GWZ `52b0ca4`, committed diffs including remediation from `185bdc5`.  
**Date:** 2026-12-22 AEDT  
**Axis:** State. Independent, adversarial, read-only and peer-blind. Filed verbatim by the lane owner.

**Verdict: GO** — zero blocking findings.

## 0. Evidence base

Verified both HEADs before and after. Read the mandate, inherited-source verdict, prior reports, remediation plan, `resolved_graph/mod.rs` 321–364, `build/application.rs` 238–268 and 450–463, `import.rs` 1105–1200 and `source_bindings.rs` 427–646. Ran isolated installed-wheel probes. Installed suite passed 255. Other gates incomplete at inspection.

## Problem, requirement provenance, and scope

The owner requested file alias precedence and recovery of shared local inventories. Distinct providers previously collapsed during serialization. Qualifying colliding synthetic labels and checking them during import is a local correction within authorized Rust publication, validation and test scope. No dependency, parser, SQL or schema changes required.

## 1. Closure

| Prior finding | Independent replay | Result |
|---|---|---|
| Code P2-1 | Original `a` and `b.a`, reversed and repeated clauses | Closed. Stable distinct IDs, exact targets, zero exits and byte-identical reimport. |

## 2. Invariant analysis

Seven sharing variants including three providers round-tripped. All 18 independent wrong-provider redirects failed. Two-world cases preserved separate local and external identities and rejected altered labels. File alias selected `m.Links`. Direct creation and alias selected `m.Others`.

## 3. Risks and next action

Retain the independent nested lexical lookup follow-up. File focused acceptance after reconciling outstanding gate logs. No phase acceptance implied.
