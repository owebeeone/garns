# Resolver engine redesign: failures, design and plan (DRAFT, revision 4)

Status: draft, revision 4, 15 November 2026.

**Owner rulings in force**
- The defaults of DR-1 to DR-9 in section 2.11. DR-2 and DR-8 are worded differently since the owner accepted them, so they are marked for re-confirmation.
- The size stop rule: work stops at 100% over a ceiling (section 3.9).

**Review history**

| Revision | Content hash | Kept as | Reviews | Verdict |
|---|---|---|---|---|
| 1 | `585e8c97…` | `ResolverEngine-Redesign-evidence/DRAFT-revision-1.md` | `-ReviewConsistency.md`, `-ReviewSafety.md` | NO-GO, both axes |
| 2 | `97da2678…` | `ResolverEngine-Redesign-evidence/DRAFT-revision-2.md` | `-ReviewConsistency-2.md`, `-ReviewSafety-2.md` | NO-GO, both axes. No new architectural root cause; both reviewers pre-committed to GO. |
| 3 | `de7d459e…` | `ResolverEngine-Redesign-evidence/DRAFT-revision-3.md` | `-ReviewConsistency-3.md`, `-ReviewSafety-3.md` | Safety GO. Consistency NO-GO on one non-architectural P2, with a pre-commitment to GO. |

This revision is the third round permitted by the review loop: non-architectural corrections only. It resolves the round-3 findings as mapped in `ResolverEngine-Redesign-DesignAndPlan-RemPlan-3.md`. No phase is authorised to start, and no code has been written.

**Evidence base**
- The code base review of 14 November: [codebase-review-2026-11-14/README.md](codebase-review-2026-11-14/README.md), with per-finding evidence in [Findings.md](codebase-review-2026-11-14/Findings.md).
- Five fact sheets compiled from the code at `c9255ad`, in [ResolverEngine-Redesign-evidence/](ResolverEngine-Redesign-evidence/):

| File | Contents |
|---|---|
| `dependence-rules-and-d9.md` | The dependence model, derivation rules R1–R21, and the D-9 derivations |
| `pinned-cases.md` | Mandatory siblings, exhaustion, the body barrier, cycles, limits, effects, pending results |
| `surface-and-crates.md` | Inbound dependencies, engine surface, `RouteAudit`, crate layout, carried files, in-source tests, line accounting |
| `test-capture-inventory.md` | How tests obtain outcomes, session scripts, term shapes, diagnostics, growth tests |
| `section1-citations.md` | Every citation and count in section 1, re-derived |

**Conventions**
- All line references are to lane commit `c9255ad` (`garns-wz-resolver-unification/garns`, branch `codex/resolver-unification`).
- Paths are relative to `native/resolver/src/templates/` unless they start with `native/`, `tests/` or `dev-docs/`.
- `RS/` abbreviates `retained_selection/`, and `SU/` abbreviates `retained_selection/source_uses/`.

## 0. Scope

### Deliverables

1. A redesigned resolver engine for the template, variadic and concept core. Today that is `native/resolver/src/templates/**` plus `packs.rs`, `intern.rs` and `stack.rs`: 31,648 lines in 87 files at `c9255ad`.
2. A neutral test corpus, captured from the existing engine, with a runner that the new engine sits behind.

### May change

- `native/resolver`:
  - the engine is replaced, and `templates/` becomes a facade (section 2.9);
  - `templates/parity/**` and `examples/template_parity.rs` are deleted;
  - its tests and the in-file tests of `src/application.rs` are adjusted;
  - `declarations/`, `cst.rs`, `intern.rs` and `stack.rs` move to `garns_decl` with re-exports. The only edits are 14 widenings from `pub(crate)` to `pub`.
- New members of the main workspace under `native/`: `decl`, `kernel`, `engine`, `cases` and `conformance` (section 2.2).
- `native/oracle`: a separate Cargo workspace holding the frozen oracle. The main workspace excludes it (section 3.1).
- `native/Cargo.toml` (its member and exclude lists) and `native/Cargo.lock`.

### Reference-only

- The grammar, `native/syntax`, `native/parser`, external dependencies, the Python frontend and its tests, the examples and the application corpus.
- `native/parser` and the Python tests compile and pass unchanged, because the product crate keeps every path they use (section 2.9).
- `native/values` is not changed (DR-6).
- No external dependency is added. In particular, the structure lint does not add `syn` (section 3.10).

### Out of scope

- Graph format version 2 and the native application checker. Both stay on the preservation branch.
- The ordinary language beyond what `c9255ad` resolves.
- The `prototype.rs` resolver, which `native/parser` uses and which stays as it is.
- A full language reference. Section 3.11 defines the smaller rule index this plan needs.
- The Python `tools/template_*.py` scripts. Section 6 records them as a follow-up.

### Default on language behaviour

This plan changes the representation, not the language.
- The decided rules stay in force unless a ruling in section 2.11 says otherwise. These are D-9 to D-29, and the causal contract, including line 7: "Only an actual-argument-dependent failure in an allowed immediate context may reject a candidate".
- Where the old engine contradicts a decided rule, the rule is the expectation. Each such difference is filed as "oracle wrong" under that rule (section 3.5).
- Where the rules are silent, the old engine's behaviour is the expectation, recorded with a rule-index gap (section 3.11).

## 1. The failures, exactly

Every citation was re-derived at `c9255ad`; the derivations are in `section1-citations.md`.

### 1.1 Wrong answers (reproduced)

The probe tests are in `codebase-review-2026-11-14/evidence/gap_probable_defects.rs`: 26 tests in three groups (7 `bm4_`, 10 `f5_`, 9 `aa_`).

| Revision | Result |
|---|---|
| `c9255ad` | 10 pass, 16 fail: 6 `bm4`, 4 `f5`, 6 `aa` (`review/gap-oracle/defects-c9255ad.log:702-719`) |
| `079e9a1` | the same 16 fail |
| `e6f7502` | 24 tests; 20 pass, and the 4 failures are the `f5` tests |

| Id | Program shape | Expected | Actual | First seen |
|---|---|---|---|---|
| W1 | `module F[...Xs] { public alias R = Pair[Xs..., Integer] }`, query `F[Text].R`. Also `Pair[Xs..., Integer, Text]` with `F[]`, `Triple[Boolean, Xs..., Integer]`, value formals, and `Lead[type A, ...Rest]`. | `Pair[Text, Integer]` | `E_INTERNAL` "binder operand was not scheduled" | After `e6f7502` |
| W2 | `module Need[module M:Required.Surface]`, query `Need[Names.G].R`, where `Names.G` aliases a conforming module. Also alias templates, signature and record constraints. | The same answer as the direct spelling `Need[Good].R` | `E_INTERNAL` "structural compatibility must be requested from the scheduler". In one session the answer changes once the direct spelling has been asked. | After `e6f7502` |
| W3 | Alias `Broken = Bag[As.Missing..., Bs.AlsoMissing...]` inside `Outer[...As].Inner[...Bs]`, probed from a `supports` guard in which the caller supplies only one of `As` and `Bs`. | Hard `E_MEMBER`: the other failure is fixed for that caller | The fallback is selected silently. The answer flips with the order of the two arguments in the alias body. | Present at `e6f7502` |

**W1 mechanism**
- For a fixed formal, `source_binding_request` asks the scheduler to form a written argument only when `inputs[segment]` is itself written (`source_binding.rs:711-713`). It has no loop to step past a captured pack.
- `next()` (`:227-247`) leaves `segment` on a captured pack until the call after its last element (`:241-242`).
- So no request is issued, and `supplied` (`:290-314`) falls through to `form` (`:261-276`), which always returns `E_INTERNAL`.
- The check `state.offset != 0` at `:714` can never be true there.
- Four functions read the same cursor, each advancing it its own way: `next`, the fixed branch at `:710-730`, the pack-slot branch at `:688-709`, and admission at `:525-575`.

**W2 mechanism**
- The scheduler files its compatibility answer under the argument's written term (`SU/application.rs:1107`, `RS/source_contract.rs:35`, `:60-64`).
- The binder looks the answer up under the unaliased term (`binder.rs:108`, `source_binding.rs:1122`, `admission.rs:42`).
- For an alias argument the keys differ, the lookup misses, and the structural plan returns `E_INTERNAL` (`admission.rs:47-52`).

**W3 mechanism**
- `zip_failures/required.rs:11-18` retains nothing when both failures are ordinary.
- Its seven callers each test the later failure against the local token and drop a soft one: `SU/application.rs:960`, `source_binding.rs:1059`, `SU/scalar.rs:530`, `SU/description.rs:350`, `SU/recovery.rs:106`, `index_uses.rs:67` and `retained_value_eval.rs:490`.
- `SU/builtin.rs:75-82` and `SU/recovery.rs:133-139` drop a later soft sibling without that call.
- `SU/recovery.rs:99-101` drops a sibling of an untyped empty list.

**Rules behind the expectations**

| Item | Governing rule |
|---|---|
| W3 | DR-7 (accepted) |
| W1 | The concatenation and binding rules of the variadic design (`VariadicTemplates-ImplementationPlan-DRAFT.md` D2, D3 item 4 and section 5.2). Confirmed as a decided expectation by DR-13. |
| W2 | Alias transparency (`RustResolver-CausalContract.md` row T-L105, line 136). Confirmed by DR-13. |

### 1.2 Structural failures

