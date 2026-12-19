# Phase 5 Switch — STATE-AXIS REVIEW

**Review object:** GARNS fc73ccb6b3962bafe1400138cd132e6daae86570..6801e94b0faa21653c98e014ff203717f8ec9377, `dev-docs/architecture/proposals/native-migration/phase5/result.gyld.py` DRAFT  
**Baseline:** GWZ 873427c5a42852d1fd29efe9995891aaadb399e8, member above. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-19  
**Axis:** State, recovery and fail-closed behavior. Independent, adversarial, read-only and peer-blind.

**Verdict: NO-GO** — four P2 findings block.

## 0. Evidence base

Read workspace instructions, architecture README, application requirements, purpose outcomes, Switch, Phase 4 verdict, candidate, loader, snapshot validator, graph producer and CLI. Inspected committed diff and clean production/test paths. Prebuilt Python 3.13 `test_switch_goldens.py` passed all 22 rows. Ran in-memory probes below.

## Problem, requirement provenance, and scope

The owner authorized GARNS native production routing with parser-surface removals only. Switch requires parity despite partial native publication. Existing bindings suffice to reproduce failures. No dependency, driver, infrastructure or Phase 6 changes required.

## 1. Findings

### [P2-1] Incomplete graph publication — architectural

`native/resolver/src/resolved_graph/build/application.rs:241–243` rejects checked constraints. `world App {record R {id:Text} resource Rows of R {identity(id) supplied unique(id)}} create App as app build mainBuild {world app}` analyzes without diagnostics but `checked_graph` raises `E_GRAPH_UNSUPPORTED`. NativeFacts and SchemaUsability require same-session publication. Carry checked constraints through live and imported consumer views and assert identical ownership and contents.

### [P2-2] Cache payload corruption can change success — local

`build/library.rs:46–55,77–82` verifies the source digest independently of cached contents. In `world A {} create B as app build mainBuild {world app}`, changing only cached token B to A preserves spans and digest. Snapshot probe changed exit 1 to 0. Bind payload integrity to source and grammar, reject damaged entries and test this mutation against uncached analysis.

### [P2-3] Import failure loses location — local

`build/library.rs:34–35,95–106` supplies no origin for absent imports and reports unreadable imports as `E_INPUT`. Preserve importer position and `E_IMPORT_LOAD` as in `frontend/loader.py:121–132`. Test missing and invalid-UTF8 imports on line two through JSONL.

### [P2-4] Report integers use graph encoding — local

`build/library.rs:1186` returned a dictionary containing 5,000 digits for `module Data {public alias Huge=<5000 nines>}`. ExactValues requires JSON numbers in reports. Preserve numeric tokens through native and CLI serialization and test beyond Python’s default digit limit.

## 2. Invariant analysis

Pending Zeta/Alpha retained order, strict check and analysis returned 3, and checked publication refused with `E_INCOMPLETE`. Truncated cache JSON falls back to parsing. Cache corruption was simulated in memory, without disk writes.

## 3. Risks and next action

Merge corrections and repeat the full Switch gate. Passing fixed fixtures leaves richer consumer parity unproved.
