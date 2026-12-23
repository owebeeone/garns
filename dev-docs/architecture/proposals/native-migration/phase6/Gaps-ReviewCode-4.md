# Gaps — CODE-AXIS REVIEW 4

**Review object:** Candidate gaps-r, GWZ `38339848bfab5b8001ed9b8bbcb84abaf2bfdfa3`, garns `838cc5ebc4f937167f0283b370907531f14b025a`  
**Baseline:** GWZ `d4e1f99c2927e924cef73ea6a9c595111f128992`, garns `51eba30e2dc100744ac4eaf0992ad33462031161`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2 remains in the existing qualified-provider provenance problem.

---

## 0. Evidence base

Verified immutable tuples and pin twice. Read `git diff`, phase6 Gyld records, `Gaps-RemPlan-3.md`, publication 675–698, import 1199–1208 and 1350–1366, and `selected_gaps.rs:161–188`. Replayed candidate `clean/bin/python -IB` probes. Logs report 1,448 unit and 539 installed tests passing.

## Problem, requirement provenance, and scope

Owner requires qualified selection graph repair. `gapmembers.gyld.py` retains provider and member references and requires agreement with the parent. Native resolver, tests, Gyld and GWZ pin remain authorized. Existing graph origins distinguish the demonstrated providers. No dependency change is justified.

## Prior-finding closure

| Finding | Replay |
|---|---|
| P2-3 | Equal-suffix imports round-trip. Parent substitutions reject. |
| P2-5 | Component aliases to source and contextual view round-trip. |
| P2-6 | Same-provider exported alias substitutions reject both ways. |

## 1. Findings

### [P2-7] Equal creation prefixes admit the wrong provider

`import.rs:1356–1359` compares provider and target path prefixes only. Use the two-file `F.d.S` and `G.d.S` fixture in `selected_gaps.rs:169`. Change only the first path’s `name` child `referenced_declaration.ref` from module M to N. Reimport succeeds and reserialization preserves two N providers despite distinct selected sources. Both directions reproduce. This is a single-edge substitution.

Validate provider ownership against the selected declaration’s available provenance. Reject both provider swaps while preserving valid imports and inheritance.

## 2. Invariant analysis

Direct reads, both shared visibility orders, existential reads and fixed identities round-tripped. Parent and terminal member substitutions rejected.

## 3. Risks and next action

The existing lexical evidence problem remains. No distinct architectural cause demonstrated. Hold acceptance and return this counterexample to the lane owner under the remediation cap.
