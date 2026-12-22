# Literals948 — CODE-AXIS REVIEW

**Review object:** `literals948.gyld.py` DRAFT, GARNS aeb4adf853604d783080762fb07bba1b26c42eac, GWZ ffef9f34f34e4eef7e83bb5697ff9279e3a82e31. Both unchanged at close.  
**Baseline:** GARNS cd81cf1, GWZ 2d10bf4 via committed diffs.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO upon closure of both as specified.

## 0. Evidence base

Read workspace instructions, architecture index, Providers948 verdict, parity948 A/C/H, full diff, focused test log (3+6 passed). Probed installed candidate using isolated synthetic snapshots.

## Problem, requirement provenance, and scope

Owner-approved parity repair covers enum construction, object defaults and derived conditionals. Rust resolver, tests, evidence and managed lock suffice. Parser and dependencies remain reference-only. No infrastructure prerequisites.

## 1. Findings

### P2-1 Mixed numeric policy bypass

`defaults.rs:613–622` selects ExactNumber whenever present. Both modes accept `object[Text,ExactNumber|Float64] default {a=0.2}` while the same scalar union rejects `0.2` with E_CONSTANT_UNSUPPORTED. This silently decides deferred mixed numeric admission. Restrict this shortcut to unambiguous numeric carriers. Test both union orders alongside successful recursive JSON.

### P2-2 Nested list values lose their carrier

`defaults.rs:623–628` delegates lists against the entire union. Using `test_literal_repairs.py:32–35`’s recursive J, `{a=[true]}` fails E_CONSTRAINT in both modes although `{a=[]}` and `{a=true}` pass. C3 requires nested list checking. Descend through the unique list arm retaining recursive item context. Test both alongside unresolved entries.

## 2. Invariant analysis

Wrong enum owners and mismatched scalar entries failed. Integer and Text conditional graphs round-tripped.

## 3. Risks and next action

Reverify both local repairs before acceptance. Full suites pending.
