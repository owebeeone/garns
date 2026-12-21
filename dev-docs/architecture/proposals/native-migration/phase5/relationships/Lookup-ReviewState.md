# Lookup — STATE-AXIS REVIEW

**Review object:** GARNS 449cd061eb16c7c4798d1624e6aaeb6593153f71, `phase5/relationships/lookup.gyld.py` draft and implementation.
**Baseline:** GARNS eeded967335f91e5c75cd8f698896b5fc6f69930, GWZ 761a00a22b747ad50963b6b513dbad332406d618. Both HEADs and parent verified before and after inspection.
**Date:** 2026-12-21
**Axis:** State and restoration. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read workspace rules, architecture index, investigation, lookup, prior verdict and external replay, `FRONTEND_STRUCTURE.md` 76–85, committed diff, `navigation.rs` 1–394 and `test_inverse_lookup.py` 1–116. All six assigned unittest modules passed 87 tests against the supplied extension. Additional in-memory probes follow.

## Problem, requirement provenance, and scope

The owner authorized correcting `E_MEMBER` for visible inverse selections. Ordinary fields take precedence and exact accessible providers determine ambiguity. Rust lookup, publication, import and tests fit that boundary. No dependency or ordering change required. The lookup transport contract requires validating restored field and result links.

## 1. Findings

### [P2-1] Projection checks disappear when both markers disappear

`native/resolver/src/resolved_graph/import.rs` 744–753 infers projection from optional result type or child name links. Resolve `ROWS + CHILD + READ` inside App using test helpers. Set path `result_type` to null, change postfix expression `view` to `structural` and remove `name_details`. Import succeeds. `Rows.kids` becomes an untyped Children read without a field. `Rows.id` similarly becomes an untyped Rows read. Require structurally distinguishable projections to retain both facts. Regress both mutations with `E_GRAPH_FORMAT`, preserving qualified direct resource reads.

## 2. Invariant analysis

Four-file replay identified both creation sites. Private external providers stayed hidden. Two matching fields on one resource produced ambiguity. Parameter, alias and dependency controls passed.

## 3. Risks and next action

Correct import classification locally. External enumeration ordering remains separately blocked.
