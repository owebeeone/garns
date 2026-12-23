# Bodies — STATE-AXIS REVIEW

**Review object:** GWZ `8120036df260ed506b283bc75e0589d30a208bf3`, garns `21e3e4c7000ffcbbab1eb1ab221b3b6426d205a1`, Phase 6 `bodies.gyld.py` candidate  
**Baseline:** GWZ `3993ccf3ba46b5addafa017806bd4e419452a22a`, garns `45d04f5f3b0b1867e04911827b8e4f4cb58506a1` via `git show/diff`  
**Date:** 2026-12-24 AEDT  
**Axis:** Fail-closed resolution. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three P2 findings. I pre-commit to GO on a revision resolving P2-1 through P2-3 as specified.

---

## 0. Evidence base

Verified tuple and pin twice. Read Mandate/Matrix, `library_protocols.rs`, native contracts, effects, selections and binding changes. Candidate wheel `snapshots(...).check(True,128)` returned `complete=True`, diagnostics `[]` for all three reproductions.

## Problem, requirement provenance, and scope

Owner authorized 38 historical library comparisons and negative controls. False completion violates lexical and type checking. Local Rust fixes and synthetic regressions suffice. Python `frontend/semantics.py:704–756,1171–1196` supplies reference behavior. No infrastructure prerequisite.

## 1. Findings

### [P2-1] Override compatibility compares spelling

`library.rs:1402–1418` accepts incompatible parameters.

```garns
module Base {private alias Key=Text; public replaceable policy Ready(k:Key):true}
module Child inherits Base {public alias Key=Integer; public override policy Ready(k:Key):false}
```

Compare resolved types in their respective frames. Expect `E_OVERRIDE_CONTRACT`, accept matching `Text`.

### [P2-2] Policy lookup bypasses parameters

`analysis/contracts.rs:79,112–115` silently authorizes against outer evidence.

```garns
module S {public extern context Access {enabled:Boolean}
public policy Ready(Access:Integer):Access.enabled} create S as app
```

Resolve locals first. Reject integer member access, accept renamed parameter.

### [P2-3] Evidence traversal skips unions

`analysis/contracts.rs:418–470` permits ordinary host evidence input.

```garns
module S {public extern context Access {enabled:Boolean}
public operation leak(x:Access|Text) {returns {x}}}
```

Traverse union arms. Require `E_HOST_EVIDENCE_INPUT` and `E_COLLECTION_DATA` for equivalent source fields. Accept `Integer|Text`.

## 2. Invariant analysis

Direct and list evidence, unknown task keys, invalid view projections and case 84 correctly rejected. No durable writes introduced.

## 3. Risks and next action

Selected probes lacked entry targets. Remediate and rerun strict controls.
