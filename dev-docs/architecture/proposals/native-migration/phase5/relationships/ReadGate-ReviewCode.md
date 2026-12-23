# ReadGate — Code-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/readgate.gyld.py`, GWZ `af9aecc5895427122399b7d6f66ed3a0045c1c36`, GARNS `18def36b6961c3ce598618dcac599101a5dd5a3c`.
**Baseline:** GWZ `3599d06`, GARNS `88cd6fa`, committed diffs.
**Date:** 2026-12-23
**Axis:** Independent, adversarial, read-only Code review. Parallel axis unseen. Filed verbatim by lane owner.

**Verdict: GO** — no findings.

## 0. Evidence base

Verified both HEADs before and after. Read `readgate.gyld.py`, `corpus_tests/test_public_applications.py:19–170` and v2 validation in `garns/_reports.py`. Isolated log reports three passing tests, including application checking and analysis. Exercised the committed helper against synthetic validated reports.

## Problem, requirement provenance, and scope

The former assertion rejected open generic definitions despite valid concrete instances. Owner approval permits an exception only for unbound library declarations backed by matching concrete evidence. The change implements that distinction and requires zero outstanding obligations across application and canonical checks. Only acceptance tests, synthetic controls and evidence changed. Production components, translations and dependencies remain untouched. No added prerequisites.

## 1. Invariant analysis

Five library and two selected reads passed in both row orders. Independently marking each concrete instance unresolved failed even when another successful sibling remained. Removing all concrete counterparts failed. Existing synthetic controls reject mismatched declaration IDs, kinds, names, nonempty open bindings or arguments, incomplete reports and pending obligations.

All three acceptance paths validate v2 reports before applying the helper. CLI outcomes, specialization assertions, coverage status and deployment checks remain intact.

## 2. Risks and next action

Proceed to aggregate verification. The gate relies on compiler-supplied read identities and instantiation flags as authorized.