| Id | Failure | Evidence at `c9255ad` |
|---|---|---|
| S1 | **A task is not a function of its key.** | Jobs are keyed by application only, and the first creator fixes `at`, `scope` and `depth` (`retained_selection.rs:185`; Plan literal `:385-403`). Formal returns `Output::Stage(Ok(()))` (`RS/tasks.rs:312`) and mutates the frame (`:367-377`). `job.evaluations[owner]` is inserted by the requester (`RS/tasks.rs:489`) and read at `RS/call_task.rs:26` and `RS/value_task.rs:18`. 497 `host.borrow` sites. |
| S2 | **Two memo layers.** | `Runtime::new` per root query (`retained_selection.rs:435`). Session maps are read and written by tasks (`RS/source_task.rs:110-112`, `:342-348`, `:489-498`; `RS/completion.rs:12-51`). Re-entry evicts seven maps (`retained_selection.rs:336-354`). |
| S3 | **Results are untyped per key.** | `Operation` has 14 variants, `Source` 12 and `Output` 11. 30 `let Output::` destructurings, 28 of them ending in `unreachable!()`. 85 `unreachable!(` in all. |
| S4 | **Soft versus hard is encoded three ways.** | Closed evidence sets (`zip_failures.rs:204-264`). 56 `FailureCause::Ordinary(<closed>)` constructions. Code strings: 13 classifier functions with 29 external call sites, 13 direct comparisons plus 2 in the parity harness, and one message-text comparison (`rules.rs:199-201`). |
| S5 | **No single place classifies a failure.** | 15 hand-assembled classification sites (`section1-citations.md`, S5). |
| S6 | **The cause model is three unrelated mechanisms.** | Token sets, zip facts, and `Required` pairs under `Zip`. Three copies of one sum type: `FailureCause`, `CheckCause`, `CachedCause`. `Evidence` and `Recipe` converted at `guard_proofs.rs:512-541` and `:543-621`. The zip design reads: "A sufficient structured constraint record is therefore necessary; a general new Boolean proof algebra is not adopted by this proposal." (`Resolver-ZipFailure-Design.md:15`) |
| S7 | **Caller identity leaks into shared work.** | Causal keys carry the caller's token (`RS/source_uses.rs:53-57`), against `execution.rs:3-5`. A mutable flag and an overloaded `Option` sit on a shared seed (`guard_projection.rs:31-43`). 955 lines of rebasing. |
| S8 | **Two evaluators for one written reference.** | Plain route (`RS/source_task.rs:180-286`) and causal route (`RS/source_uses.rs:59-88`), each calling the other. Plain versus causal: 4 files, 3,605 lines. Token versus recipe: 11 files, 5,628 lines. Three scalar walkers, one of them unreachable. |
| S9 | **Binding and admission are implemented several times.** | Three binding schedules. A 17-function supply protocol in `source_binding.rs` (1,184 lines). Four admission layers joined by the Session map `compatibility`. 8 `E_INTERNAL` protocol errors. |
| S10 | **Depth is a hidden input to memoised results.** | The first requester fixes depth (`RS/source_task.rs:252-255`). 47 of 63 query-layer functions take `depth`. Reuse flags: `reusable` 95, `execution_complete` 79, `contextual_failure` 38. The re-anchoring flag `failure_at_callsite` 45. |
| S11 | **Cycle reporting has three routes.** | `RS/source_task.rs:913-963`; `retained_selection.rs:466-538` with `RS/cycle_projection.rs`; the `E_INTERNAL` fallback at `:582-606`. Pointer keys at `:444` and `:469`, and an `Arc` token on the diagnostic. 57 pointer-cast keys. |
| S12 | **No internal boundaries.** | Session has 50 fields. 37 `impl Session` blocks. 73 files use `use super::*;`. `GuardProofs` has 23 fields, accessed 257 times in 25 files. |
| S13 | **Migration residue in production code.** | Parity harness: 1,796 lines. `RouteAudit.root` and `.in_task` are never written; `.scheduler` and `.helpers` are. Counters: 102 fields, 0 production reads that decide or output anything. 890 unreachable lines. 188 identifiers contain "retained". |
| S14 | **Oversized units.** | 7 files over 1,000 lines. 45 non-test functions over 120 lines hold 8,550 lines (27.0%). The longest is `RS/tasks.rs::task`, at 436 lines. |

### 1.3 Open gaps

- **Unsupported exits.** 15 in the engine and 2 in `native/resolver/src/application.rs` return `E_SCHEDULER_UNSUPPORTED` (DR-9, step 1.4).
- **Token-text comparison.** Requirement clauses are compared by token text (`specializations.rs:225-265`), and formal constraints by token spelling (`binding.rs:330-338`). A required member carrying a `requires` clause is rejected unevaluated (`admission.rs:138-159`). DR-10.
- **20 concept differences with no ruling** (`RustResolver-Continuation-Log.md:582-585`): 12 are X-6, 4 are ambient pending bodies, and 4 are truth-versus-validity causes. DR-11.
- **Inherited bindings under `supports`.**
  - At `c9255ad`, an ordinary failure on an inherited binding counts as owned (`retained_support_composition.rs:393-397`, `:450`).
  - A zip length fact on an inherited binding does not count as owned (`zip_failures.rs:237-256`; pinned at `scheduler_review_regressions.rs:259-302`).
  - Contract line 7 and D-25 support only the second. DR-12.

### 1.4 Evidence failures

- **Variadic expectations are mostly self-generated.**
  - Commit `6d820a6` removed the last readers of the hand-written rows.
  - Snapshots are rewritten from the implementation when `GARNS_UPDATE_GRAPH_GOLDENS=1` (`tests/support/graph_golden.rs:67-71`).
  - The 140 hand-written rows pass at all three revisions, but only 2 of them expect an error.
- **Tests pin internals.** `counters.` appears 349 times in 34 test files, and `route_audit` 172 times in 20.
- **No second implementation of variadics.** The Python frontend rejects every pack form (`garns/frontend/resolver.py:16-31`).

## 2. Design

### 2.1 Principles

1. A query's key is its whole input, and its result type is fixed by its key type.
2. One memo, owned by the runtime, for the life of the session. Each outcome is either stable or scoped to one root run (section 2.4).
3. A shared result never mentions a caller. Dependence is recorded against the producer's own inputs and projected at each application site.
4. A failure keeps every mandatory condition, each with its own fault. Whether it is soft is decided by one function, at a classifying boundary (section 2.6). A boundary that classifies for a candidate owns only that candidate's actual inputs.
5. One evaluator, one binder, one admission path.
6. Dependencies between crates point one way, and the compiler enforces it.

### 2.2 Crates

The layout comes from the import graph (`surface-and-crates.md` sections 4a–4d).

| Crate | Contents | Source | Target (stop at 100% over) |
|---|---|---|---|
| `garns_decl` (`native/decl`) | `cst.rs`, `intern.rs`, `stack.rs` and `declarations/**`, at the same crate-relative paths | Moved from `garns_resolver`. The only edits are 14 visibility widenings. | 3,224 |
| `garns_kernel` (`native/kernel`) | Pack store, runtime, persistent sets, terms and environments, canonical identity, matcher, binder schedule, `Facet`, `InputPath`, `FaultKind`, the dependence and cause algebra, the work record | 5,710 lines copied from `c9255ad` (section 2.10), plus new modules | 7,000 |
| `garns_engine` (`native/engine`) | Queries, the single evaluator, selection, classification, cycle and limit policy, diagnostic rendering | New, porting logic by reading | 12,000, plus the 562-line operator shim (DR-6) |
| `garns_resolver` (`native/resolver`) | Product crate: the facade `templates`, `application.rs`, `prototype.rs`, `resolved_graph/**`, and re-exports | Existing. The old engine stays in it until step 5.2. | Shrinks by 31,485 at step 5.2 (the other 163 lines move in step 2.1) |
| `garns_cases` (`native/cases`) | Case types, comparison and rendering specification. Depends on the standard library and `serde_json` only. | New | 800 |
| `garns_conformance` (`native/conformance`) | Runner, engine adapter, ledger, growth generators, structure lint | New | 2,000 |
| `garns_resolver` in `native/oracle` | The whole `native/resolver` crate at `c9255ad`, in its own Cargo workspace (section 3.1) | Copy | frozen |

**Dependency direction**
- Main workspace: `garns_syntax ← garns_decl ← garns_kernel ← garns_engine ← garns_resolver`, and `garns_values ← garns_engine`.
- `garns_conformance` depends on `garns_engine`, `garns_decl` and `garns_cases`. The oracle's replay binary depends on `garns_cases` only.
- The oracle is not in the main workspace. Nothing in the main workspace can depend on it. It reaches `garns_syntax` and `garns_values` through path dependencies, and both are reference-only.

**Re-exports**

| Crate root | Declarations |
|---|---|
| `garns_decl` | `pub mod cst; pub mod intern; pub mod stack; pub mod declarations;` |
| `garns_kernel` | `pub use garns_decl::{declarations, intern};`, plus a parent module re-exporting what `templates/mod.rs:52-54` re-exports today |
| `garns_resolver` | `pub use garns_decl::{cst, declarations, intern, stack};` |

**Copy, not move, for kernel files.** Until step 5.2 the old engine in `garns_resolver` keeps its own copies of the carried files, untouched. The old engine has 152 more `counters.` sites and 16 more `.frame(` calls, so an edited shared `Store` could not serve it. The duplicates are deleted at step 5.2. Budgets count the new crates only.

### 2.3 Query contract

```rust
pub trait Query: Copy + Eq + Hash + Into<AnyKey> + 'static {
    type Outcome: 'static;                         // fixed by the key type; immutable once published
    fn run<'r>(self, cx: Cx<'r>) -> LocalFuture<'r, Self::Outcome>;
    fn retire_on_cycle(self) -> bool { false }     // which keys a stalled SCC may cut (section 2.8)
}

pub fn cost(requester: &AnyKey, requested: &AnyKey) -> u32;   // depth charged per edge (section 2.8)

impl<'r> Cx<'r> {
    pub fn db(&self) -> &'r Db;                    // declarations, interners, store; no result tables
    pub async fn get<Q: Query>(&self, q: Q, label: EdgeLabel) -> Rc<Q::Outcome>;  // the only request path
    pub async fn all<Q: Query>(&self, qs: impl IntoIterator<Item = Q>, label: EdgeLabel) -> Vec<Rc<Q::Outcome>>;
}
```

**`EdgeLabel`.** Each request carries the phase it is made in, its position, and its call index (section 2.8).

**`Db`.** It holds the linked declarations, the kernel `Store` with its interners, the runtime memo and the work record, and no other tables. Engine modules are `Query` implementations and free functions, and none adds a field to `Db`. The lint enforces this (section 3.10).

**Runtime changes** (step 2.3)
1. The runtime lives for the session.
2. Each completed outcome carries a `Lifetime`. `Run` outcomes are evicted when the root run ends.
3. Depth is charged per edge by `cost`. A request answered from a completed outcome is free and is not checked against the limit.
4. A stall reports each SCC with its members and its labelled request edges.
5. Metrics are readable through `Db::metrics()`.

`Abort` is kept only for internal invariant failures. They are never memoised and are reported as `E_INTERNAL` at the root.

### 2.4 Outcomes, faults and lifetimes

