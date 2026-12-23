# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `1b8c331886a9f1efcc69a89668baf5ff8f561d57`, GWZ `8885fd2155e2d644852a3498ec9372a6f46a4e36`, DRAFT `phase5/relationships/switchexit.gyld.py`, 23 December 2026  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources, `git show HEAD:README.md`, isolated wheel and Phase 4 archive. Both HEADs verified unchanged at start and finish.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three P2 findings block acceptance.

---

## 0. Evidence base

Read both AGENTS files, GWZ instructions, architecture index, application requirements, plan Mandate/Review/Switch, route matrix, candidate authority, checkpoint, report v2 amendment and verdict, read and performance dispositions. Inspected `garns/{parser,_commands,_snapshot,_reports}.py`, graph entry points, `grammar.lark:93–126`, and `native/resolver/src/resolved_graph/build/application.rs:575–850`. Reviewed `exit.py`, `routes3` (442 passed), `realtraps` (six actionable failures, status 2), old/new/edge outputs and growth verdict. Ran installed help and paired in-memory probes.

## Problem, requirement provenance, and scope

The owner authorized Rust-only production semantics while retaining graph consumers. Parser customization removal, report v2 and timing dispositions do not waive Switch fidelity or OutputAndPending. The existing native installation suffices to demonstrate failures. Corrections belong in GARNS checked graph publication and regression tests. External dependencies, databases, migration execution and Phase 6 remain outside scope. No infrastructure prerequisite.

## 1. Findings

Shared reproduction using `/virtual/a.garns`, `parse_document`, then `from_documents` with that same key and entry:

```garns
world App {
 record R {id:Text X}
 resource Rows of R {identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

Every variant passed installed snapshot check and analysis with validated v2 reports and status 0. Phase 4 exposed the fields through `world("App").resources()[0].fields()`. Current publication raises `GraphError E_GRAPH_UNSUPPORTED` in each case.

### [P2-1] Ordinary field modifiers rejected

`application.rs:808–830` admits modifiers only for relationships. Substitute `x:Integer default 0`, `x:Text default "ok"`, `x:Text optional`, `x:Text immutable` or `x:Text key`. Local correction: consume checked modified fields. Assert ordered `id,x` and declared types live and after import for each.

### [P2-2] Documentation hides valid fields

`application.rs:746–763` rejects the grammar’s documented member wrapper. Substitute `/// hello` followed by a newline and `x:Text`. Local correction: recognize documented members. Compare field names and types against uncommented controls live and imported.

### [P2-3] Concrete generic rows rejected

`application.rs:593–617,736–742` rejects record formals even for concrete rows. Replace the record with `record R[type T] {id:T}` and use `Rows of R[Text]`. Publication must preserve applied environments. Test Text and Integer applications together for distinct identities and correct field types through import. This touches publication identity design.

## 2. Invariant analysis

Plain rows and original separate `Child.parent` relationships round-tripped with correct target, inverse and cascade. Help exposed command placement, defaults and proposal undo. README covered installation and removal. No fallback surfaced.

## 3. Risks and next action

Hold Switch for publication remediation and independent replay. Owner should verify pending order results before disposition.
