# KeylessPass — Code-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/keylesspass.gyld.py`, GWZ `759e0a2c584e1e4b29a54325a96ee1da2609306f`, GARNS `42a420e7dfc7f975fd11c8e5c7ac597ca6429a80`.
**Baseline:** GWZ `76d5e23`, GARNS `7c68ac0`, committed diffs.
**Date:** 2026-12-23
**Axis:** Independent, adversarial, read-only code review. Parallel axis unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified both HEADs before and after. Read architecture index, four keyless subjects, changed tests, grammar, CAPE and native diffs. Probed installed release via snapshots and graph import. Suite logs unavailable or empty.

## Problem, requirement provenance, and scope

Owner authorized explicit keylessness for duplicate associations, constrained dispatch and predicate-based writes. Changes fit grammar, native frontend, graph, tests and CAPE scope. Dependencies, upstream, Python production and SQL remain reference-only. No additional prerequisites.

## 1. Findings

### [P2-1] Open formal bypasses relationship rejection

`build/library.rs:1279–1288` misses variables because `row()` returns None. With `module F[target X:keyless resource] {public record Other {identity edge:X}}` and world field `value:F[Links].Other` for keyless Links, strict check reports complete success while analysis rejects `E_TYPE`. Enforce keylessreads’ incoming-identity prohibition using formal constraints. Test both modes and keyed control.

### [P2-2] Grouped mutation targets break graph round trips

`runtime/operation.rs:168–172` unwraps grouping while `import/keyless.rs:49–69` assumes fixed depth. `remove (Links) where true` and `set ((Links)) where true {label=old}` pass both modes and publish unreadable graphs (`E_GRAPH_FORMAT`). Unwrap matching syntax/expression groups during import. Test both round trips and redirected references.

## 2. Invariant analysis

Direct and forwarded identity misuse, bare occurrences and non-Boolean filters failed correctly. Ungrouped writes round-tripped.

## 3. Risks and next action

Repair both locally and rerun focused gates.