```rust
pub enum Outcome<T> {
    Known { value: T, deps: Facets<Dep> },        // six dependence sets, one per facet (section 2.5)
    Pending(Obligations),                         // semantic deferral; a completed outcome
    Failed(Failure),
}
pub struct Failure { conditions: Rc<[Condition]> }    // a conjunction, in authored order; never empty
pub struct Condition { fault: Fault, kind: ConditionKind }
pub enum ConditionKind { AnyOf(Dep), Zip(Rc<[(u32, Dep)]>) }   // Zip deps are Shape-facet atoms only
pub struct Fault { kind: FaultKind, anchor: Anchor, detail: Detail }
pub enum Anchor { Site(SiteId), Requester }      // the consumer re-anchors; no pointer comparison
pub enum Lifetime { Stable, Run }
```

**Faults**
- `FaultKind` has one variant per diagnostic code (48 today). `permits_rejection()` and the other `rules.rs` tables become methods on it.
- The code string exists only in the renderer. `FaultKind` lives in `garns_kernel`, because the binder and the matcher construct faults.

**Lifetimes**
- An outcome is `Run` when any of these holds:
  - any of its conditions has `FaultKind::Limit`;
  - it is a cycle outcome of a projected SCC (section 2.8);
  - it read a `Run` outcome.
- Otherwise it is `Stable`. The runtime computes this from what the task read; no task sets or reads a flag.
- This replaces `reusable`, `execution_complete`, `contextual_failure` and the `source_results` table.
- `Anchor::Requester` replaces the re-anchoring flag `failure_at_callsite`.

### 2.5 Dependence: atoms, facets and derivation

**Atom.** An atom is `(InputPath, Facet)`, as at `c9255ad` (`recipe_sets.rs:16-20`).

`InputPath` (`guard_projection.rs:10-21`) has these variants:

| Variant | Denotes |
|---|---|
| `Root(sym)` | The binding of `sym` in the producer's input environment. It may be a formal of an enclosing instance. |
| `Binding(parent, sym)` | `sym` inside the instance environment of the module value at `parent` |
| `Element(parent, i)` | Element `i` of a pack or list |
| `Slice(parent, a, b)` | The sub-pack `[a, b)` |
| `Argument(parent, i)` | Actual argument `i` of an application |
| `Family(parent)` | The head family of an application |
| `Target(parent)` | The target of a transparent declared type |
| `Reference(parent)` | The reference of a non-transparent declared term |
| `Surface(parent)` | The module inside a surface term |

`Facet` is one of Value, Kind, Type, Validity, Shape and Member. Both enums move into `garns_kernel`.

**Dependence of a value.** Every known value carries `Facets<Dep>`: six atom sets, hash-consed in the persistent set store. The empty set means closed.

**Derivation rules.** R1–R21 in `dependence-rules-and-d9.md` section 2 are normative for this design; each cites its contract sentence and its `c9255ad` code site. This design supersedes three of them:
- **R2b** (member-node classification). Replaced by the transparent member probe of section 2.6.
- **R14** (probe-token ownership). Replaced by the owned sets of section 2.6.
- **R15's validation test.** Replaced by the caller-independent mandatory-operand rule below.

The rules that decide pinned outcomes:

| Rule | Operation | Dependence |
|---|---|---|
| R1 | Reference to a bound formal | V, M and S come from the bound use. K is closed unless the formal is a pack. T is closed for a non-value formal. For `value F:C`, T is the dependence of `C`; for an unconstrained `value F`, T equals V. |
| R1b | Written name or literal | All six facets closed |
| R2 | Member access `R.Name` | A missing member fails on `(R, M)` only. On success the member's facets are joined with `(R, M)`. |
| R3 | Admission of argument A | The deciding facet follows the code and the slot (`rules.rs:159-177`). The cause is computed in the caller, on A's use. |
| R4 | Default of a callee formal | Bound to the default's own use, formed in the callee's binding so far. Projected like a supplied argument. |
| R5 | Enclosing instance's formal | `Root(sym)`. At an application site it is looked up in the receiver's use environment. When the consumer is inside the same instance, it passes through as an ambient atom. |
| R7, R9 | List index, pack index | Selection depends on `(L, S)` and the index's V. The result's facets are the element's own, joined with the selection. |
| R10, R11 | Expansion, zip | Shape is the join of `(X, S)` for each expanded pack. A mismatch gives one Zip condition. |
| R12 | Arithmetic and comparison | A type error reads the operand's T, never its V. V is the join of the operands visited. |
| R13 | `evaluate(e)` | No boundary. A failed concept application under `evaluate` is closed. |
| R14 | `supports(e)` | A classifying boundary (section 2.6) |
| R15 | `and`, `or`, `implies` | V is the join of the decisive operands only. Operands after a deciding false (for `and`) or true (for `or`) are not evaluated. After a failing operand, the remaining operands are still evaluated for validation, unless that failure is fixed. The failures are combined with `and`. The first failing or pending operand gives the value. |
| R17 | Specialization guard | A false value rejects with no dependence test (D-20). A failure is classified. |
| R18 | `requires all`, `requires` | The failure cause is the requirement's V |
| R19 | Selection | The candidate cause is its pattern pairs, admission facets, default validity, replay and guard V. The chosen application's M is the receiver's M joined with the choice. |
| R20 | Alias transparency | A name alias, member alias or alias template passes its body's result and failure through, projected. A `type` definition closes a body failure. |
| R21 | Projection at a site | Atoms rooted at a callee formal are replaced by that facet of the use bound at that path. Other atoms pass through. |

**Operations.** All are pure functions in one kernel module.

| Operation | Meaning |
|---|---|
| `join` | Union, facet by facet |
| `decisive` | R15 |
| `and` | Concatenates conditions in authored order, dropping only exact duplicates |
| `project` | R21, applied to facets and to every condition. Zip entries project their shape deps only. |
| `close` | Every condition becomes `AnyOf(∅)`; faults and order are kept (the barrier) |
| `any` | Exhaustion: one condition over the union of every candidate cause's atoms, with the selection's fault. This is deliberately lossy and matches `retained_projection.rs:115-162`. |
| `classify` | Section 2.6 |

**Mandatory operands**
- Mandatory operands are:
  - the arguments of an application, including the elements of every expansion in its argument list;
  - the operands of a scalar operator;
  - a receiver and its index;
  - the operands of a Boolean operator after a failing operand (R15).
- After a failure in one mandatory operand, the later ones are still formed, unless every condition gathered so far is fixed (`AnyOf(∅)`, or a fault that never permits rejection). Their failures are combined with `and`, and nothing is classified at formation.
- This follows contract line 7: "Mandatory independent-sibling validation still applies after a dependent failure". It replaces the old per-site test against the local token.
- Where the replacement changes an outcome, the old engine is wrong under line 7. An example is `scheduler_aliases.rs:144-182` with Pick's guard changed to `evaluate(M.Key=="key" and Empty.Key==1)`: the design gives hard `E_MEMBER`, while `c9255ad` gives `Text`. Such a case is filed in the ledger as oracle wrong, with an authoritative case (section 2.7).

**Pending**
- In formation, a pending mandatory operand contributes no condition and does not stop the evaluation of its siblings (`SU/application.rs:933-935`). A failure takes precedence over a pending sibling.
- In a Boolean operator, the first failing or pending operand gives the result (R15).
- Selection of an application whose actual arguments are dependent is `Pending`, once argument formation has succeeded (`RS/completion.rs:341-344`).
- A pending guard keeps its candidate eligible and ranked (D-20, 2a).

### 2.6 Classification, ownership and the body barrier

**Classify**
1. A condition is satisfiable for an owned set when its fault permits rejection and either:
   - it is `AnyOf(d)` and `d` contains an owned atom; or
   - it is `Zip`, and some length `L` exists such that every entry whose length is not `L` has a shape dep containing an owned atom.
2. A failure is soft when every condition is satisfiable, and hard otherwise.
3. The reported fault is that of the first condition, in authored order, that is not satisfiable. If all are satisfiable, it is the first condition's fault.

This is C1 with C2 (`zip_failures.rs:204-288`, `required.rs:138-162`), applied to every condition kind.

**Classifying boundaries and owned sets.** There are two kinds of boundary.
- **Candidate boundaries** decide whether a candidate is rejected. They own only that candidate's actual inputs (contract line 7, D-22, D-25, `guard_projection.rs:33-35`).
- **Instance boundaries** are `supports` probes in a producer that has no candidate. They decide only whether the probe is false, so contract line 7 does not apply to them.

| Boundary | Owned atoms | Not owned |
|---|---|---|
| A candidate's own checks: default formation, admission, replay, and a failing non-`supports` guard | Atoms rooted at the primary's formals, including those bound by the primary's own default; captures, through their capture paths; the specialization's own defaults, as far as they read owned inputs | Inherited lexical bindings (ambient atoms) of either condition kind (DR-12); closed text; a callee's omitted default |
| A `supports(...)` probe of a candidate: a guard of a specialization | Atoms that resolve to that candidate's actual inputs, as above, plus the specialization's own defaulted formals even when their default is closed text. That last part is pinned: `g6au_nested_supports.rs:243-287` (`Need[Z]`) and `g6au_retained_concept_permissions.rs:26-85`. | Inherited lexical bindings of either condition kind (DR-12); closed text written in the probe; a callee's omitted default |
| A `supports(...)` probe at an instance boundary: in a primary's `requires all` or `requires`, in a concept body, or in any other producer that is not a candidate | Every binding of that instance's environment, including inherited bindings and the instance's own defaults | Closed text written in the probe; a callee's omitted default |
| `evaluate(...)` | No boundary | |

**What an instance boundary produces.** A soft failure makes the probe `false`, and the failure's atoms become its V (R14, R18). Those atoms are then projected like any other dependence, and they are classified again at the next candidate boundary. This is pinned by D-9 row 13 and the trailing program of `probe_sources.rs:312-323`.

**Unconditional outcomes.** A false guard rejects. A pattern mismatch rejects. A captured formal's admission failure with one of the five codes in `rules.rs:34-40` rejects.

**Candidate outcome**

```rust
pub enum CandidateOutcome { Selected(Rc<BoundFrame>), Rejected(Failure), Hard(Failure) }
```

`Hard` keeps the whole failure. A failed selection reaches its consumers as a `Failure`:

