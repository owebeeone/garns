# KeylessPass — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/keylesspass.gyld.py` and companion dispatch, reads and graph subjects.  
**Baseline:** GWZ 76d5e23..759e0a2c584e1e4b29a54325a96ee1da2609306f, GARNS 7c68ac0..42a420e7dfc7f975fd11c8e5c7ac597ca6429a80. Committed diffs, tuple verified twice.  
**Date:** 2026-12-23  
**Axis:** Graph state and recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Read workspace rules, architecture index, Gyld subjects, changed tests, engine admission, resolver and import diffs. Ran installed release synthetic snapshots and JSON reimports. Full suites pending.

## Problem, requirement provenance, and scope

Owner authorized explicit keyless resources, target selection and predicate-wide writes. CAPE lacks pair uniqueness. Grammar, native changes, tests and CAPE mapping fit scope. Dependencies, Python production, upstream and SQL remain reference-only. Both fixes belong within graph import.

## 1. Findings

### [P2-1] Missing owner bypasses target verification

`import/keyless.rs:72–85` skips verification when both indicators disappear. Publish `remove Entries where true` alongside keyed `Others`. Make target child `name` structural, deleting `name_details`, and redirect parent path to `Others`. Import accepts contradictory syntax and binding. Also reproduced with new and set. Resolve write syntax independently of those optional indicators and reject missing or contradictory bindings. Regress all three.

### [P2-2] Grouped targets break recovery

`runtime/operation.rs:168–172` unwraps grouping, `import/keyless.rs:49–67` assumes fixed depth. `remove (Entries) where true` passes both modes and publishes but reimport raises `E_GRAPH_FORMAT`. Unwrap matched syntax/expression pairs and round-trip grouped set and remove.

## 2. Invariant analysis

Incoming identities failed. Direct filters, parameter patches and repeated removals round-tripped.

## 3. Risks and next action

No backend execution assessed. Correct and retest both importer paths.
