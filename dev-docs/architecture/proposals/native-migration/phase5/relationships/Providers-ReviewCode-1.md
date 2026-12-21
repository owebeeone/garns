# Providers — CODE-AXIS REVIEW

**Review object:** GARNS cece13b12e966c3682b1e6720339374b99d0ad11, `phase5/relationships/providers.gyld.py` candidate  
**Baseline:** GARNS 528f7ce, GWZ e5342ba2b84905ddbc21e99f41db3cca43b70cc3. Read workspace and Git diff. Both heads verified before and after.  
**Date:** 2026-12-21  
**Axis:** Code and graph surface. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Read graph `__init__.py` and `api.py` cold, workspace instructions, architecture index, providers, verdict and lookupverdict, all seven changed files’ diff. All six assigned unittest modules passed (96 tests). Exercised public live and JSON APIs in memory.

## Problem, requirement provenance, and scope

Owner requested shared lookup and standalone identity alias closure with equivalent graph views. Rust lookup, retention and interning address observed failures within scope. No infrastructure prerequisite. Local graph validation suffices. External dependencies remain reference-only.

## 1. Findings

### [P2-1] Import recognizes only direct world shares

`native/resolver/src/resolved_graph/import.rs:591–609` requires a world-prefixed marker for each external declaration. `build/application.rs:235–264` emits markers relative to each sharing owner.

Using `test_inverse_lookup` constants, resolve `D+"module X {public shared inherit d} create X as x world App {public shared inherit x alias Parent=identity[Rows]}"+ROOT`. Check and analysis pass. Live inventory includes Parent and d.Rows. `from_graph_json(g.to_json())` raises `E_GRAPH_FORMAT: unlinked shared declaration`. Removing Parent also reproduces this underlying limitation. Direct sharing succeeds.

Validate transitive reachability through existing markers from the world, retaining rejection of disconnected providers. Test this alias and `query q(){select {Rows}}` round trips, identity and disconnected negative controls.

## 2. Invariant analysis

Visibility controls, diamond deduplication, nested ambiguity rejection, sibling misses and separate creation identities held.

## 3. Risks and next action

Correct importer reachability and repeat focused review. Whole Switch remains separate.