| Selection result | Failure seen by consumers |
|---|---|
| Entry requirement failed | The entry requirement's cause |
| A hard candidate | That candidate's failure (the first in registration order) |
| Fallback requirement failed | The fallback's cause |
| Exhaustion | `any` of the candidate failures, joined with the fallback's cause under D-19 |
| Ambiguity or duplicate | A fixed failure |

Each outer consumer projects the failure and classifies it again at its own boundary. Three results are closed instead:
- the hard result of an inner `supports` probe;
- a hard framework stage error;
- a failed formal slot (`retained_candidate.rs:494-502`).

**Worked example: `tests/scheduler_aliases.rs:144-182`**

1. Pick's guard `evaluate(M.Key=="key")` fails with `E_CONSTANT_RUNTIME`, with condition `AnyOf{(Root(M), M)}`. `M` is Outer's formal and is inherited by Pick, so the atom is ambient at Pick's candidate and the candidate is hard. The failure is kept.
2. Selection of `Pick[1]` fails with that failure. The alias `Outer.Result = Pick[1].Result` passes it through (R20).
3. At `Use`'s probe `supports(Outer[M].Result)`, projection through the site `Outer[M]` replaces `Root(M)` (Outer's formal) with the facet of `Use`'s own `M` (R21). That atom is owned, so the failure is soft: the probe is false and `Use` rejects.

Pinned results: the root `Outer[TypeKey].Result` (no boundary) is hard `E_CONSTANT_RUNTIME`, and `Use[TypeKey].Result` is `Text`.

**Member probes.** `supports(F[a].X)` is not a boundary of its own.
- The member alias body is transparent (R20). Its failure is projected through the site `F[a]` to the probing candidate's boundary, and classified there (D-25).
- Unlike `c9255ad`, the member value is not classified inside a shared member node whose frame owns all of `F`'s inputs (`RS/tasks.rs:451-456`).

**Body barrier.** `close` is applied, and only here:

| Failure source | Code site at `c9255ad` |
|---|---|
| A failure in the body of a selected concept | `RS/completion.rs:231-238` |
| A false or failing entry requirement of the selected concept | `:182-199` |
| A concept consumed by a non-`supports` call | `RS/call_task.rs:115-117`, `:341-344` |
| A concept body failure reached under `supports`; the selection and interface failures stay classifiable | `RS/call_task.rs:314-340` |
| A `type` definition body | `RS/source_uses.rs:353-359` |
| A field's declared type | `SU/description.rs:219-237` |
| A member read by a consumer that is not a probe | `RS/member_task.rs:307-310`, `:542-546` |

Name aliases, member aliases under a probe, and alias templates are transparent.

Pinned:
- `tests/g6au_retained_concepts.rs:263-305`;
- `tests/probe_sources.rs:590-609`;
- `tests/scheduler_variadics.rs:621-633`;
- `tests/g6au_retained_concept_permissions.rs:26-86`.

### 2.7 Worked derivations

**The 20 D-9 programs** (`tests/probe_sources.rs:216-308`). Query `Choose[Present]` with `Choose[M] requires supports(<call>)`. All 20 are pinned hard `E_TEMPLATE_REQUIREMENT` at line 3. In every row, the cause that reaches Choose's candidate holds no owned atom.

| # | Call | Deciding atoms in the producer | What is written at that path |
|---|---|---|---|
| 1 | `Need[Missing]` | `(X, M)` | `Missing` |
| 2 | `Need[Missing]` through alias `Key` | `(Xs[0], M)` | `Missing` |
| 3 | `Need[]` | `(X, M)` | Need's default `Missing` |
| 4 | `Need[Container[M, Missing]]` | `(X.<Y>, M)` | `Missing`; `M` sits at `X.<X>` |
| 5 | same, `.Absent` | `(X, M)` = Container's M ∪ choice | closed |
| 6 | `Need[M, -1]` | `(N, V)`, decisive operand only | `-1` |
| 7 | `Need[Types.View[Integer, M]]` | `(T, M)` = receiver M ∪ choice | closed |
| 8 | `Need[Types[M].View]` | `(T, M)`; R2 reads the receiver's M only | closed |
| 9, 10 | `Need[Missing, M]` | `(Xs[0], M)`, `(Xs, S)` | a written list |
| 11 | `Need[]` | `(Xs, S)` | an empty written list |
| 12 | `Peel[M, Missing, M]` through `Drop` | `(Xs[1], M)`, `(Xs, S)` | `Missing`; written shape |
| 13 | `Outer[M, Missing].Need[M]` | `(Y, M)`, with `Y` inherited (R5). Need's probe is at an instance boundary, which owns `Y`, so the probe is false with V `(Y, M)` (R18). | `Missing`, found in the receiver `Outer[M, Missing]` |
| 14 | `Need[[0, M.N]]` | `(Items[0], V)`, `(Items, S)` | literal `0`; literal shape |
| 15 | `Need[Selected[M, Missing]]` | `(X.<B>, M)` through capture path `Root(Y)` | `Missing` |
| 16 | `Need[Selected[Integer, Integer, M]]` | Kind facets of the choice | `M`'s Kind is closed (R1) |
| 17 | `Need[Selected[Integer, M]]` | `(Xs_S[0], K)` | `Integer` |
| 18 | `Need[Selected[Integer, Text, M]]` | `(X_S, V)`, `(Y_S, V)` | `Integer`, `Text` |
| 19 | `Need[Holder[M]]` | `(fam(Item), V)`, `(Item.<X>, K)` | `Holder`; `M`'s Kind is closed |
| 20 | `Need[Selected[Types.Wrapped[Integer, M]]]` | `(Item.<X>, M)`, `(Item, M)` | `Integer`, `list` |

**Other pinned cases**

| Case | Derivation | Pinned |
|---|---|---|
| `probe_sources.rs:331-334` E1–E4 | E1 has `(N, V)`, where `-1` was written. E2–E4: the false operand is closed, and a true `requires all` adds nothing. | hard `E_TEMPLATE_REQUIREMENT` |
| `probe_sources.rs:351-359` E5 | A false `requires all` with cause `(N, V)`; `N` is the candidate's own | soft |
| `probe_sources.rs:312-323` | `Need[M]`: owned, so soft. `Need[Missing]`: closed, so hard. | A = D, B hard, C = D |
| `g6au_admission.rs:113-127` | A value-slot `E_CONSTRAINT` reads `(N, T)`, which is closed | hard `E_CONSTRAINT` |
| `g6au_admission.rs:63-87` | A structural `E_CONSTRAINT` reads `(A, M)`; the M of `Holder[M]` is closed | hard `E_CONSTRAINT` |
| `g6au_retained_concept_permissions.rs:143-169` | A type error reads T. The concept result's T does not depend on K. | hard `E_CONSTANT_OPERAND_TYPE`, line 3 |
| `scheduler_review_regressions.rs:206-257`, `outer = Holder[1]` | `and` keeps both conditions. `E_MEMBER` on `Empty.Missing` is `AnyOf(∅)` and is reported. | `E_MEMBER` at that position, in all six orders |
| same, `outer = Holder` | `Ys...` is pending and contributes no condition. The others are as above, and `Items.AlsoMissing...` alone is soft. | as pinned |
| `scheduler_review_regressions.rs:449-488` | `and(zip, receiver type error)`. The receiver condition is fixed and is reported. | `E_CONSTANT_OPERAND_TYPE` |
| `scheduler_review_regressions.rs:330-351` | Zip entries `(1, As)`, `(1, Bs)`, `(2, Cs)`. Bs and Cs are written, so their lengths are fixed and different. | `E_PACK_LENGTH_MISMATCH` |
| `scheduler_review_regressions.rs:259-302` | Ambient zip participants are not owned | as pinned |
| W3 | The Bs condition projects to `AnyOf(∅)` | hard `E_MEMBER`, in both orders |
| Constructed: `supports(Outer[V, V].Broken[1])` | Both lengths are fixed | hard |

**Authoritative cases added in revision 3** (each needs the ruling shown)

| Program | Design | `c9255ad` | Rule |
|---|---|---|---|
| `scheduler_variadics.rs:624` plus `specialize[module M] module Closed[M] requires supports(Read[Missing].Result)`, query `Closed[Good].Result` | `Read[Missing].Result` passes `Missing.Key`'s failure through (R20); projected, it is closed. Hard `E_MEMBER`. | `Text` (by reading) | D-25, contract line 7 |
| `module Holder[module Y] { module Need[module Z] requires supports(Y.Key) {}; Select[X] requires supports(Need[X]) ...; Result = Select[Missing].Result }`, query `Holder[Missing].Result` | Need's probe is at an instance boundary, which owns `Y`. So `Need[Missing]`'s requirement is false with V `(Root(Y), M)`. That atom is ambient at Select's candidate probe and is not owned there (DR-12). Hard `E_TEMPLATE_REQUIREMENT`. | `Text` (by reading) | DR-12, contract line 7 |
| `scheduler_aliases.rs:144-182` with Pick's guard `evaluate(M.Key=="key" and Empty.Key==1)` | The mandatory second operand gives `AnyOf(∅)` `E_MEMBER`. Hard. | `Text` (by reading) | contract line 7 |

The `c9255ad` column is derived by reading the code. Step 0.4 runs each program against the oracle and records the actual result.

Step 1.2b must reproduce every row of this section executably before any engine code is written.

### 2.8 Cycles, limits and effects

**Edge labels.** Every request carries an `EdgeLabel`.
- When the request is made while evaluating a selection phase, the label is that phase. The phases are, in order: Entry, Candidate(i), Fallback, ConceptEntry, Concept (a concept body), and Member(n, probe).
- When it is made while evaluating declaration source, the label is `Source`. Declaration source means an alias body, a creation, a field or declared type, or a root query's reference.
- A member alias body evaluated under a member probe carries `Member(n, probe)`. The probe's phase takes precedence over `Source`.
- Each label also carries the line, column and call index of the request.

Written applications inside guards, requirements and concept bodies are requested by the `Value` evaluation of that phase. They carry that phase's label.

**Cycles**
- **Shared.** If a stalled SCC has any edge labelled `Source`, every member is retired with one shared failure.
  - Code: `E_INSTANCE_CYCLE` if a `Creation` key is a member, else `E_CONCEPT_CYCLE` if a concept application is a member, else `E_ALIAS_CYCLE`.
  - Anchor: the least `Source` edge, by (rank, file, position), where rank is application, then reference, then other (as at `RS/source_task.rs:913-963`).
  - Its lifetime is `Stable`.
  - This corresponds to `c9255ad`'s source-member branch (`retained_selection.rs:443-462`).
