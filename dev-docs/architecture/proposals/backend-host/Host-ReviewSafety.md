# Backend Host requirements review — Safety

**Review object** `dev-docs/architecture/proposals/backend-host/requirements.gyld.py`, DRAFT, 23 December 2026  
**Baseline** GWZ `40da6474a200bf4760eca6f6c58307fa6673f4ef`, GARNS `e8b9b2938e3efeba7f19f85336c47928e75d9fa5`  
**Axis** Independent, peer-blind, read-only safety review  
**Verdict GO** for requirements discussion. One P3, no P0–P2 findings.

## 0. Evidence base

Verified both revisions twice with `git rev-parse HEAD`. Read the pinned draft via `git show` (lines 1–138), commit statistics, workspace and member instructions, architecture index, and relevant consumer and default-length evidence. Traced synthetic failure sequences against the text. No runtime tests or edits.

## Problem, requirement provenance, and scope

The owner requested database-independent Python evaluation, storage, pooling, asynchronous sequencing and orderly failure cleanup. The default-length evidence distinguishes checker acceptance from runtime enforcement. BH01 and BH05 address that gap without assuming a live write failed. The commit changes only the requirements subject. Review evidence is in scope. Compiler, resolver, drivers and SDAX remain reference-only. No dependency change is necessary. The Phase 6 hold stands. No interface freezes here.

## 1. Findings

### P3-1 — Error redaction coverage

BH11–BH13 (lines 96–109) require preserving primary and cleanup failures, but explicitly associate redaction with traces and metrics. A driver exception containing a bound value followed by a cleanup exception containing credentials could pass through structured error attachments even when telemetry is clean. This leaves the host’s disclosure boundary ambiguous. Extend redaction explicitly to externally visible errors and nested causes. Inject distinct synthetic markers into both exceptions and verify neither escapes while both failure categories remain identifiable.

## 2. Invariant analysis

BH08 and scenario E prevent replay and premature callbacks after lost commit acknowledgement. BH09–BH11 require tenant partitioning, settlement before reuse and quarantine under uncertainty. BH11–BH12 cover partial startup, sibling cancellation, secondary cleanup failures, repeated shutdown and outstanding work. Borrowed resources retain external ownership.

## 3. Risks and next action

During design, exercise a driver that completes acquisition after cancellation and the cleanup deadline. Verify late resources remain accounted for and never reenter circulation dirty. Retain this as a design probe without lifting the implementation hold.
