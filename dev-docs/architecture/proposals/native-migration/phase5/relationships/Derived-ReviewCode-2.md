# Derived scalar publication — CODE-AXIS REVIEW

**Review object:** `phase5/relationships/derived.gyld.py`, round two candidate GARNS `4944b2e5eb553fba9c7b7dd4d3c89b2c0fffcf1a`  
**Baseline:** GARNS `1e149d6`, GWZ `ca80ae078f12be3a93e6b6cad64523afff9db461`. Read local sources and git diff. Both heads verified before and after.  
**Date:** 2026-12-21  
**Axis:** Code and graph surface. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — zero blocking findings. Code P2-1 closed.

## 0. Evidence base

Read Derived-RemPlan.md, prior findings, complete remediation diff, `import.rs:640–675,712–800,1795–1875`, `test_graph_publication.py:609–672`. All 104 tests passed across the six prescribed unittest modules using the prebuilt extension.

## Problem, requirement provenance, and scope

Owner-directed Switch parity and ApiCoverage16 require usable typed callable bodies and selected sibling references for the failed derived-scalar fixture. Round one demonstrated lost arithmetic structure and foreign references after relabeling. Local importer and regression changes suffice. Wire format, ABI, parser, dependencies and SQL remain unchanged. No expanded prerequisite.

## 2. Invariant analysis

Missing operators, mismatched token kinds and wrong spellings failed closed for sums and products. Independent `-(value + 2) * 3` mutations rejected corrupt parentheses, unary minus, addition and multiplication. Mixed arithmetic round-tripped. Record-parent validation rejected function relabeling with and without foreign references. State round-one P2-1 and P2-2 also closed.

## 3. Risks and next action

Separate follow-up for shared literal validation. Editing NUMBER text `2` to `4` preserved value `2`, so syntax and value consumers can disagree. Consider checking numeric spelling consistency across graph imports. The existing `publication/literal/result.gyld.py` boundary checks category and supplied type only. This pre-existing limitation does not block the focused remediation. Resume Switch reconciliation.