- **Projected.** Otherwise only keys with `retire_on_cycle()` are cut: the guard check of a support-guard candidate, and concept, support and scalar calls.
  - Each application keeps its least-labelled edge into the SCC (`RS/cycle_projection.rs:92-201`, ported).
  - Each application on the cycle takes `E_CONCEPT_CYCLE` if its primary is a concept, else `E_ALIAS_CYCLE`, anchored at the edge that re-enters it.
  - An application on a path into the cycle inherits the diagnostic of its edge's target.
  - If the SCC contains a concept, these outcomes are `Run`, so each root run projects for its own entry. A pure-module SCC gives `Stable` outcomes.
  - The runtime gives each stalled SCC an id. An application's projected diagnostic replaces only the outcomes of its own SCC's cut keys. A failure that arrives from another SCC is kept as it is. This replaces the pointer token of `RS/cycle_projection.rs:15-28`.
  - A selection reports its first hard candidate in registration order (section 2.6). So an application whose earliest candidate reaches another SCC reports that SCC's diagnostic.
- Cycle faults never permit rejection.

**Departure from the adjudication sketch.** The sketch in the cited review returned a per-key `on_cycle` outcome or `Abort::Cycle`. Cycle diagnostics are entry-specific, and that is pinned by tests. So revision 3 uses per-entry projection over labelled edges, with `Run` lifetimes.

**Derivations of the pinned cycle tests.** Every edge in these tests has a selection-phase label, so every cycle is projected.

| Test | Edges | Pinned |
|---|---|---|
| `g6au_retained_concept_resources.rs:46-86`, self | `Loop[1] → Loop[1]` (Concept, line 1) | `E_CONCEPT_CYCLE`, line 1 |
| same, mutual | `Loop[1] → Other[1]` (line 1); `Other[1] → Loop[1]` (line 2) | `Bad` (Loop) is re-entered at line 2; `Peer` (Other) at line 1 |
| `:91-150`, part 1 | `C[1] → M[1]` (Concept, 1:40); `M[1] → C[1]` (Candidate, 3:60) | `Concept`: `E_CONCEPT_CYCLE` 3:60; `Module`: `E_ALIAS_CYCLE` 1:40 |
| `:91-150`, part 2 | `M → Q` (5:60), `Q → C` (3:40), `C → M` (1:40); `P → C` is a prefix | C and P: `E_CONCEPT_CYCLE` 3:40; M: `E_ALIAS_CYCLE` 1:40; Q: `E_CONCEPT_CYCLE` 5:60 |
| `:156-195` | `Root` is outside the SCC; each candidate inherits the target it calls, and the first hard candidate wins | concept first: `E_CONCEPT_CYCLE` 3:60; otherwise `E_ALIAS_CYCLE` 1:40 |
| `:580-625`, literal first | There are two SCCs: {`C[1]`, `M[1]`}, with edges `C[1] → M[1]` (1:40) and `M[1] → C[1]` (4:60); and {`M[0]`, `C[0]`}, through `M[0]`'s candidate 1 (4:60) and `C[0] → M[0]` (1:40). `M[0]`'s candidate 0 calls `C[1]` in the other SCC, so its failure keeps that SCC's diagnostic for `C[1]`, 4:60. Candidate 0 is `M[0]`'s first hard candidate, so `Zero` reports 4:60. `C[0]` is re-entered by `M[0]`'s candidate-1 edge at 4:60. | `Zero` and the `Concept*` queries: `E_CONCEPT_CYCLE` 4:60; `One`: `E_ALIAS_CYCLE` 1:40 |
| same, generic first | `M[0] → C[0]` (3:60), `C[0] → M[0]` (1:40) | `Zero`, `One`: `E_ALIAS_CYCLE` 1:40; `Concept*`: `E_CONCEPT_CYCLE` 3:60 |

**Limits**
- A limit failure has `FaultKind::Limit`. It renders as `E_CONCEPT_LIMIT` when the requested application is a concept, and as `E_ALIAS_LIMIT` otherwise.
- `cost(requester, requested)`:

| Request | Cost |
|---|---|
| `AliasBody` or `Creation` | +1 |
| A `Reference` or causal form at a different site from its requester | +1 |
| The first request in the run of a child application's selection | +1 |
| Anything else | 0 |

- A request answered from a completed outcome is free and is not checked (`RS/support_task.rs:90-103`; `RS/source_task.rs:339-348`).
- The first requester in a run fixes a key's depth for that run. This is sound because only `Run` outcomes can observe depth.
- DR-3 holds: a limit failure is visible to every requester in the run and is reported at the root.
- Derivations:
  - `g6au_nested_supports_resources.rs:220-240`:
    - A cold `Deep` is all `Run`.
    - `Shallow` leaves a `Stable` suffix down to `Loop[48]`.
    - `Deep` again reaches `Loop[48]` at depth 48, below the limit of 64, and succeeds.
  - The constructed script `Shallow`, then `Deeper = Loop[112, true]`: `Loop[49]` at depth 63 is answered free from the completed `Loop[48]`, so it succeeds.
  - The concept countdown (`g6au_retained_concept_resources.rs:271-298`) does not flip: `Shallow` covers 8 levels, and `Deep` needs 88.

**Effects**
- `Reference`, `Member`, `AliasBody` and `Creation` keys carry an `effects` bit. A probe, alias, signature, registration or description edge clears it for every descendant.
- `Creation { site, environment, effects: false }` fails as "unavailable in read-only evaluation", and that failure never permits rejection.
- `effects` is part of the key, so a warmed creation cannot be served to a read-only request. This is pinned at `tests/scheduler_components.rs:130-141` and `:227-256`.

### 2.9 Query families and external surface

**Families.** Every `Operation`, `Source` and `Output` variant at `c9255ad` maps to exactly one family; step 1.3 fixes the final list.

| Family (key) | Outcome | Replaces |
|---|---|---|
| `Signature { family }`, `Registration { family }` | signature; registered specializations | `Operation::Signature`, `Source::Signature`, `Source::Registration` |
| `Patterns { family, environment }` | pattern arguments | `Source::PatternArguments` |
| `Slot { formal, environment }` | `Outcome<Slot>` | `Operation::Slot` |
| `Reference { site, environment, effects }` | `Outcome<TermId>` | `Source::{Entry, RegisteredEntry, Reference, Pattern, Symbol}` and the causal duplicate |
| `Apply { receiver, site, environment }` | `Outcome<TermId>` | `Source::Apply` (application completion; caller `src/application.rs:126`) |
| `Member { receiver, name, probe, effects }` | `Outcome<TermId>` | `Source::Member`, `Operation::Member` |
| `Value { site, environment }` | `Outcome<Value>` | `Operation::{Expression, Call}`, the three scalar walkers |
| `Compatible { actual, expected }` | `Outcome<()>`, keyed on unaliased terms | the Session map `compatibility` (W2) |
| `Bound { application, candidate }` | `Outcome<BoundFrame>` | `Operation::Formal`, the frames table, the three binder schedules |
| `Check { application, candidate, index }` | `CheckStage` | `Operation::{Replay, Guard}` |
| `Candidate { application, candidate }` | `CandidateOutcome` | `Operation::Candidate` and the 15 classification sites |
| `Selection { application }` | selection record | `Operation::{Selection, EntryRequirement, FallbackRequirement}` and the seven Session maps |
| `AliasBody { instance, effects }` | `Outcome<TermId>` | `Source::Alias` |
| `Concept { application }` | typed | `Operation::Concept` |
| `Creation { site, environment, effects }` | typed | `Source::Creation` |

**Rules**
- **One evaluator.** Every reference returns `Outcome<TermId>` with its facets.
- **One binder.** One driver, with one cursor that steps over captured packs, feeds the resumable schedule in `binder.rs`.
- **One admission path.** `admit` requests `Compatible` on the unaliased pair.

**External surface.** At step 5.2, `garns_resolver::templates` becomes a facade over the engine:

| Item | Detail |
|---|---|
| Types | `Session`, `Term` (the nine variants product code matches), `TermId`, `EnvironmentId`, `InstanceId`, `PackId`; `Failure { code, message }` from `Session::new` |
| `Session` fields | `core`, `store` (the kernel `Store`), `route_audit` |
| `Session` methods | `new`, `resolve`, `resolve_scheduled`, `apply_scheduled`, `published_application`, `published_application_environment`, `published_component`, `declaration_environment`, `constant_value` |
| `Store` members | `term`, `unalias`, `contains_dependent`, `empty_environment`, `bindings`, `parent_environment`, `environment_instance`, `instance_key`, `elements`, `creation_sites`, `component_environment` and `owned_environment` (both mutating), `max_depth`, `instance_count` (added in step 2.4) |
| `RouteAudit` | Kept in the product crate with its four maps. `root` and `in_task` stay empty. The facade adds 1 to `scheduler["entry"]` for each root query it executes; a root answered from a completed outcome does not count, as at `RS/source_task.rs:110-112` and `:327-331`. So `tests/route_audit.rs:37` (scheduler unchanged after warm repeats) holds. `native/parser` and `tests/test_resolved_graph_native.py` are unchanged. The Rust test `tests/resolved_graph.rs:61`, which reads `scheduler["symbol"]`, is edited in step 5.2. |
| Kept unchanged | `prototype.rs` and the examples `gate0`, `core_parity` and `resolved_graph` |

### 2.10 What is carried from `c9255ad`

| Set | Lines | Files |
|---|---|---|
| Moved to `garns_decl` (`intern.rs`, `stack.rs`; `cst.rs` and `declarations/` are outside the engine count) | 163 | 2 |
| Copied into `garns_kernel` | 5,710 | 10 |
| Operator shim, into `garns_engine` (DR-6) | 562 | 1 |
| Logic ported by reading | 15,764 | 41 |
| Not carried | 9,449 | 33 |
| **Total** | **31,648** | **87** |

**Edits to the carried files**

