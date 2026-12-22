# InheritedSource — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/inheritedsource.gyld.py`, GARNS `c9ada3716887bf9373b6d168cfc3a2a5315e46c6`, GWZ `464dba0ce47995b52eb25f8fd81ae3eb7e8e0775`. Both verified at start and finish.  
**Baseline:** GARNS `02f9094`, GWZ `5363a73`, committed diffs and `git show HEAD:` for architecture index.  
**Date:** 2026-12-22 AEDT  
**Axis:** State retention, graph recovery and rejection of inconsistent links. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero focused findings. Prior State P2-1 closed by a local correction.

---

## 0. Evidence base

Read workspace rules, architecture index, inherited source scope and prior source binding verdict. Reviewed `runtime/query.rs:144–225`, `runtime.rs:614–644`, `facade.rs:111–127`, `import.rs:1019,1120–1145`, `source_bindings.rs:1–94,342–384` and `runtime_parity.rs:514–655`. `git diff --check` clean.

Ran installed isolated Python `-I -B` probes using `binding/all` across `examples`, `more`, `remainder` (21 equal states). Independently tested both visibility orders and spellings, repeated graph reads, alias heads, extra inheritance, lexical shadowing and single-edge mutations. Unit and installed logs showed 1,235 and 255 passes. Native log still incomplete at inspection. No full-suite conclusion drawn.

## Problem, requirement provenance, and scope

The owner commissioned the inherited first-component correction after the prior State P2-1. Direct lexical absence suppressed retention of a checked receiver, losing the terminal alias choice on reimport. The sole selected existential caller already has the checked resource. Following the existing scheduler result for multipart heads suffices. Lexical lookup still identifies detached file aliases. Production edits stay in Rust retention, with synthetic tests, Gyld and managed pins. No parser, SQL, dependency, importer or expectation changes required.

## 2. Invariant analysis

Both `x.L` and `a.x.L` retained `m.Links` when b was public and `m.Others` when c was public. Repeated serialization was stable. Independently replacing the terminal alias or resource with its sibling failed closed with `E_GRAPH_FORMAT` in all eight attempts. Intermediate redirects also failed. Extra inheritance and forwarded heads round-tripped. There are no changed durable writes, recovery procedures or locking rules.

## 3. Risks and next action

Separate preexisting inventory issue, outside this correction. `module A {} world Demo {create A as a shared inherit a} create Demo as demo build mainBuild {world demo}` passes analysis and yields a live graph but reimport fails at `import.rs:1137` with invalid world declaration inventory. Removing `shared inherit a` restores recovery. No existential expression executes the changed code. Investigate inventory production and validation separately before overall parity acceptance. File this focused verdict after remaining checks finish. No Phase 5 waiver.
