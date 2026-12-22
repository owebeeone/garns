# GraphPair — STATE-AXIS REVIEW

**Review object:** GARNS 185bdc5918ed9d9f27a7af9dcae561f8ea31f575, GWZ 2b2fa59382d9e2435de5defe26a5953a4eb462fa, `phase5/relationships/graphpair.gyld.py` DRAFT.  
**Baseline:** GARNS 6ed1bd087b6a6eea1611f0b532d7a2768ed8ccb9, GWZ 52b0ca48800182643a71ea3a07044efcff684726. Committed diffs and `git show HEAD:`.  
**Date:** 2026-12-22 AEDT  
**Axis:** State, checked identity and recovery from serialized graphs. Independent, adversarial, read-only. Nothing here relies on the parallel review. Filed verbatim by the lane owner.

**Verdict: GO** — zero blocking findings for the two focused corrections.

---

## 0. Evidence base

Verified both HEADs at entry and exit. Read workspace instructions, committed architecture index, review-loop skill, GraphPair mandate and inheritedsourceverdict Followup. Inspected `resolved_graph/build/application.rs` 144–300, `import.rs` 596–668, 1105–1195 and 1872–2236, `tests/source_bindings.rs` including 427–570 and `runtime_parity.rs` 514–end. Ran synthetic stdin probes using the isolated installed release interpreter with `-I -B`.

Rust log showed both new tests passing and no failures. Installed 255 passed. Unit rerun passed 1,235 after initial missing documentation and database test directories. `sfinal` retained 1,422 diagnostics and 2,289 pending across 26 nonzero exits. Reader log was still running with failures at inspection.

## Problem, requirement provenance, and scope

The owner requested file alias priority over inherited `x` and recovery of worlds sharing a local creation. The prior verdict identifies intact import failures in each. Local Rust changes enforce checked lexical choice, deduplicate repeated provider edges and separate creation from sharing during inventory validation. Existing links suffice. No dependency or schema prerequisite, unrelated changes, parser, SQL or expectation edits in the reviewed diff. GWZ changes are managed pins and markers.

## 2. Invariant analysis

Live and reimported graphs agreed for both clause orders, repeated shares, indirect aliases, multiple worlds and qualified and inherited reads. Direct creation shadowed the file alias. With opposite visibility, simultaneous `x.L` and `a.x.L` reads passed with exit zero. Replacing all three checked links on the former with the latter’s inherited selection failed import for both local and external providers. All 18 independent role, inventory ID and sibling-provider substitutions failed. No filesystem transition was added.

## 3. Risks and next action

Separate pre-existing limitations merit follow-up. Sharing both local `a` and `b.a` produces coincident marker IDs and invalid inventory. Investigate provider-qualified identity. A nested module inheriting `a` can reject an enclosing world’s direct `x.L` even after removing the file alias. Investigate enclosing lexical lookup before inherited search. Neither requires the corrected collision to reproduce. File the focused result separately and reconcile application failures before phase acceptance.