| File | Lines | Edits |
|---|---|---|
| `packs.rs` | 1,030 | none; lint exemption by path |
| `execution.rs`, `execution/graph.rs`, `execution/tests.rs` | 1,523 | The runtime changes of section 2.3. Widen API items. Reword the comments at `execution.rs:1` and `execution/tests.rs:736`. |
| `recipe_sets.rs` | 242 | `Facet` from the kernel; widen 16 items |
| `semantic.rs` | 105 | Parent re-exports; interned member names |
| `model.rs` | 1,038 | Split into `store.rs` and `terms.rs`. Replace the 102-field `Counters` and its 8 sites with the work record. Two code strings become `FaultKind`. Add `instance_count()`. Rename `fn retained` (`:249`, call `:913`) and reword the comments at `:200`, `:248` and `:911`. Replace the `unreachable!` at `:295`, `:300` and `:374` with exhaustive matches. Widen the items the engine and facade use. |
| `matching.rs` | 1,110 | `InputPath` and `Facet` from the kernel; the recorder is kept. `rules::family_signature_non_match` becomes a `FaultKind` method. Counters become the work record. Split `match_at` (209 lines). Rename the test at `:1090`. |
| `binding.rs`, `binder.rs` | 662 | 17 code strings become `FaultKind`. Remove the test-only paths. Counters become the work record. Replace the `unreachable!` at `binding.rs:482`. |

The not-carried set is listed with lines in `surface-and-crates.md` section 8.

### 2.11 Decisions for the owner

| Id | Decision | Default | Status |
|---|---|---|---|
| DR-1 | Failure rule | Keep the causal per-caller rule | Accepted |
| DR-2 | Atom granularity | `(InputPath, Facet)`, as at `c9255ad`. The owner accepted the wording "element ranges, as today"; that wording misdescribed "today". | **Re-confirm in step 1.1** |
| DR-3 | Limit visibility | Every requester in the run sees it; the root reports it | Accepted |
| DR-4 | Crate split | As proposed; layering corrected in revision 2; the oracle moved to its own workspace in revision 3 | Accepted |
| DR-5 | Branches | `resolver-redesign` from `c9255ad`, and `resolver-redesign-inplace-probe` for step 3.7 | Accepted (names added) |
| DR-6 | Value-level operator entry point | Keep the 562-line shim | Accepted |
| DR-7 | W3 expectation | Hard `E_MEMBER` | Accepted |
| DR-8 | Diagnostic contract | Code, file, line, column and related positions; message text is not contract. The owner accepted "code and position"; "related positions" was added. | **Re-confirm in step 1.1** |
| DR-9 | The 15 unsupported exits | Classified one by one in step 1.4 | Accepted |
| DR-10 | Token-text comparison | Keep the `c9255ad` behaviour, with a rule-index gap. Needed before step 4.3. | Proposed |
| DR-11 | The 20 concept differences, including X-6 | Keep the `c9255ad` behaviour. Needed before step 4.10. | Proposed |
| DR-12 | Whether an inherited binding is owned at a **candidate** boundary: a candidate's own checks, or a candidate's `supports` probe | **Not owned, for either condition kind**, as contract line 7, D-22 and D-25 say and as the zip rule already pins. The `c9255ad` ordinary-condition behaviour at a candidate boundary becomes an oracle-wrong case. Instance boundaries (section 2.6) still own inherited bindings, as pinned by D-9 row 13. The alternative, keeping both `c9255ad` behaviours, would override contract line 7. Needed before Phase 0 exits. | Proposed |
| DR-13 | W1 and W2 expectations | As stated in section 1.1, under the variadic design's D2 and D3 and contract row T-L105. Needed before Phase 0 exits. | Proposed |

## 3. Using the existing engine and tests as tests

### 3.1 The frozen oracle

**Layout**
- `native/oracle` is a copy of the whole `native/resolver` crate at `c9255ad`, including `tests/`, `tests/data/` and `examples/`. It is its own Cargo workspace: its `Cargo.toml` adds `[workspace]`, and it has its own `Cargo.lock` copied from `native/Cargo.lock`.
- The main workspace lists it under `exclude`.
- Its package and library keep the name `garns_resolver`, so the 55 test and example files that import `garns_resolver::` compile unchanged.
- It reaches `garns_syntax` and `garns_values` through the same relative path dependencies, which are reference-only.
- Its relative fixture paths resolve the same from `native/oracle`, because the directory depth is the same.

**Permitted edits.** Exactly these. They are made in steps 0.1b to 0.3 and frozen at the Phase 0 exit:
1. The `[workspace]` and `[workspace.package]` tables, the lock file, and `native/oracle/.gitignore` with `/target/`.
2. A capture module under `src/templates/`, with its writer and renderer (sections 3.3 and 3.4).
3. Calls into the capture module at `resolve_scheduled`, at `apply_scheduled`, and at the start of `resolve_document_selection` (`src/resolved_graph/build.rs`), which registers the graph and application documents.
4. A read-only accessor for `Store.constraint_spellings` in `src/templates/model.rs`, used by the renderer.
5. Source and test-name registration in its copy of `tests/support/mod.rs`, and in the two tests that build their own `Session` (`template_sources.rs:730-744`, `g6au_retained_concept_resources.rs:326-362`).
6. A replay binary that reads case files and runs them against the oracle, used to compute order classes.
   - It takes the case format and the comparison from `garns_cases` (`native/cases`), through a path dependency.
   - `garns_cases` is a small crate in the main workspace holding only the case types, the comparison and the rendering specification. It depends only on the standard library and `serde_json`, and not on any engine crate. `garns_conformance` uses the same crate.
   - So the oracle's replay and the runner classify cases by one implementation.

**Isolation**
- The main workspace cannot depend on the oracle; `cargo metadata` from `native/` does not list it.
- `cargo test` from `native/` does not run it.
- The wheel's dependency closure is unchanged.
- `GARNS_UPDATE_GRAPH_GOLDENS` is never set when the oracle's tests run, and step 0.3 checks that the oracle's goldens are unchanged.

**Baseline at `c9255ad`**
- Across the resolver, values and syntax crates: 575 passed, 1 ignored, and 1 failure in an export without `garns/` that passes from a full checkout.
- Python unit suite: 1,036 of 1,036 with the native wheel built from `c9255ad`, `PYTHONPATH` set to the repository root, and `lark` plus `yidl-dataclass`.

### 3.2 Case model

```rust
pub struct Case {
    documents: Vec<(String /*path*/, String /*text*/)>,
    session: SessionParams,              // max_depth, verify_deferred_composition
    script: Vec<Step>,                   // ordered, as recorded
    order: OrderClass,                   // Independent | OracleOrderDependent
    provenance: Provenance,              // source test file and test name, or "authored"
    rule: Option<RuleId>,                // required for Authoritative and Reviewed
    status: CaseStatus,                  // Captured | Authoritative | Reviewed
}
pub enum Step {
    Query { query: QueryRef, environment: EnvRef, expected: Observed },
    Apply { receiver: usize /*earlier script position*/, query: QueryRef, environment: EnvRef, expected: Observed },
    SetParam(SessionParam),
}
```

**References**
- A `QueryRef` is the query site's file, line and column, plus the alias name when the site follows `=`.
- An `EnvRef` is empty or a rendered environment.

**Statuses**
- `Captured`: the oracle's outcome, not yet reviewed.
- `Authoritative`: hand-written or ruled.
- `Reviewed`: captured, then confirmed by a reviewer against a rule id.

**Order class.** The replay binary computes it for each case under the comparison of section 3.3:
- replay in recorded order, in reverse order, and with one session per query;
- the case is `Independent` when all three agree;
- an `Independent` case must hold for the new engine in all three orders, cold and warm;
- an `OracleOrderDependent` case must match the recorded outcome at each position.

### 3.3 Observation and comparison

```rust
pub struct Observed { result: Rendered, class: u32, equivalent_to: Vec<u32>, dependent: bool }
pub enum Rendered { Term(String), Error(DiagnosticView) }
pub struct DiagnosticView { code: String, file: String, line: u32, column: u32,
                            related: Vec<(String, u32, u32)>, message: String }
```

**Rendering.** A total, id-free rendering of all 23 term variants, specified in step 0.2 from `test-capture-inventory.md` section 3:
- variant tag and qualified symbol path;
- environment bindings, flattened and sorted;
- pack elements;
- for an `Application`, the selected specialization's path;
- for a `Component`, the instance key and creation-site path;
- for a pending form, the source position and environment;
- for a constant, its value and type;
- domains as category sets;
- signatures as formal lists;
- constraints by spelling.

**Comparison of two runs of the same script.**
- At each position, `result` and `dependent` must be equal. Diagnostics are compared on code, file, line, column and related positions (DR-8). Messages are recorded but not compared.
- Identity is compared order-invariantly:
  - the partition of script positions into groups with the same `class` must be equal;
  - the equivalence relation between positions, induced by `equivalent_to`, must be equal.
- In one-session-per-query mode, only `result` and `dependent` are compared.

So a script `[A, B]` with distinct results is `Independent`. The assertions that two results are distinct, such as east ≠ west at `scheduler_components.rs:13`, are checked in reverse order too.

### 3.4 Capture

**Hook.** The capture runs in the oracle at `resolve_scheduled` and `apply_scheduled`. Every session-driven test passes through one of them:
- the 339 tests that go through `support::resolve`, `support::reference` and the file-local helpers;
- the graph-golden and application tests, whose sessions are created in `resolve_document_selection`. Their documents are registered by permitted edit 3, and `apply_scheduled` becomes an `Apply` step that names the earlier position whose result is its receiver.

**Contract**
- The writer is active only when `GARNS_CAPTURE_DIR` is set, and writes only into that directory.
- The test name is read on the test thread before `stack::run` and passed in. The worker thread's own name is always `"garns-resolver"`.
- Rendering saves and restores every work counter it could move: `Store` counters including the `Cell` fields, `Uses` steps and pack work. This keeps the oracle's own assertions unaffected.
- There is one file per session, named by test binary, test name and sequence number. It is written to a temporary file and renamed when the session is dropped.
- A session that ends by panic is marked incomplete. The re-executed child of `scheduler_review_regressions.rs:179-187` writes its own file.

**Coverage**

| Tests | Disposition |
|---|---|
| 298 through `support`, and 41 through file-local helpers | Captured as `Query` steps |
| 19 graph-golden tests, 12 `application_graph.rs` tests, and the 2 graph-entry probes | Captured as `Query` and `Apply` steps. Their graph-level JSON is still compared at step 5.4. |
| 25 parity tests | Dropped with the parity harness |
| 8 `declarations.rs` and 2 `import_paths.rs` tests | Move with `garns_decl` |
| 17 `templates.rs` and 7 `environments.rs` Store-level tests | Move to the kernel where their subject is carried; otherwise dropped, as listed |
| The remaining files outside the support funnel (`packs.rs`, `name_lookup.rs`, `library_entry.rs`, `prototype.rs`, `substitution.rs`, `resolved_graph*.rs`) | Per file, from `test-capture-inventory.md` section 1 |

