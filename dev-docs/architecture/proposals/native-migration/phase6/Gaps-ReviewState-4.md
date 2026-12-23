# Selected gaps — STATE-AXIS REVIEW 4

**Review object:** GWZ `38339848bfab5b8001ed9b8bbcb84abaf2bfdfa3`, garns `838cc5ebc4f937167f0283b370907531f14b025a`, gaps-r  
**Baseline:** GWZ `d4e1f99c2927e924cef73ea6a9c595111f128992`, garns `51eba30e2dc100744ac4eaf0992ad33462031161`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — One P2 remains. Same provider-provenance cause as P2-9. No new architectural cause identified.

---

## 0. Evidence base

Verified immutable tuples and pin twice. Read `git diff`, `Gaps-RemPlan-3.md`, `gapmembers.gyld.py`, `publication.rs:675–701`, `import.rs:1199–1208,1350–1366,3072–3083`, `selected_gaps.rs:161–188`. Used candidate `clean/bin/python -IB`. Logs passed 1,448 unit and 539 installed tests.

## Problem, requirement provenance, and scope

Owner requested qualified selection integrity. The resolver publishes provider and member references. `gapmembers.gyld.py` explicitly requires their agreement under independent edits. Resolver, tests, Gyld and pin suffice. External components remain reference-only.

## 1. Findings

### [P2-10] Provider equality still reduces to path prefix

`import.rs:1356–1359` accepts a different provider with an identical creation prefix. Replay P2-9 using `F.d.S` and `G.d.S`, each file exporting `d` from distinct modules M and N. Both live checks pass and original JSON round-trips. Change only the first `name` child’s `name_details.referenced_declaration.ref` from `d.M` to `d.N`, leaving parent and terminal member untouched. Import reproduces the inconsistent graph unchanged in both directions.

The provider belongs to another file while the selected member retains its original origin. Require provider/member ownership agreement where declaration origins distinguish providers. Preserve inherited cases. Extend the existing two-file test to swap each provider independently.

## 2. Invariant analysis

| Prior | Replay |
|---|---|
| P2-7 | Closed. Local source and contextual view aliases round-trip. |
| P2-8 | Closed. Detached member substitution rejected. |
| P2-9 | Original round-trip and parent/member swaps pass. Provider substitution remains open as P2-10. |

Existential, identity, row and direct view mutations rejected.

## 3. Risks and next action

Hold acceptance pending provider correction. Separately, unqualified `alias S as X` fails import with `invalid completed alias target category`. Investigate separately, outside qualified selection.
