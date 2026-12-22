# GraphPair — CODE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/graphpair.gyld.py` at GARNS `185bdc5918ed9d9f27a7af9dcae561f8ea31f575`, GWZ `2b2fa59382d9e2435de5defe26a5953a4eb462fa`  
**Baseline:** GARNS `6ed1bd087b6a6eea1611f0b532d7a2768ed8ccb9`, GWZ `52b0ca48800182643a71ea3a07044efcff684726`, committed diffs and `git show HEAD:`  
**Date:** 2026-12-22 AEDT  
**Axis:** Code, independent, adversarial, read-only. Peer-blind. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Verified both HEADs before and after. Read workspace instructions, architecture index, committed README, mandate, inherited-source verdict, both diffs, `source_bindings.rs` 1–125 and 425–570, `runtime_parity.rs` 598–end, and graph code below. Ran isolated installed-wheel probes using `snapshots`, `parse_document`, `from_graph_json` and synthetic `binding/two` and `constcheck/world` variations. Installed tests passed 255. Unit log showed missing staged documentation and database test directories. Rust and scan logs were incomplete and reader unavailable at inspection.

## Problem, requirement provenance, and scope

The owner requested lexical alias precedence and world inventory recovery for shared local instances. Prior verdict records intact-import failures. Local Rust publication/import changes and tests are authorized. Parser, SQL, external dependencies and unrelated edits remain untouched. No infrastructure prerequisite. The blocker directly violates the requested preservation of local sharing and provider identity.

## 1. Findings

### [P2-1] Distinct providers with the same leaf collapse into one shared identity

`resolved_graph/build/application.rs` 244–268 deduplicates by target but emits receiver plus leaf. `text.rs` 618–652 omits provider identity from that marker key. `import.rs` 1106–1168 likewise keys shares by path.

```garns
module A {}
module B {public create A as a}
world Demo {create A as a create B as b shared inherit a shared inherit b.a}
create Demo as demo build mainBuild {world demo}
```

Check and analysis exit 0. JSON inventory repeats `n-7d7233463cc40e69` twice, both targeting `demo.b.a.A`. Reversing clauses leaves both targeting `demo.a.A`. Intact import fails `E_GRAPH_FORMAT: invalid world declaration inventory`.

Local correction within existing graph vocabulary. Disambiguate sharing identities by receiver and provider across publication and validation. Preserve direct uniqueness and reject standalone local redirects. Test both orders, repeated clauses, distinct IDs, exact targets and round-trip equality.

## 2. Invariant analysis

File `x` selected `m.Links`. Direct creation and direct alias shadowing selected `m.Others`. Independent head, terminal alias and resource substitutions all failed import. Simple local creation plus sharing round-tripped with distinct markers.

## 3. Risks and next action

Remediate P2-1 and rerun focused gates with complete staged inputs. No phase acceptance implied.