**The 74 in-source unit tests**

| Tests | Disposition |
|---|---|
| 40 (runtime 21, stall graph 4, packs 8, stack 2, declaration paths 5) | Carried with their files |
| 5 matcher recorder tests | Carried, because the recorder is kept |
| 5 in kept product files | Kept; 4 are adjusted at step 5.2 |
| 17 in ported files | Re-expressed as cases or kernel tests in the step that ports their subject |
| 4 operator-shim tests | Carried with the shim |
| 3 in unassigned files | Listed in step 0.3 |

**Growth tests** are not captured literally. Their generators are ported as case generators (section 3.7).

### 3.5 The differential and its ledger

**Classes**

| Class | Who files | Required evidence | Who closes |
|---|---|---|---|
| Oracle wrong | The implementer | A decided rule and an authoritative case. A decided rule is a D-number, a DR row the owner has accepted, a dated owner ruling, or a sentence of the accepted causal contract (`RustResolver-CausalContract.md`). A rule-index gap does not count. | A reviewer, at the gate |
| Intended change | The implementer | The owner decision | The owner |
| Representation only | The implementer | Equality after the stated normalisation: message text, related-note order, or graph node-id suffixes | A reviewer, at the gate |
| Defect in the new engine | Anyone | The failing case | The fix plus the passing case. A defect blocks its step. |

**States.** Open, proposed (filed with evidence) or closed.

**Which cases count at each point**

| Point | Cases |
|---|---|
| Phase 0 exit | Every case, run against the oracle |
| Phase 3 gate | The slice set (section 4) |
| A Phase 4 step | The authoritative cases whose rule id belongs to the step's rule group, and the captured cases whose source test file step 1.5 assigns to that step |
| Phase 4 exit and step 5.2 | Every case |

**Gate condition.** At each of these points there may be no open or proposed entry, and no defect, among the cases that count there.

### 3.6 Independent evidence

The new engine is ported by reading the oracle, so a defect present in both cannot show up in the differential. The only independent expectations are:
- the 140 hand-written rows;
- the 26 probes;
- the review counterexamples;
- the derivation tables of section 2.7.

Each phase exit reports how many cases of each status it covers.

### 3.7 Cost

**Work record.** `garns_kernel` has one `Work` record of at most 12 named fields:
- dependence set unions and node visits;
- projection memo misses and path steps;
- classification steps;
- matcher steps and ordering pairs;
- environment steps.

`Db::metrics()` returns `Work`, the runtime metrics, the set-store metrics and the pack work. Nothing else counts work, and tests may read only `Db::metrics()`.

**Generators**
- Step 0.7 ports the growth generators of the existing tests into `garns_conformance` as named generators with sizes (the list is in `test-capture-inventory.md` section 6).
- Each generator keeps its source test's expected outcome, for example `Integer` for `scheduler_growth.rs` `work`, or `Text`, `Integer` or `E_TEMPLATE_REQUIREMENT` for `chain`.
- A bound result counts only when both sizes produce the expected outcome. A wrong outcome fails the gate row.
- A generator whose metric cannot be read through `Db::metrics()` is listed and dropped, with its reason. One example is `report_retained_proofs()` in `scheduler_growth.rs`.

**Bound**
- For every metric, `b ≤ 4.5 × max(a, 1)` from size `n` to `4n`.
- Two documented exceptions carry their source bounds: pack `node_visits` at 8× (`packs.rs:950-953`), and `ordering_pairs`, which is quadratic by definition (`templates.rs:597`).
- Wall-clock time is not asserted.
- Step 1.2c applies the same bound to the cause algebra, with a deliberately quadratic `project` as a negative control.

### 3.8 Session parameters in cases

`max_depth` and `verify_deferred_composition` are session parameters. `template_sources.rs:909` sets `max_depth` before its queries, and is recorded as a `SetParam` step.

### 3.9 Size reporting

- Every phase exit reports lines per crate against the targets in section 2.2, and lines per step against its figure in section 4. These are reports, not limits.
- Work stops and returns to the owner only when a crate exceeds 100% over its target (owner ruling).
- That stop rule is loose, so drift shows in the per-step report and the structure lint.

### 3.10 Structure lint

**Home.** An integration test in `garns_conformance`, written with the standard library only. A syntax-aware parser would need `syn`, which this plan does not add.

**Method**
1. The banned-word rule and the string-literal rules run first, on the raw text.
2. Then comments and strings are blanked, and the remaining rules run.

**Scope.** The Rust sources of `garns_kernel`, `garns_engine`, `garns_cases` and `garns_conformance`, tests included. Case data files are not linted, because captured cases keep their source tests' names.

| Rule | Detection |
|---|---|
| No code or message comparison | Raw text: a string literal beginning `E_` used in `==`, `!=` or `matches!`, or `.contains("UNSUPPORTED")`. Blanked text: a `.code` or `.message` operand of `==` or `!=`. Exempt by path: `garns_cases/src/compare.rs`, which compares `DiagnosticView` fields under DR-8. |
| No `unreachable!` | Any `unreachable!(` in `garns_engine`. In `garns_kernel`, only the listed sites: `packs.rs` (6) and `recipe_sets.rs` (1). |
| No pointer keys | `as *const … as usize` |
| No shared mutable state outside the runtime | `RefCell`, `Cell`, `Mutex`, `static mut` or `thread_local!` in `garns_engine` outside `db.rs` |
| No glob imports between engine modules | `use super::*` in `garns_engine` |
| File size | At most 800 physical lines. Exempt: `packs.rs` (1,030) and `execution/tests.rs` (740). |
| Function size | At most 120 lines, counted from the `fn` line to its closing brace. Exempt: `execution/tests.rs::fixture` (126). |
| Banned words | `retained`, `legacy`, `parity` and `v2`, in identifiers, paths and comments |

The lint runs from step 0.5. With the edits in section 2.10, every carried file passes it.

### 3.11 Rule index

The rule index is a table: rule id, a one-sentence statement, the source and section, and the cases that exercise it. It is seeded with:
- R1–R21;
- C1 and C2;
- the barrier, cycle, limit and effects rules;
- D-9 to D-29;
- the DR rows;
- the contract sentences that are cited.

Every authoritative case, every reviewed case and every ledger entry cites a rule id. Captured cases carry their provenance until step 6.1. A rule with no case is listed as a gap.

## 4. Plan

**Conventions**
- Phases are milestones. Each step is one goal, and its line figure is a target, reported as in section 3.9.
- Steps marked ∥ may run in parallel once the step they follow has landed. One implementer does them unless the owner assigns more.
- In each phase, one owner holds the shared files:
  - Phase 2: the kernel parent module and the work record;
  - Phases 3 and 4: `keys.rs`, `faults.rs`, `outcome.rs` and the evaluator dispatch.

**When something fails**
- A phase exit that fails stops the plan and returns to the owner with the evidence.
- In Phases 3 to 5, a step that would need a change to the kernel or the query contract stops and returns to the owner.

### Phase 0: baseline and harness

**Outcome:** the old engine is measurable through the neutral runner. No engine code.

| Step | Goal | Lines |
|---|---|---|
| 0.1a | Make a gwz local lane of `garns-wz`, fetch `codex/resolver-unification` (which holds `c9255ad`), and create `resolver-redesign` there. Add this document, its reviews and its evidence. | docs |
| 0.1b | Create `native/oracle` with the workspace and lock edits (permitted edit 1). Add `exclude = ["oracle"]` to `native/Cargo.toml`. | copy |
| 0.2 | `garns_cases`: case format, comparison, and the rendering specification with a reference rendering for each of the 23 variants. The runner in `garns_conformance`. | 450 |
| 0.2b (after 0.2) | The oracle's capture module, hooks, accessor, source registration and replay binary (permitted edits 2–6). | 300 |
| 0.3 (after 0.2b) | Capture the corpus with the instrumented oracle. Compute order classes with the replay binary. Produce the per-file coverage table. | 150 |
| 0.4 (after 0.2) | File the 140 rows, the 26 probes, the review counterexamples, and the section 2.7 rows and authoritative programs as `Authoritative` cases. | 300 |
| 0.5 ∥ | Structure lint and size report. | 350 |
| 0.6 ∥ | Baseline sheet: the counts in section 1.2, as the numbers to beat. | none |
| 0.7 ∥ | Port the growth generators. | 450 |

**Exit**
- With capture enabled, the oracle's suite passes with the same result as without it, there are zero incomplete sessions, and the oracle's goldens are unchanged.
- The runner reproduces every `Independent` case in three orders and every `OracleOrderDependent` case in recorded order, against the oracle.
- 140 of 140 rows pass.
- Of the probes, 10 of 26 pass. The other 16 are "oracle wrong" entries closed under DR-7 and DR-13. The owner rules on DR-12 and DR-13 before this exit.
- The coverage table has no unexplained zero.
- The replay binary and the runner classify a fixed sample of cases identically.
- The oracle's permitted edits are frozen from here on.

### Phase 1: design closure

**Outcome:** every open design question is answered by an executable model or a ruling.

| Step | Goal | Lines |
|---|---|---|
| 1.1 | List the cases each DR affects. Obtain re-confirmation of DR-2 and DR-8, and decisions on DR-10 and DR-11. | none |
| 1.2a | `Facet`, `InputPath`, `Facets<Dep>`, conditions, and the seven operations, as a standalone kernel module with law tests. | 450 |
| 1.2b (after 1.2a) | One executable chain per row of section 2.7 and per zip mask, stating the atoms at each producer, the projection at each site, and the classification at each boundary. | 350 |
| 1.2c (after 1.2a) | The growth bound on generated causes, with the quadratic negative control. | 150 |
| 1.3 ∥ (after 1.2a) | Query catalogue: families, keys, outcomes, lifetimes, edge labels, `retire_on_cycle` and `cost`. Map every `Operation`, `Source` and `Output` variant. The type skeleton compiles. | 350 |
| 1.4 ∥ | Ledger of the 15 unsupported exits (DR-9). | none |
| 1.5 ∥ | Rule index for the template core, with its gaps listed, and the assignment of captured test files to Phase 4 steps. | none |

