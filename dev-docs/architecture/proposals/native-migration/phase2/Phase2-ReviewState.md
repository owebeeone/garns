# GARNS Phase 2 — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase2/result.gyld.py` and 11 companion changes, draft at GARNS `5114e25d145ad3d0317f672a05166be631a8153f`  
**Baseline:** GARNS `2e46d5ce4335b9274eea3fabf7ea61a3a37e1ee0`, review GWZ `54b125e1d38f5a27c3545889f5ee7bd4f04fcbc2`. Both review heads verified unchanged at start and finish.  
**Date:** 19 December 2026  
**Axis:** State, failure and recovery. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — One P3 coverage finding. No blockers.

## 0. Evidence base

Read workspace instructions, architecture index, application requirements, outcomes, Slice, Phase 1 inventory and verdict excerpts, all 12 committed diffs, `build.rs` 42–204, parser bindings and measurement verifier. The permitted prebuilt `python -B tests/test_native_schema_slice.py` exited zero. I inspected the instrumentation and benchmark changes without rebuilding or rerunning measurements.

## Problem, requirement provenance, and scope

The owner authorized a checked synthetic configuration and workload labels. Existing application resolution required sources. Reusing the selected resolver over immutable native trees and deferring syntax imports fits LoadedCst and SchemaUsability. No external dependency, driver or migration changes required.

## 1. Findings

### [P3-1] Native reopen attempts escape the source trap

`tests/test_native_schema_slice.py` 94–104 passes basenames, deletes temporary copies elsewhere and intercepts Python opens. `phase2/trap.py` 17–28 instruments parsing only. A discarded native `File::open(entry)` during resolution would pass despite Slice forbidding reopen. No such access found. Add a native file-access probe covering the logical paths and demonstrate detection with that positive control on success and failure.

## 2. Invariant analysis

Fresh sessions isolate retries. Three semantic failures preserved spans and empty output. Live and imported identities matched within each graph. Projection completes before writing. Both measurement print paths carry workload labels.

## 3. Risks and next action

Stream durability remains caller-owned. Record P3-1 for follow-up.
