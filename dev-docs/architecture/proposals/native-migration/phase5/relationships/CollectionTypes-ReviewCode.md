# CollectionTypes — CODE-AXIS REVIEW

**Review object:** GWZ d7a9307ae11ba5f1ae676523accd5b720c30c4bd, GARNS bb919db55b1557aabfd39fdde901191606349d4a, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/collectiontypes.gyld.py`  
**Baseline:** GWZ 011da8a, GARNS 724ea75 via committed diffs and `git show HEAD:`  
**Date:** 2026-12-22  
**Axis:** Code, interfaces and compatibility. Independent, adversarial, read-only. No reliance on the parallel review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both revisions before and after inspection. Read workspace instructions, architecture index, recursiveunions, recursiveunionsverdict, optionalcycle, DRAFT, complete production and test diffs, and unit receipt (1,215 passed). Ran isolated installed-wheel probes using `RecursiveUnion.check`, snapshots and `from_graph_json`.

## Problem, requirement provenance, and scope

Owner-authorized list and object recursion with null alternatives addresses 176 observed cycle diagnostics. Native declarations, resolver links, graph representation and import checks, tests and evidence fit the mandate. Existing transport supports finite references. No infrastructure, parser, backend, dependency or expectation changes required. The importer itself owns residual cycle rejection.

## 1. Findings

### [P2-1] Malformed union arity bypasses cycle validation

`native/resolver/src/resolved_graph/import.rs:1959–1974` follows only singleton union packs. Publish `type J = list[J] | null`. Replace the null branch with J’s declaration reference, duplicate the union’s sole pack reference in its arguments sequence, and set sequence length to `"2"`. `from_graph_json` succeeds despite direct unguarded J recursion. The fallback skips both packs. Reject malformed applied union argument shapes before traversal, preserving legitimate bare constructor nodes. Add this exact mutation expecting `E_GRAPH_FORMAT` and retain valid round-trips.

## 2. Invariant analysis

Mutual declarations preserved identity. Nested object/list recursion and unchanged generic bindings passed. Shadowed list, optional loops, wrong generic argument kinds and missing alternatives failed consistently across repeated selected and library checks.

## 3. Risks and next action

Repair and re-review the importer locally. Generic publication and application parity remain separate unresolved limits.
