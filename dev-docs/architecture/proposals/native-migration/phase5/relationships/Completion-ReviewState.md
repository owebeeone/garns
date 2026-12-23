# Completion — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/completion.gyld.py` and six companion subjects.
**Baseline:** GWZ 67a7bca..776c61a0b8f7eebd3fbf5273278da407e862ba40, GARNS f538b42..6de0266d7301514ec8ab0e968adb1915146f6716. Committed diffs, tuple verified twice.
**Date:** 2026-12-23
**Axis:** Graph integrity and recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — four local P2 findings.

## 0. Evidence base

Read changed native tests, publication and importer, generic evidence and focused log `t`. Ran installed snapshots and mutated JSON reimports.

## Problem, requirement provenance, and scope

Owner authorized generic completion and faithful graph publication. All corrections fit native graph scope. Dependencies, applications, SQL and Python semantics remain reference-only.

## 1. Findings

### [P2-1] Context captures lexical elements

`build/publication.rs:794–811`, `import.rs:940–961`. `requires context x:Integer predicate P(xs:list[Text])=every x in xs {x=="ok"}` passes both modes, publishes Integer context for Text element and fails reload. Prioritize lexical locals in both directions. Round-trip this case.

### [P2-2] Existential ignores enclosing elements

`import/predicate.rs:53–63`. Rename `y` to `x` in `every x in xs {exists Rows y where true}` JSON. Import accepts source-invalid shadowing (`E_DUPLICATE`). Check active locals and regress mutation.

### [P2-3] Rule ownership and order unchecked

`import.rs:1312`. Moving `rule:false` from R to S or reversing two rules succeeds. Verify owner span and increasing positions. Reject both mutations.

### [P2-4] Contradictory rule results

`import/rules.rs:23–59`. Assign Integer result to `x>=0` comparison. Import accepts it. Reject incompatible supplied Boolean-expression results and regress.

## 2. Invariant analysis

Unmodified controls round-tripped.

## 3. Risks and next action

Correct and rerun all four probes.