**Exit:** steps 1.2b and 1.2c pass. If any row of section 2.7 cannot be reproduced, the plan stops and returns to DR-1 and DR-2.

### Phase 2: kernel

**Outcome:** `garns_decl` and `garns_kernel` compile and test on their own. The old engine is untouched.

| Step | Goal | Lines |
|---|---|---|
| 2.1 | Move `cst.rs`, `intern.rs`, `stack.rs` and `declarations/` to `garns_decl`, with the 14 widenings and the re-exports. The main workspace and the oracle still build and pass. | move |
| 2.2 (after 2.1) | Copy the pack store and the persistent sets into the kernel with their tests. Add `Facet`, `InputPath` and `FaultKind`. | copy + 300 |
| 2.3 ∥ (after 2.2) | The runtime changes of section 2.3. | 350 |
| 2.4 (after 2.2) | Terms and environments: the `model.rs` edits of section 2.10. | 400 edited |
| 2.5 (after 2.4) | Matcher: the `matching.rs` edits. | 350 edited |
| 2.6 (after 2.4) | Binder data and schedule: the `binding.rs` and `binder.rs` edits. | 200 edited |

**Exit**
- Carried tests pass: runtime 21, stall graph 4, packs 8, stack 2, declaration paths 5, matcher recorder 5, and the moved Store-level tests.
- The lint is clean. Sizes are reported.

### Phase 3: vertical slice (go or no-go)

**Outcome:** a thin engine resolves the cases that broke the old design. Time box: 10 working days, with step 3.7 inside it.

| Step | Goal | Lines |
|---|---|---|
| 3.1 | `Db`, `Query`, outcomes, faults, lifetimes, edge labels, and the runner adapter. | 450 |
| 3.2 | `Reference`, `Symbol` and `Member` with facets. | 500 |
| 3.3 | The one binder driver, and `admit` with `Compatible`. Closes W1 and W2. | 500 |
| 3.4 | `Bound`, `Check`, `Candidate` and `Selection`, with classification. | 500 |
| 3.5 | `AliasBody`, projection, and mandatory operands. Closes W3. | 450 |
| 3.6 | Expansion, zip, pack and list index, and Boolean `decisive`. | 500 |
| 3.7 ∥ | On `resolver-redesign-inplace-probe`: two days of typed request wrappers and depth charged in the runtime, in place. Report the lines changed, the tests kept green and the defects found. | separate |

**Slice set**
- The 24 session probes.
- D-9 rows 1, 4, 6, 9, 13, 14, 16 and 19.
- `g6au_admission.rs:63-87` and `:113-127`.
- `scheduler_aliases.rs:144-182` and its authoritative variant.
- `scheduler_review_regressions.rs:206-257`, `:330-351` and `:449-488`.
- The alias, expansion and default hand-written rows.
- Growth generators:
  - `scheduler_growth.rs` `work(n, "peel")` and `work(n, "forward")`;
  - `causal_work(n, "x14_projected")`;
  - `selection_records.rs` `rejection_work`;
  - `g6au_nested_supports_growth.rs` `chain`.

**Gate.** The owner rules on this report:

| Criterion | Decided by |
|---|---|
| The slice cases pass in all orders, cold and warm | The runner |
| Engine lines | The size report, against the 3,500 target; it stops only above 7,000 |
| Lint clean, including the shared-state rule | The lint |
| The growth bound holds on every slice generator; a failure on any one fails the gate | The growth report |
| Comparison with the in-place probe | Step 3.7's report |

If the gate fails, the plan returns to the owner with step 3.7's result. The fallback (section 5) needs its own reviewed plan.

### Phase 4: engine for the template core

**Outcome:** the new engine resolves everything the oracle resolves.
- Each step closes on its cases, as defined in section 3.5.
- Steps 4.1 to 4.16 and 4.20 may run in parallel after Phase 3, under the shared-file owner.
- Steps 4.17 to 4.19 run after them.

| Step | Rule group | Lines |
|---|---|---|
| 4.1 | Signatures and slots | 450 |
| 4.2 | Value and type defaults | 400 |
| 4.3 | Specialization patterns and ranking (DR-10) | 500 |
| 4.4 | Family patterns and the family-signature relation | 450 |
| 4.5 | Entry and fallback requirements, and exhaustion | 400 |
| 4.6 | `supports` probes and composition (DR-12) | 500 |
| 4.7 | `evaluate` and Boolean scheduling | 450 |
| 4.8 | Value expressions and scalar operators, through the shim | 450 |
| 4.9 | List literals and indexing | 350 |
| 4.10 | Concept selection (DR-11) | 450 |
| 4.11 | Concept bodies and the barrier | 400 |
| 4.12 | Pack index, peeling and builtins | 450 |
| 4.13 | Pack expressions and zip completion | 450 |
| 4.14 | Nested probes and member support | 450 |
| 4.15 | Member values and formal members | 450 |
| 4.16 | Creation, component identity, library roots and effects | 400 |
| 4.17 | Cycles (section 2.8) | 450 |
| 4.18 | Limits and depth cost | 300 |
| 4.19 | Diagnostic rendering and anchoring | 300 |
| 4.20 | `Apply`: application completion, and the captured graph and application sessions | 300 |

Phase 3 steps total 2,900 lines and Phase 4 steps 8,350, together 11,250 against the 12,000 target.

**Exit**
- 140 of 140 rows and 26 of 26 probes pass.
- Every case agrees or has a closed ledger entry.
- The growth bound holds for every generator.
- Sizes are reported.

### Phase 5: cutover

**Outcome:** one engine in the product.

| Step | Goal | Lines |
|---|---|---|
| 5.1 | The facade of section 2.9. | 300 |
| 5.2 | **One prepared change:**<br>• point `garns_resolver::templates` at the facade;<br>• delete the old engine, the copied kernel originals, `templates/parity/**` and `examples/template_parity.rs`;<br>• make every test edit needed for `cargo test -p garns_resolver` to build and pass against the facade. That means:<br>&nbsp;&nbsp;– `tests/support/mod.rs` (counters, `uses`, `verify_deferred_composition`);<br>&nbsp;&nbsp;– in every test file, remove the counter, `uses`, `route_selections` and `report_retained_proofs` reads, leaving the behaviour assertions;<br>&nbsp;&nbsp;– delete the four `template_*parity.rs` files and the one `replay_plain` test in `g6au_retained_concept_resources.rs`;<br>&nbsp;&nbsp;– edit `resolved_graph.rs:61` and the `application.rs` in-file tests.<br>Before committing, run `cargo test -p garns_resolver` and the step 5.4 checks. If they fail, it is not committed. Once committed, the rollback is a revert of that one commit. | deletion + 600 |
| 5.3a | Restore the work assertions removed in step 5.2, reading only `Db::metrics()`, where the captured growth generators do not already cover them. | 450 |
| 5.3b | Rename the files that carry lane prefixes (`g6au_`, `retained_`), by content. | rename |
| 5.4 | **Checks:**<br>• the graph goldens match, or each difference is a closed representation-only, intended or oracle-wrong entry;<br>• the wheel builds with `--locked`, is installed into a fresh virtual environment, the loaded `_garns_native` is confirmed to come from that environment, and the Python unit suite passes;<br>• the 2 graph-entry probes pass;<br>• `native/parser` is unchanged. | none |

### Phase 6: retire the oracle

| Step | Goal |
|---|---|
| 6.1 | A reviewer confirms the captured cases against rule ids, moving them to `Reviewed`. A case that cannot be tied to a rule is listed as a gap. |
| 6.2 | When no ledger entry is open, delete `native/oracle` and its `exclude` entry. The cases remain. |

If step 6.1 cannot finish, the oracle stays and the open rulings are reported. While it stays, it is still excluded from the main workspace and does not run with `cargo test` from `native/`.

## 5. Fallback if the gate fails

A deep repair of `c9255ad` in place, reusing Phases 0 to 2. It needs its own reviewed plan. In outline:

1. Delete the residue in S13 (about 4,000 lines).
2. `FaultKind` and typed outcomes.
3. The step 1.2 module behind one classifier, or a repair of the existing mechanisms if step 1.2 is why the gate failed.
4. One binder driver, closing W1 and W2.
5. Typed keys; depth and lifetimes in the runtime.
6. Merge the two evaluators. This is the last and largest step, and the reason this route is the fallback.

Expected size: 20,000 to 23,000 lines.

## 6. Risks

- **Shared defects.** A defect shared with the oracle is invisible to the differential. Only the independent evidence of section 3.6 catches it, and each phase exit reports its coverage by case status.
- **Lost edge behaviour.** Ported logic can lose behaviour that no old test exercised.
- **Unsupported exits are load-bearing.** Step 1.4 classifies them before Phase 4.
- **The design changes some outcomes on purpose.** It follows contract line 7 and D-25 where `c9255ad` does not: mandatory operands, member probes, and inherited bindings at candidate boundaries under DR-12. Instance boundaries keep `c9255ad`'s ownership, which D-9 row 13 pins. Each change is an authoritative case and an "oracle wrong" entry under a decided rule, never a silent difference. More such cases may surface during Phase 4.
- **The derivation rules are first exercised in an engine at Phase 3.** Step 1.2b's chains state atoms by hand, so they test projection and classification but not derivation. Only 8 of the 20 D-9 rows are in the slice set; the rest, and E1–E5, are reached in Phase 4.
- **Graph golden bytes.** Node ids are content hashes, but collision suffixes follow insertion order. Step 5.4 classifies each difference.
- **The oracle may outlive the plan.** If step 6.1 never finishes, the oracle stays. It is excluded from the main workspace, so it costs nothing in routine runs.
- **Local-only commits.** Commits stay local until the owner asks for a push, so cleaning up a lane is the main way to lose work.
- **Follow-up, not in scope.** The docstrings of `tools/template_*.py` name a Rust example that step 5.2 deletes. Their removal needs a separate decision.

## 7. Working rules

- One implementer; at most two reviewers per gate.
- A replacement lands in the change that deletes what it replaces. No switch in product code chooses between engines.
- Commit at the end of each step on `resolver-redesign`. Push only when the owner asks, and only through gwz. No merge and no tag is part of this plan.
- A phase is closed by what newly passes in the runner, recorded as one ledger line.
