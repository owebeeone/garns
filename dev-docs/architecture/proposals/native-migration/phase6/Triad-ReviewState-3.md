# Triad round 3 — STATE-AXIS REVIEW

**Review object:** Phase 6 `triadowners.gyld.py`, candidate GWZ `0b62d8dbcff30ea37827eef341f4722a2a75a27d`, garns `17d65a2f203defb9d2f5aea4ef8d2cec8426114e`  
**Baseline:** GWZ `0c8ddc305e9c91f9b2376213ca29c1bd282272f6`, garns `cd9d40b79b8651c537e9198f1906b6deda158362`  
**Date:** 2026-12-24 AEDT  
**Axis:** Ownership and graph recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — all State findings remain closed. No new findings.

## 0. Evidence base

Verified both tuples and pins twice. Read `Triad-RemPlan-2.md`, `git diff 6d217f99..17d65a2f` covering `library.rs`, `contracts.rs` and collection tests. Ran in-memory probes through `c/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner requested historical parity. Selected checks incorrectly required unused override frames and lost provider identity. Local resolver changes and synthetic controls suffice. Grammar, Python compiler, applications and dependencies remain reference-only.

## 1. Prior-finding closure

| Finding | Result |
|---|---|
| State P2-1 | Unnamed target aliases rejected on both routes. |
| State P2-2 | Both header spellings pass and round-trip. |
| State P2-3 | All three query spellings retain accepted diamond paths after reimport. |
| Code P2-4 | Unselected invalid overrides fail library checks alone. Selecting them blocks publication. |
| Code P2-5 | Direct, intermediate and diamond provider keys pass. Fresh creation keys block publication. |

## 2. Invariant analysis

Both base orders reject distinct bindings. Shared origins round-trip with complete selected analysis while open generic library checks retain strict exit 3.

## 3. Risks and next action

Merge independent verdicts with regression evidence. Phase 6 remains open.
