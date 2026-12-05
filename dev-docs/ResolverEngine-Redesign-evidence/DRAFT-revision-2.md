# Resolver engine redesign: failures, design and plan (DRAFT, revision 2)

Status: draft, revision 2, 15 November 2026.
- **Owner rulings in force:** the defaults in section 2.11 and a size stop rule at 100% over ceiling (section 3.9).
- **Review:** revision 1 (sha256 `585e8c97…`, kept as `ResolverEngine-Redesign-evidence/DRAFT-revision-1.md`) was reviewed by two peer-blind reviewers. Both returned NO-GO: `ResolverEngine-Redesign-DesignAndPlan-ReviewConsistency.md` and `-ReviewSafety.md`.
- **This revision** resolves every finding as mapped in `ResolverEngine-Redesign-DesignAndPlan-RemPlan.md`. It has not yet been re-reviewed.
- **Authority:** no phase is authorised to start, and no code has been written for it.

**Evidence base**
- The code base review of 14 November: [codebase-review-2026-11-14/README.md](codebase-review-2026-11-14/README.md), with per-finding evidence in [Findings.md](codebase-review-2026-11-14/Findings.md).
- Five fact sheets compiled for this revision from the code at `c9255ad`, under [ResolverEngine-Redesign-evidence/](ResolverEngine-Redesign-evidence/):

| File | Contents |
|---|---|
| `dependence-rules-and-d9.md` | The dependence model as implemented, derivation rules R1–R21, and a derivation for every D-9 program |
| `pinned-cases.md` | Mandatory siblings, exhaustion, the body barrier, cycles, limits, effects, pending results |
| `surface-and-crates.md` | Inbound dependencies, engine surface, `RouteAudit`, crate layout, carried files, in-source tests, line accounting |
| `test-capture-inventory.md` | How tests obtain outcomes, session scripts, term shapes, diagnostics, growth tests |
| `section1-citations.md` | Every citation and count of section 1, re-derived |

**Conventions**
- All line references are to lane commit `c9255ad` (`garns-wz-resolver-unification/garns`, branch `codex/resolver-unification`).
- Paths are relative to `native/resolver/src/templates/` unless they start with `native/`, `tests/` or `dev-docs/`.
- `RS/` abbreviates `retained_selection/`; `SU/` abbreviates `retained_selection/source_uses/`.

## 0. Scope

### Deliverables

1. A redesigned resolver engine for the template, variadic and concept core. Today that is `native/resolver/src/templates/**` plus `packs.rs`, `intern.rs` and `stack.rs`: 31,648 lines in 87 files at `c9255ad`.
2. A neutral test corpus, captured from the existing engine, with a runner that both engines sit behind.

### May change

- `native/resolver`. Inside it:
  - the engine is replaced;
  - `templates/` becomes a facade (section 2.9);
  - `templates/parity/**` and `examples/template_parity.rs` are deleted;
  - `src/application.rs` in-file tests are adjusted;
  - `declarations/`, `cst.rs`, `intern.rs` and `stack.rs` move to `garns_decl` with re-exports. The move widens 14 `pub(crate)` items to `pub`; no other edit is made to them.
- New workspace members under `native/`: `decl`, `kernel`, `engine`, `oracle` and `conformance` (section 2.2).
- `native/Cargo.toml` (the member list) and `native/Cargo.lock`.
- `native/resolver/tests`.

### Reference-only

- The grammar, `native/syntax`, `native/parser`, external dependencies, the Python frontend and its tests, the examples and the application corpus.
- `native/parser` and the Python tests compile and pass unchanged. The product crate keeps every path they use (section 2.9).
- `native/values`: decision DR-6 keeps it untouched. A value-level operator entry point would need separate authorisation.
- New external dependencies: none. In particular, the structure lint does not add `syn` (section 3.10).

### Out of scope

- Graph format version 2 and the native application checker. They stay on the preservation branch.
- The ordinary language beyond what `c9255ad` resolves. Its engine has no inheritance, override or role resolution.
- The `prototype.rs` resolver. It is outside the engine, `native/parser` uses it, and it stays as it is.
- A full language reference. Section 3.11 defines the smaller rule index this plan needs.
- The Python `tools/template_*.py` scripts. Their Rust counterpart, `examples/template_parity.rs`, is deleted with the parity harness. The scripts themselves contain no call to it and are left untouched (recorded as a follow-up in section 6).

### Default on language behaviour

This plan changes the representation, not the language. The decided rules (D-9 to D-29 and the causal contract) stay in force unless a ruling in section 2.11 says otherwise. Where those rules are silent and the old engine has a behaviour, that behaviour is the expectation, recorded with a rule-index gap (section 3.11).

## 1. The failures, exactly

Every citation below was re-derived at `c9255ad`; the derivations are in `section1-citations.md`. Revision 1 had working-tree line numbers in several rows; they are corrected here.

### 1.1 Wrong answers (reproduced)

The probe tests are in `codebase-review-2026-11-14/evidence/gap_probable_defects.rs`: 26 tests (7 `bm4_`, 10 `f5_`, 9 `aa_`).

| Revision | Passed | Failed | Notes |
|---|---|---|---|
| `c9255ad` | 10 | 16 | 6 of 7 `bm4`, 4 of 10 `f5`, 6 of 9 `aa`. Log: `review/gap-oracle/defects-c9255ad.log:702-719` |
| `079e9a1` | 10 | 16 | the same 16 |
| `e6f7502` | 20 | 4 | 24 tests; the 4 failures are the `f5` tests |

| Id | Program shape | Expected | Actual | First seen |
|---|---|---|---|---|
| W1 | `module F[...Xs] { public alias R = Pair[Xs..., Integer] }`, query `F[Text].R`. Also `Pair[Xs..., Integer, Text]` with `F[]`, `Triple[Boolean, Xs..., Integer]`, value formals, and `Lead[type A, ...Rest]`. | `Pair[Text, Integer]` | `E_INTERNAL` "binder operand was not scheduled" | After `e6f7502` |
| W2 | `module Need[module M:Required.Surface]`, query `Need[Names.G].R`, where `Names.G` aliases a conforming module. Also alias templates, signature and record constraints. | The same answer as the direct spelling `Need[Good].R` | `E_INTERNAL` "structural compatibility must be requested from the scheduler". In one session the answer changes once the direct spelling has been asked. | After `e6f7502` |
| W3 | Alias `Broken = Bag[As.Missing..., Bs.AlsoMissing...]` inside `Outer[...As].Inner[...Bs]`, probed from a `supports` guard in which the caller supplies only one of `As` and `Bs`. | Hard `E_MEMBER`: the other failure is fixed for that caller | The fallback is selected silently. The answer flips with the order of the two arguments in the alias body. | Present at `e6f7502` |

**W1 mechanism.**
- For a fixed formal, `source_binding_request` asks the scheduler to form a written argument only when `inputs[segment]` is itself written (`source_binding.rs:711-713`). It has no loop to step past a captured pack.
- `next()` (`source_binding.rs:227-247`), which the binder step uses, leaves `segment` on a captured pack until the call after its last element (`:241-242`).
- So when an expansion precedes a written argument, no request is issued and nothing is preformed. `supplied` (`:290-314`) then falls through to `form` (`:261-276`), which always returns `E_INTERNAL`.
- The check `state.offset != 0` at `:714` can never be true there.
- Four functions read this cursor, each advancing it its own way: `next`, the fixed branch of the request (`:710-730`), the pack-slot branch (`:688-709`, with its own `pack_cursor`), and `source_binding_admission` (`:525-575`).

**W2 mechanism.**
- Both spellings ask the scheduler for compatibility. The scheduler files its answer under the argument's written term (`SU/application.rs:1107`, `RS/source_contract.rs:35`, `:60-64`).
- The binder's synchronous check looks the answer up under the unaliased term (`binder.rs:108`, `source_binding.rs:1122`, `admission.rs:42`).
- For an alias argument the two keys differ, the lookup misses, and the structural plan returns `E_INTERNAL` (`admission.rs:47-52`). Asking the direct spelling first writes the key the alias lookup needs.

**W3 mechanism.**
- `zip_failures/required.rs:11-18` retains nothing when both failures are ordinary.
- Its seven callers each test the later failure for softness against the local token and drop a soft one:
  - `SU/application.rs:960`;
  - `source_binding.rs:1059`;
  - `SU/scalar.rs:530`;
  - `SU/description.rs:350`;
  - `SU/recovery.rs:106`;
  - `index_uses.rs:67`;
  - `retained_value_eval.rs:490`.
- Three more sites drop a later soft sibling without calling it: `SU/builtin.rs:75-82`, `SU/recovery.rs:99-101` and `:133-139`.
- In an alias producer every input-dependent failure is locally soft, so the canonical record keeps only the first.

The expected outcome of W3 rests on the causal contract read with D-24 and D-25. DR-7 accepts it.

### 1.2 Structural failures

| Id | Failure | Evidence at `c9255ad` | Consequence |
|---|---|---|---|
| S1 | **A task is not a function of its key.** Results travel through shared mutable state. | Jobs are keyed by application only, and the first creator fixes `at`, `scope` and `depth` (`retained_selection.rs:185`, Plan literal `:385-403`). The Formal task returns `Output::Stage(Ok(()))` (`RS/tasks.rs:312`); its real result is a mutation of the frame (`:367-377`). `job.evaluations[owner]` is inserted by the requester (`RS/tasks.rs:489`) and read by `RS/call_task.rs:26` and `RS/value_task.rs:18`. 497 `host.borrow` sites (210 + 287). | Memoisation and order independence hold only by convention. W2 is this failure in miniature. |
| S2 | **Two memo layers.** | `Runtime::new` is built per root query (`retained_selection.rs:435`, callers `RS/source_task.rs:120` and `:163`). The real memo is a set of Session maps that tasks read and write themselves (`RS/source_task.rs:110-112`, `:342-348`, `:489-498`; `RS/completion.rs:12-51`). Re-entry evicts exactly seven maps (`retained_selection.rs:336-354`). | Every task re-implements check, request and publish. |
| S3 | **Results are untyped per key.** | `Operation` has 14 variants (`retained_selection.rs:84-104`), one wrapping the 12-variant `Source` (`RS/source_task.rs:9-24`); `Output` has 11 (`retained_selection.rs:113-127`). 30 `let Output::` destructurings, 28 of them ending in `unreachable!()`; 85 `unreachable!(` in all. | A mismatch is a runtime panic, not a compile error. |
| S4 | **Soft versus hard is encoded three ways.** | (1) Evidence sets in which "closed" means hard (`zip_failures.rs:204-264`). (2) 56 `FailureCause::Ordinary(<closed>)` constructions. (3) Code strings: 13 classifier functions in `rules.rs` (12 take a code), with 29 call sites outside `rules.rs`; 13 direct code comparisons in non-test engine code plus 2 in the parity harness; one message-text comparison (`rules.rs:199-201`). | Nothing in the types separates hard, rejected, unclassified and resource failure. |
| S5 | **No single place classifies a failure.** | The classification sequence is assembled by hand at 15 sites (`section1-citations.md`, S5 table). Examples: `retained_candidate.rs:707-717`, `retained_support.rs:396-416`, `retained_value_eval.rs:96-147`, `RS/source_uses.rs:661-685`, `source_binding.rs:806-833`, `:890-910`, `:1048-1060`. | Review rounds kept finding a site that dropped the cause. W3 is one more. |
| S6 | **The cause model is three unrelated mechanisms.** | OR as token sets (`uses.rs:106-111`); AND-of-OR as zip facts (`zip_failures.rs:20`); AND as `Required` pairs filed under `Zip` (`zip_failures.rs:21`, created at `required.rs:20-25`). The same two-way sum appears three times: `FailureCause` (`reference_uses.rs:15-19`), `CheckCause` (`zip_failures.rs:42-46`), `CachedCause` (`RS/source_alias.rs:25-28`). `Evidence` and `Recipe` are converted by `abstract_guard_proof` (`guard_proofs.rs:512-541`) and `instantiate_guard_proof` (`:543-621`). `Recipe` has two encodings of its own (`:156-186`, `:472-496`). | The accepted zip design states: "A sufficient structured constraint record is therefore necessary; a general new Boolean proof algebra is not adopted by this proposal." (`dev-docs/Resolver-ZipFailure-Design.md:15`). The code then grew one. |
| S7 | **Caller identity leaks into shared work.** | Causal keys carry the caller's token (`RS/source_uses.rs:53-57`; `UseContext` at `reference_uses.rs:9-13`), against the runtime's own rule at `execution.rs:3-5`. Caller-relative classification is steered by a mutable flag and an overloaded `Option` on a shared seed (`guard_projection.rs:31-43`; writes at `retained_candidate.rs:359`, `RS/value_task.rs:380`, `RS/source_alias.rs:71`). | Shared results need per-caller rebasing: 955 lines in three projection files. |
| S8 | **Two evaluators for one written reference.** | A plain route returning terms (`RS/source_task.rs:180-286`) and a causal route returning uses (`RS/source_uses.rs:59-88`), each calling the other (`RS/source_binding_task.rs:24-33`; `SU/application.rs:1030-1038`). Plain versus causal: 4 files, 3,605 lines. Token versus recipe evidence: 11 files, 5,628 lines. Scalar operators are walked three times (`SU/scalar.rs`, `SU/description.rs`, `RS/scalar_task.rs`); the third is unreachable. | Every rule must be kept consistent in two walkers. |
| S9 | **Binding and admission are each implemented several times.** | Three binding schedules: `binder.rs:85-119`, `RS/source_registration.rs:254-464`, and the per-formal capture-or-default in `retained_candidate.rs:483-606`. A 17-function supply protocol (16 `pub(super)`) in `source_binding.rs` (1,184 lines). Four admission layers: `Store::admit` (`binding.rs:125-222`), `admit_source` (`source_binding.rs:1094-1183`), `admission_pair` with the scheduler's `compatible` (`RS/source_contract.rs:11-66`), and `Session::compatible` (`admission.rs:35-54`), joined by the Session map `compatibility`. | W1 and W2. Protocol errors reach the user as `E_INTERNAL` at eight sites. |
| S10 | **Depth is a hidden input to memoised results.** | The first requester fixes depth (`RS/source_task.rs:252-255`). In the query layer 47 of 63 functions take `depth: usize`; engine-wide, 108 function bodies do. 21 `Store::frame` call sites. After-the-fact reuse flags: `reusable` 95, `execution_complete` 79, `contextual_failure` 38, `failure_at_callsite` 45. | Which request reports a limit depends on evaluation order. |
| S11 | **Cycle reporting has three routes.** | Source cycles (`RS/source_task.rs:913-963`); retained-call cycles through a driver closure (`retained_selection.rs:466-538`, with `RS/cycle_projection.rs`); and a retirement fallback emitting `E_INTERNAL` (`:582-606`). Pointer identity as map keys (`:444`, `:469`), and an `Arc` token on the diagnostic (`:472`, `:551`). 57 pointer-cast keys in the engine (plus one stack-address probe in `stack.rs:35`). | Diagnostics are recognised by code and pointer, then rewritten. |
| S12 | **No internal boundaries.** | Session has 50 fields (`resolve.rs:30-105`). 37 `impl Session` blocks. 73 files open with `use super::*;`. `GuardProofs` has 23 fields, accessed 257 times in 25 files. | Any module can write any table. |
| S13 | **Migration residue in production code.** | Parity harness: 1,796 lines, no production caller. `RouteAudit`: `root` and `in_task` are never written; `scheduler` and `helpers` are, and all four are exported to Python. Counters: 102 fields, 0 production reads that decide or output anything, 9 never written. Unreachable planner, eligibility, scalar-walker and helper code: 890 lines. 188 identifiers contain "retained". | A reader cannot tell live mechanism from residue. |
| S14 | **Oversized units.** | 7 files over 1,000 lines. 45 non-test functions over 120 lines hold 8,550 lines (27.0% of the engine). The longest, `RS/tasks.rs::task`, is 436 lines. | Review of one rule needs the whole file. |

### 1.3 Open gaps

- **15 exits return `E_SCHEDULER_UNSUPPORTED`** in the engine, and 2 more in `native/resolver/src/application.rs`. Each is listed with what it rejects in `section1-citations.md`, section 1.3. Nothing records which are language restrictions and which are unfinished work.
  - DR-9 covers them; step 1.4 classifies them.
- **Token-text comparison.** Specialization requirement clauses are compared by token text for duplicate detection (`specializations.rs:225-265`). Formal constraints are compared by token spelling for family-signature compatibility (`binding.rs:330-338`; `model.rs:991-994`). A required member carrying a `requires` clause is rejected unevaluated (`admission.rs:138-159`).
  - DR-10 covers this.
- **20 concept differences from the Python reference with no ruling** (`dev-docs/RustResolver-Continuation-Log.md:582-585`):
  - 12 are finding X-6, the authored concept-body error (`RustResolver-Continuation-Findings.md:12`, `:24`);
  - 4 are ambient pending bodies;
  - 4 are truth-versus-validity causes.
  - DR-11 covers them.
- **Inherited bindings are treated two ways.** Under a `supports` probe, an inherited binding counts as owned for an ordinary failure (`retained_support_composition.rs:393-397`) but not for a zip length fact (`zip_failures.rs:237-256`; pinned at `tests/scheduler_review_regressions.rs:259-302`). No test isolates the ordinary case.
  - DR-12 covers this.

### 1.4 Evidence failures

- **Variadic expectations are mostly self-generated.**
  - Commit `6d820a6` removed the last readers of the hand-written `.expected` rows.
  - Graph snapshots are rewritten from the implementation's own output when `GARNS_UPDATE_GRAPH_GOLDENS=1` (`tests/support/graph_golden.rs:67-71`).
  - The 140 hand-written rows (in 10 files) still pass at `e6f7502`, `079e9a1` and `c9255ad` in three query orders, but only 2 of them expect an error.
- **Tests pin internals.**
  - 349 occurrences of `counters.` in 34 test files, and 172 of `route_audit` in 20 files.
  - Of the 58 integration test files, 7 touch no counter, route audit or Session field. Three of those 7 still test internal types or call the parity harness.
- **No second implementation of variadics.** The Python frontend rejects every pack form (`garns/frontend/resolver.py:16-31`).

## 2. Design

### 2.1 Principles

1. A query's key is its whole input, and its result type is fixed by its key type.
2. One memo, owned by the runtime, for the life of the session. An outcome is either stable or scoped to one root run (section 2.4).
3. A shared result never mentions a caller. Dependence is recorded against the producer's own inputs and projected at each application site.
4. A failure keeps every mandatory condition, each with its own fault. Whether it rejects a candidate is decided by one function, at a classifying boundary (section 2.6).
5. One evaluator, one binder, one admission path.
6. Dependencies between crates point one way, and the compiler enforces it.

### 2.2 Crates

Derived from the import graph in `surface-and-crates.md`, sections 4a–4d.

| Crate | Contents | Source | Target (stop at 100% over) |
|---|---|---|---|
| `garns_decl` (`native/decl`) | `cst.rs`, `intern.rs`, `stack.rs`, `declarations/**` at the same crate-relative paths | Moved from `garns_resolver`; 14 visibility widenings (`surface-and-crates.md` 4c); no other edit | 3,224 (as today) |
| `garns_kernel` (`native/kernel`) | Pack store, runtime, persistent sets, terms and environments, canonical identity, matcher, binder schedule, `Facet`, `InputPath`, `FaultKind`, the dependence and cause algebra, the work record | Copied from `c9255ad` (section 2.10), plus new modules | 7,000 |
| `garns_engine` (`native/engine`) | Queries, the single evaluator, selection, classification, cycle and limit policy, diagnostic rendering | New, porting logic by reading | 12,000, plus the 562-line operator shim (DR-6) |
| `garns_resolver` (`native/resolver`) | Product crate: facade `templates`, `application.rs`, `prototype.rs`, `resolved_graph/**`, re-exports | Existing. The old engine stays in it until step 5.2. | shrinks by 31,648 at step 5.2 |
| `garns_resolver_oracle` (`native/oracle`) | The whole `native/resolver` crate at `c9255ad`, tests and data included | Copy (section 3.1) | frozen |
| `garns_conformance` (`native/conformance`) | Case format, runner, renderer specification, ledger tooling, structure lint | New | 2,000 |

**Dependency direction** (the only dependency between new crates and reference-only crates is upward):

```
garns_syntax ← garns_decl ← garns_kernel ← garns_engine ← garns_resolver
garns_values ← garns_engine
```

- `garns_conformance` depends on `garns_engine` and, as a dev-dependency only, on `garns_resolver_oracle`.
- No crate except `garns_conformance` may depend on the oracle (check in section 3.1).

**Re-exports that keep every external path valid**

| Crate root | Declarations |
|---|---|
| `garns_decl` | `pub mod cst; pub mod intern; pub mod stack; pub mod declarations;` |
| `garns_kernel` | `pub use garns_decl::{declarations, intern};` and a parent module that re-exports what `templates/mod.rs:52-54` re-exports today. The carried files use `use super::*`. |
| `garns_resolver` | `pub use garns_decl::{cst, declarations, intern, stack};` |

With these, `garns_resolver::stack`, `::declarations::core_dump`, `::intern` and `::cst` keep working for `native/parser`, the examples and the tests.

**Copy, not move, for kernel files.** Until step 5.2 the old engine in `garns_resolver` keeps its own `packs.rs`, `model.rs`, `matching.rs`, `binding.rs`, `binder.rs`, `execution*`, `recipe_sets.rs` and `semantic.rs`, untouched. The old engine has 152 more `counters.` sites and 16 more `.frame(` calls outside those files, so an edited shared `Store` could not serve it. The duplicates are deleted at step 5.2. Budgets count the new crates only.

### 2.3 Query contract

Built on the existing runtime (`execution.rs`, 565 lines, kept).

```rust
pub trait Query: Copy + Eq + Hash + Into<AnyKey> + 'static {
    type Outcome: 'static;                         // fixed by the key type; immutable once published
    fn run<'r>(self, cx: Cx<'r>) -> LocalFuture<'r, Self::Outcome>;
    fn retire_on_cycle(self) -> bool { false }     // which keys a stalled SCC may cut (section 2.8)
}

pub fn cost(requester: &AnyKey, requested: &AnyKey) -> u32;   // depth charged per edge (section 2.8)

impl<'r> Cx<'r> {
    pub fn db(&self) -> &'r Db;                    // declarations, interners, store; no result tables
    pub async fn get<Q: Query>(&self, q: Q) -> Rc<Q::Outcome>;           // the only request path
    pub async fn all<Q: Query>(&self, qs: impl IntoIterator<Item = Q>) -> Vec<Rc<Q::Outcome>>;
    pub fn scope_of(&self) -> Lifetime;            // set by the runtime from the dependencies read
}
```

**`Db`**
- Holds the linked declarations, the kernel `Store` (terms, environments, packs) with its interners, the runtime memo and a work record.
- It has no other tables. Engine modules are `Query` implementations and free functions, and none of them adds a field to `Db`. The structure lint enforces this (section 3.10).

**Runtime changes.** These are the only edits to `execution.rs`; each is step 2.3.
1. The runtime lives for the session.
2. Each completed outcome carries a `Lifetime`. `Run` outcomes are evicted when the root run ends (section 2.4).
3. Depth is charged per request edge by `cost`, and recorded per key for the current run.
4. A stall reports each SCC with its members and its request edges. Each edge carries an order label supplied by the requester (section 2.8).
5. The metrics already counted become readable through `Db::metrics()`.

`Abort` is kept only for internal invariant failures, which are never memoised and are reported as `E_INTERNAL` at the root.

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
- `FaultKind` is an enum with one variant per diagnostic code; there are 48 codes today.
- `permits_rejection()` and the other `rules.rs` tables become methods on it.
- The code string exists only in the renderer, and nothing compares a code or a message.
- `FaultKind` lives in `garns_kernel`, because the binder and matcher construct faults (19 `Failure::new` sites today).

**Lifetimes**
- An outcome is `Run` if it is a limit failure, or a cycle failure of an SCC that contains a concept (section 2.8), or if it read any `Run` outcome. Otherwise it is `Stable`.
- The runtime computes the lifetime from the dependencies a task read. No task sets or reads a reuse flag.
- This replaces `reusable`, `execution_complete`, `contextual_failure`, `failure_at_callsite` and the `source_results` table.
- It also gives the pinned order dependence (`tests/g6au_nested_supports_resources.rs:220-240`). A shallow query's stable results survive, so a later deep query succeeds at the same limit. A deep query that hit the limit leaves nothing stable behind.

### 2.5 Dependence: atoms, facets and derivation

This section replaces revision 1's formal-level atom. That atom was coarser than the rules require (Consistency P2-1, Safety P2-10).

**Atom**
- An atom is `(InputPath, Facet)`, as at `c9255ad` (`recipe_sets.rs:16-20`).
- `InputPath` (`guard_projection.rs:10-21`):

| Variant | Meaning |
|---|---|
| `Root(sym)` | The binding of `sym` in the producer's input environment. `sym` is normally a formal of the producer, but can be a formal of an enclosing instance. |
| `Binding(parent, sym)` | `sym` inside the instance environment of the module value at `parent` |
| `Element(parent, i)` | Element `i` of the pack or list at `parent` |
| `Slice(parent, a, b)` | The sub-pack `[a, b)` at `parent` |
| `Argument(parent, i)` | Actual argument `i` of the application at `parent` |
| `Family(parent)` | The head family of the application at `parent` |
| `Target(parent)` | The target of a transparent declared type at `parent` |
| `Reference(parent)` | The reference of a non-transparent declared term at `parent` |
| `Surface(parent)` | The module inside a surface term at `parent` |

- `Facet` is one of Value, Kind, Type, Validity, Shape and Member (`guard_proofs.rs:11-19`).
- Both enums move into `garns_kernel`. Each variant's construction site is listed in `dependence-rules-and-d9.md` section 1.

**Dependence of a value.** Every known value carries `Facets<Dep>`: six sets of atoms, one per facet. A set is hash-consed in the persistent set store (`recipe_sets.rs`, kept). The empty set means closed.

**Derivation rules.** The normative list is R1–R21 in `dependence-rules-and-d9.md` section 2. Each rule cites its contract sentence and its `c9255ad` code site. The engine ports them one by one, and each becomes a rule-index entry. The rules that decide the pinned outcomes:

| Rule | Operation | Dependence |
|---|---|---|
| R1 | Reference to a bound formal | V, M, S come from the bound use. K is closed unless the formal is a pack. T is closed for a non-value formal, and for `value F:C` it is the dependence of the constraint `C`. |
| R1b | Written name or literal | All six facets closed |
| R2 | Member access `R.Name` | A missing or invisible member fails on `(R, M)` only. On success, every facet of the member is joined with `(R, M)`. R's V, K, T and S are not read. |
| R3 | Admission of argument A to a formal | The deciding facet depends on the code and the slot: kind errors read `(A, K)`; signature errors read `(A, T)` (or `(A, M)` through a structural contract); `E_CONSTRAINT` reads `(A, T)` for a value-domain slot, `(A, M)` for Surface, signature, record, value-type and context constraints, and `(A, V)` otherwise (`rules.rs:159-177`). The cause is computed in the caller, on the argument's use. |
| R4 | Default of a callee formal | The formal is bound to the default's own use, formed in the callee's binding so far. Projection treats it like a supplied argument. |
| R5 | Enclosing instance's formal | Path `Root(sym)`. At an application site it is looked up in the receiver's use environment, or passed through unchanged as an ambient atom when the consumer is inside the same instance. |
| R7, R9 | List index, pack index | The selection depends on `(L, S)` and the index's V. The result's facets are the element's own, joined with the selection. Range and type failures read only the facet named in `rules.rs:184-197`. |
| R10, R11 | Expansion, zip | Shape is the join of `(X, S)` for each expanded pack. A length mismatch produces one Zip condition with one `(length, shape dep)` entry per pack. |
| R12 | Arithmetic and comparison | An operand-type error reads that operand's T, never its V. V is the join of the operands visited. |
| R13 | `evaluate(e)` | Adds no boundary. A failed concept application under `evaluate` is closed (section 2.6). |
| R14 | `supports(e)` | A classifying boundary (section 2.6). True gives the validity dependence of `e`. False gives the cause's atoms as Value. |
| R15 | `and`, `or`, `implies` | V is the join of the decisive operands only: for a false conjunction, its first false operand; for a true disjunction, the operands of the first true conjunction. Validity joins every evaluated operand. Operands after a deciding false are not evaluated. |
| R17 | Specialization guard | A false value rejects with no dependence test (D-20). A failure is classified (section 2.6). |
| R18 | `requires all` and `requires` of a primary | The failure cause is that requirement's V. A true `requires all` adds nothing. |
| R19 | Selection | A candidate's cause is its pattern pairs, admission facets, default validity, replay and guard V. The chosen application's M is the receiver's M joined with the choice. Captures are bound to the caller's uses at their capture paths. |
| R20 | Alias transparency | A name alias passes its body's result and failure through, projected. A `type` definition closes a body failure. |
| R21 | Projection at an application site | Each atom rooted at a callee formal is replaced by that facet of the use bound at that path, walking structural paths. Atoms rooted elsewhere pass through. |

**Operations.** All are pure functions in one kernel module.

| Operation | Meaning |
|---|---|
| `join(a, b)` | Union, facet by facet |
| `decisive(operands)` | R15 for Boolean operators |
| `and(x, y)` | Concatenates conditions in authored order. An exact duplicate is dropped; nothing else is. |
| `project(x, site)` | R21, applied to `Facets<Dep>` and to every condition. Zip entries project their shape deps only. |
| `close(x)` | Every condition becomes `AnyOf(∅)`. Faults and order are kept. This is the body barrier (section 2.6). |
| `any(failures)` | Selection exhaustion: one condition whose dep is the union of every candidate cause's atoms. Its fault is the selection's (`E_NO_SPECIALIZATION` or `E_TEMPLATE_REQUIREMENT`). This is deliberately lossy and matches `retained_projection.rs:115-162`. |
| `classify(failure, owned)` | Section 2.6 |

**Mandatory siblings** (contract line 7: "Mandatory independent-sibling validation still applies after a dependent failure").
- After a failure in one mandatory operand, the later independent operands are still formed, unless every condition gathered so far is fixed (`AnyOf(∅)` or a fault that never permits rejection). The test is caller-independent.
- Their failures are combined with `and`. Nothing is classified at formation.
- This replaces the per-site local soft test, which is what dropped W3's second failure.

### 2.6 Classification, ownership and the body barrier

**Classify**
1. A condition is satisfiable for an owned set when its fault permits rejection and either:
   - it is `AnyOf(d)` and `d` contains an owned atom; or
   - it is `Zip`, and some length `L` exists such that every entry whose length is not `L` has a shape dep containing an owned atom. Ambient entries count as not owned.
2. A failure is soft when every condition is satisfiable, and hard otherwise.
3. The reported fault is that of the first condition, in authored order, that is not satisfiable. If all are satisfiable, it is the first condition's fault.

This is rule C1 with C2 from `zip_failures.rs:204-288` and `required.rs:138-162` (`pinned-cases.md` section (c)), applied to every condition kind.

**Classifying boundaries and their owned sets** (`dependence-rules-and-d9.md` section 4)

| Boundary | Owned atoms | Not owned |
|---|---|---|
| A candidate's own checks: default formation, admission, replay, a failing non-`supports` guard | Atoms rooted at the primary's formals, including those bound by the primary's own default. Captures, through their capture paths. The specialization's own defaults, as far as they read owned inputs. | Inherited lexical bindings; closed text |
| A `supports(...)` probe | Every atom read through the caller's use environment: primary formals, captures, the specialization's own defaults (even when closed text), and inherited bindings (DR-12) | Closed text written inside the probe; a callee's omitted default; ambient Zip entries |
| `evaluate(...)` | No boundary. A failure passes through unclassified, and a failed concept application under `evaluate` is closed. | |

**Unconditional outcomes.** A false guard rejects. A pattern mismatch rejects. A captured formal's admission failure with one of the five codes in `rules.rs:34-40` rejects without a dependence test.

**Candidate outcome**

```rust
pub enum CandidateOutcome { Selected(Rc<BoundFrame>), Rejected(Failure), Hard(Failure) }
```

- `Hard` keeps the whole failure, cause included. A failed selection is seen by its consumers as a `Failure` built from the completion table in `pinned-cases.md` section (e):

| Selection result | Failure seen by consumers |
|---|---|
| Entry requirement failed | The entry requirement's cause |
| A hard candidate | That candidate's failure (the first in registration order) |
| Fallback requirement failed | The fallback's cause |
| Exhaustion | `any` of the candidate failures, joined with the fallback's cause under D-19 |
| Ambiguity, duplicate | A fixed failure |

- Each outer consumer projects the failure and classifies it again at its own boundary. Two exceptions close the failure instead: the hard result of an inner `supports` probe, and a hard framework stage error.
- Worked example, `tests/scheduler_aliases.rs:144-182`:
  1. Pick's guard fails on the inherited `M`. It is hard at Pick's candidate, which does not own `M`, and the cause is kept.
  2. Inside `Use`'s probe, the member-probe node of `Outer[M].Result` owns all of Outer's inputs, so the failure is soft there and becomes the value `false` with that cause.
  3. `Use`'s candidate then rejects on a false guard whose V projects to its own `M`.
  
  Pinned: `Outer[TypeKey].Result` is a hard `E_CONSTANT_RUNTIME`, and `Use[TypeKey].Result` is `Text`.

**Body barrier** (contract section 2; `ExpressionValues-DRAFT.md:251-285`, closure case 6; D-25). `close` is applied, and only here:

| Failure source | Code site at `c9255ad` |
|---|---|
| A failure in the body of a selected concept | `RS/completion.rs:231-238` |
| A false or failing entry requirement of the selected concept | `:182-199` |
| A concept consumed by an ordinary, non-`supports` call | `RS/call_task.rs:115-117`, `:341-344` |
| A concept body failure reached under `supports`; only the selection or interface failure stays classifiable | `RS/call_task.rs:314-340` |
| A `type` definition body | `RS/source_uses.rs:353-359` |
| A field's declared type | `SU/description.rs:219-237` |
| A member alias body on the retained member node | `RS/member_task.rs:161-170` |
| A member read by a non-probe consumer | `RS/member_task.rs:307-310`, `:542-546` |

Name aliases, member aliases and alias templates are transparent.

Pinned:
- `tests/g6au_retained_concepts.rs:263-305`;
- `tests/probe_sources.rs:590-609`;
- `tests/scheduler_variadics.rs:621-633`;
- `tests/g6au_retained_concept_permissions.rs:26-86`.

### 2.7 Worked derivations

**The 20 D-9 programs** (`tests/probe_sources.rs:216-308`). Query `Choose[Present]` with `Choose[M] requires supports(<call>)`. All 20 are pinned hard `E_TEMPLATE_REQUIREMENT` at line 3. In every row the cause that reaches Choose's candidate is closed, so the candidate is hard.

| # | Call | Deciding atom(s) in the producer | What is written at that path |
|---|---|---|---|
| 1 | `Need[Missing]` | `(X, M)` | `Missing`, closed |
| 2 | `Need[Missing]` through alias `Key` | `(Xs[0], M)` | `Missing` |
| 3 | `Need[]` | `(X, M)` | Need's default `Missing`, closed |
| 4 | `Need[Container[M, Missing]]` | `(X.<Y>, M)` | `Missing`; M sits at `X.<X>` |
| 5 | same, `.Absent` | `(X, M)` = Container's M ∪ choice | closed |
| 6 | `Need[M, -1]` | `(N, V)`; decisive operand only (R15) | `-1` |
| 7 | `Need[Types.View[Integer, M]]` | `(T, M)` = receiver M ∪ choice | closed; M is never read |
| 8 | `Need[Types[M].View]` | `(T, M)`; R2 reads only the receiver's M | closed; M is only in V |
| 9, 10 | `Need[Missing, M]` | `(Xs[0], M)`, `(Xs, S)` | written list: shape closed, element 0 `Missing` |
| 11 | `Need[]` | `(Xs, S)` | empty written list |
| 12 | `Peel[M, Missing, M]` through `Drop` | Peel's `(Xs[1], M)`, `(Xs, S)` | `Missing`; written shape |
| 13 | `Outer[M, Missing].Need[M]` | `(Y, M)` with `Y` inherited from Outer (R5) | found in the receiver: `Missing` |
| 14 | `Need[[0, M.N]]` | `(Items[0], V)`, `(Items, S)` | literal `0`; literal shape |
| 15 | `Need[Selected[M, Missing]]` | `(X.<B>, M)` through capture path `Root(Y)` | `Missing` |
| 16 | `Need[Selected[Integer, Integer, M]]` | choice: Kind facets of the three positions | M is read for Kind only, which is closed for a non-pack formal |
| 17 | `Need[Selected[Integer, M]]` | `(Xs_S[0], K)` | `Integer` |
| 18 | `Need[Selected[Integer, Text, M]]` | `(X_S, V)`, `(Y_S, V)` | `Integer`, `Text` |
| 19 | `Need[Holder[M]]` | `(fam(Item), V)`, `(Item.<X>, K)` | `Holder`; M's Kind is closed |
| 20 | `Need[Selected[Types.Wrapped[Integer, M]]]` | `(Item.<X>, M)`, `(Item, M)` | `Integer`, `list`; M is never read |

**Other pinned cases**

| Case | Derivation | Pinned |
|---|---|---|
| `probe_sources.rs:331-334` E1–E4 | E1: `(N, V)` of `Positive`, where `-1` was written. E2–E4: the false operand is closed, and a true `requires all` adds nothing. | hard `E_TEMPLATE_REQUIREMENT` |
| `probe_sources.rs:351-359` E5 | False `requires all` with cause `(N, V)`; N is the candidate's own N | soft: A = B |
| `probe_sources.rs:312-323` | `Need[M]`: `(X, M)` ← M is owned, soft. `Need[Missing]`: closed text, hard | A = D, B hard, C = D |
| `g6au_admission.rs:113-127` (value `N:Types.Small`) | A value-slot `E_CONSTRAINT` reads `(N, T)`; T of a value formal is its constraint's dependence, which is closed | hard `E_CONSTRAINT` |
| `g6au_admission.rs:63-87` (`Holder[M]` into a Surface-constrained formal) | A structural `E_CONSTRAINT` reads `(A, M)`; M of `Holder[M]` is the receiver's M ∪ choice, which is closed | hard `E_CONSTRAINT` |
| `g6au_retained_concept_permissions.rs:143-169` (`C[K]+1>0`) | An operand-type error reads T. The concept result's T does not depend on K. | hard `E_CONSTANT_OPERAND_TYPE` at line 3 |
| `scheduler_review_regressions.rs:206-257` (six argument orders) | `and` keeps both conditions. `E_MEMBER` on `Empty.Missing` is `AnyOf(∅)`. The reporting rule picks it whatever its position. | `E_MEMBER` at that position, in all six orders |
| `scheduler_review_regressions.rs:449-488` (receiver `"1"`) | `and(zip, type error on the receiver)`. The receiver condition is fixed and is reported. | `E_CONSTANT_OPERAND_TYPE` |
| `scheduler_review_regressions.rs:330-351` (lengths 1, 1, 2) | One Zip condition: `(1, As)`, `(1, Bs)`, `(2, Cs)`. Projected, As is owned while Bs and Cs are written. Fixed lengths 1 and 2 differ, so it is hard. | `E_PACK_LENGTH_MISMATCH` |
| W3 | `and(AnyOf{(As[*], M)}, AnyOf{(Bs[*], M)})`. With the caller supplying only As, the Bs condition projects to `AnyOf(∅)`. | hard `E_MEMBER` in both orders |
| Constructed: `supports(Outer[V, V].Broken[1])` | Zip entries carry shape deps only. Both lengths come from written lists, so both are fixed and they differ. | hard |

Step 1.2 must reproduce every row above executably, from the chains in the evidence files, before any engine code is written.

### 2.8 Cycles, limits and effects

**Cycles** (`pinned-cases.md` section (g))
- A stalled SCC is reported with its members and labelled request edges. A label is `(phase, candidate index, line, column, call index)`, using the phase order Entry, Candidate, Fallback, ConceptEntry, Concept, Member.
- **SCC containing a source-like key** (`Reference`, `Symbol`, `Member`, `AliasBody` or `Creation`):
  - every member is retired with one shared failure;
  - its code is `E_INSTANCE_CYCLE` if a `Creation` is a member, else `E_CONCEPT_CYCLE` if a concept application is, else `E_ALIAS_CYCLE`;
  - it is anchored at the least source member, ordered by (rank, file, position).
- **Otherwise**, only keys whose `retire_on_cycle()` is true are cut: the guard check of a support-guard candidate, and concept, support and scalar calls.
- **SCC containing a concept:**
  - each application on the cycle takes `E_CONCEPT_CYCLE` if its primary is a concept, else `E_ALIAS_CYCLE`;
  - it is anchored at the edge that re-enters it;
  - applications on a path into the cycle inherit their target's diagnostic (`RS/cycle_projection.rs:92-201`, ported);
  - these outcomes are `Run`, so each root run projects for its own entry.
- **Pure-module SCC:** the cycle failure is `Stable` (`E_ALIAS_CYCLE`, anchored at the guard's support source).
- Cycle faults never permit rejection.
- Pinned: `tests/g6au_retained_concept_resources.rs:46-86`, `:91-150`, `:156-195`, `:198-228`.

**Limits** (`pinned-cases.md` section (h))
- A limit failure is an ordinary `Run` failure with `FaultKind::Limit`. It renders as `E_CONCEPT_LIMIT` when the requested application is a concept and as `E_ALIAS_LIMIT` otherwise; this replaces the three code rewrites.
- `cost(requester, requested)` reproduces today's rule:
  - +1 for `AliasBody` and `Creation`;
  - +1 for a `Reference` or a causal form at a different site from its requester;
  - +1 for the first request in the run of a child application selection;
  - 0 otherwise.
- The first requester in a run fixes a key's depth for that run. This is sound because only `Run` outcomes can observe it.
- Synchronous recursion in the kernel keeps `Store::frame(depth)` (21 sites).
- DR-3 holds: a limit failure is visible to every requester in the run and is reported at the root.

**Effects** (`pinned-cases.md` section (i))
- Source-like keys keep an `effects` bit. A probe, alias, signature, registration or description edge clears it for every descendant.
- `Creation` with `effects == false` fails as "unavailable in read-only evaluation", and that failure is never permitted to reject. This is the only route to allocating an instance.
- Pinned: `tests/scheduler_components.rs:130-141`, `:227-256`.

### 2.9 Query families and external surface

**Families.** The final list is fixed in step 1.3. Every `Operation`, `Source` and `Output` variant at `c9255ad` must map to exactly one family, or be listed as removed with a reason. The intended shape:

| Family (key) | Outcome | Replaces |
|---|---|---|
| `Signature { family }`, `Registration { family }` | signature; registered specializations | `Operation::Signature`, `Source::Signature`, `Source::Registration` |
| `Patterns { family, environment }` | pattern arguments | `Source::PatternArguments` |
| `Slot { formal, environment }` | `Outcome<Slot>` | `Operation::Slot` |
| `Reference { site, environment, effects }` | `Outcome<TermId>` | `Source::{Entry, RegisteredEntry, Reference, Pattern, Symbol}` and the causal duplicate |
| `Member { receiver, name, effects }` | `Outcome<TermId>` | `Source::Member`, `Operation::Member`, three member mechanisms |
| `Value { site, environment }` | `Outcome<Value>` | `Operation::{Expression, Call}`, three scalar walkers |
| `Compatible { actual, expected }` | `Outcome<()>`, keyed on unaliased terms | the Session map `compatibility` (W2) |
| `Bound { application, candidate }` | `Outcome<BoundFrame>` | `Operation::Formal`, the frames table, three binder schedules |
| `Check { application, candidate, index }` | `CheckStage` | `Operation::{Replay, Guard}` |
| `Candidate { application, candidate }` | `CandidateOutcome` | `Operation::Candidate` and the 15 hand-assembled classification sites |
| `Selection { application }` | selection record | `Operation::{Selection, EntryRequirement, FallbackRequirement}`, the seven Session maps |
| `AliasBody { instance }` | `Outcome<TermId>` | `Source::Alias` with its cached cause |
| `Concept { application }`, `Creation { site, environment }` | typed | `Operation::Concept`, `Source::Creation` |

**Rules that go with the families**
- **One evaluator.** Every reference returns `Outcome<TermId>` with its `Facets<Dep>`. The plain route is the case where every dep is empty.
- **One binder.** The resumable schedule in `binder.rs` is kept. One driver feeds it from one cursor that steps over captured packs, and it is the only caller. `Bound` is its result.
- **One admission path.** `admit(cx, slot, argument)` requests `Compatible` on the unaliased pair.

**External surface (unchanged).** At step 5.2, `garns_resolver::templates` becomes a facade over the engine. It provides exactly what product code, `native/parser` and the Python tests use (`surface-and-crates.md` sections 1–3):

| Item | Detail |
|---|---|
| Types | `Session`, `Term` (with the nine variants product code matches: `Application`, `Bound`, `Component`, `Constant`, `Declared`, `Family`, `FamilyView`, `Nominal`, `Pack`), `TermId`, `EnvironmentId`, `InstanceId`, `PackId`; `Failure { code, message }` from `Session::new` |
| `Session` fields | `core`, `store` (the kernel `Store`), `route_audit` |
| `Session` methods | `new`, `resolve`, `resolve_scheduled`, `apply_scheduled`, `published_application`, `published_application_environment`, `published_component`, `declaration_environment`, `constant_value` |
| `Store` members | `term`, `unalias`, `contains_dependent`, `empty_environment`, `bindings`, `parent_environment`, `environment_instance`, `instance_key`, `elements`, `creation_sites`, `component_environment` (mutating), `owned_environment` (mutating), `max_depth` |
| `RouteAudit` | Kept as a type in the product crate with its four maps. The facade adds 1 to `scheduler["entry"]` per root query and leaves `root` and `in_task` empty. That keeps `native/parser/src/resolved_graph.rs:525-532`, `resolved_graph/build.rs:224` and `tests/test_resolved_graph_native.py:230-240` passing unchanged. |
| Kept unchanged | `prototype.rs`, `examples/gate0.rs`, `examples/core_parity.rs`, `examples/resolved_graph.rs` |

The in-file tests in `src/application.rs` read `store.counters.instances`. They are changed to an instance-count accessor in step 5.2.

### 2.10 What is carried from `c9255ad`

Every file of the engine is assigned once (`surface-and-crates.md` section 8):

| Set | Lines | Files |
|---|---|---|
| Carried as code: copied into `garns_kernel` | 5,873 | 12 |
| Carried as code: the operator shim, into `garns_engine` (DR-6) | 562 | 1 |
| Logic ported by reading, with the oracle as reference | 15,764 | 41 |
| Not carried | 9,449 | 33 |
| **Total** | **31,648** | **87** |

**Carried files and the edits each needs** (`surface-and-crates.md` section 5)

| File | Lines | Edits |
|---|---|---|
| `intern.rs`, `stack.rs` | 163 | none. They move with `garns_decl`. |
| `packs.rs` | 1,030 | none. Lint exemption by path (section 3.10). |
| `execution.rs`, `execution/graph.rs`, `execution/tests.rs` | 1,523 | The runtime changes of section 2.3. Widen the API items the engine calls. Change the comment at line 1, which uses the word "retained". |
| `recipe_sets.rs` | 242 | `Facet` now comes from the kernel. Widen 16 items. |
| `semantic.rs` | 105 | Parent re-exports. Interned member names. |
| `model.rs` | 1,038 | Remove the 102-field `Counters` and its 8 sites, replacing them with the work record. Code strings become `FaultKind` (2 sites). Widen the items the engine and facade use. Split into `store.rs` and `terms.rs` to meet the file-size rule. |
| `matching.rs` | 1,110 | `InputPath` and `Facet` now come from the kernel; the recorder is kept, because it produces the facet-level pattern causes. The `rules::family_signature_non_match` call becomes a `FaultKind` method. Counters become the work record. Split `match_at` (209 lines). |
| `binding.rs`, `binder.rs` | 662 | 17 code strings become `FaultKind`. Remove the test-only paths `bind_with`, `expand`, `pack_element`, `index_expansion` and `FormedBinding`. Counters become the work record. |

**Not carried** (9,449 lines):
- the parity harness;
- the driver and its Session tables;
- the projection files;
- the duplicate walkers;
- the unreachable planner, eligibility and `scalar_task.rs` code;
- the `*_uses.rs` husks.

The list with lines is in `surface-and-crates.md` section 8.

### 2.11 Decisions for the owner

DR-1 to DR-9 were accepted by the owner on 15 November, at their defaults. DR-10 to DR-12 are new in this revision. Their defaults keep the `c9255ad` behaviour, and they need the owner's acceptance before the step named in the table.

| Id | Decision | Default (status) |
|---|---|---|
| DR-1 | Failure rule: keep the causal per-caller rule, or adopt a positional rule with a definition-time check | Keep (accepted) |
| DR-2 | Atom granularity | `(InputPath, Facet)`, as at `c9255ad` (accepted as "as today"; revision 1 misdescribed "today", corrected here) |
| DR-3 | A limit is visible to every requester and reported by the root | Accept (accepted; realised as `Run` failures, section 2.8) |
| DR-4 | The crate split | Accepted as proposed; revision 2 corrects its layering (section 2.2) |
| DR-5 | Where the work lands | Branch `resolver-redesign` from `c9255ad` in the garns repository, and `resolver-redesign-inplace-probe` for step 3.7 (accepted; branch names added here) |
| DR-6 | Value-level operator entry point in `native/values` | Keep the 562-line shim (accepted) |
| DR-7 | W3 expects hard `E_MEMBER` | Yes (accepted) |
| DR-8 | Contract on diagnostics | Code, file, line, column and related positions are contract; message text is not (accepted) |
| DR-9 | The 15 unsupported exits | Classified one by one in step 1.4 (accepted) |
| DR-10 | Token-text comparison of requirement clauses and formal constraints (section 1.3) | Keep the `c9255ad` behaviour, with a rule-index gap. Needed before step 4.3. (Proposed.) |
| DR-11 | The 20 unruled concept differences, including X-6 | Keep the `c9255ad` behaviour as expectation. Needed before step 4.10. (Proposed.) |
| DR-12 | Whether an inherited binding is owned under `supports` | Keep both `c9255ad` behaviours (owned for an ordinary condition, not owned for a Zip entry), and add one isolating case for the ordinary shape. Needed before step 4.6. (Proposed.) |

## 3. Using the existing engine and tests as tests

### 3.1 The frozen oracle

- **What it is.** `native/oracle` is a copy of the whole `native/resolver` crate at `c9255ad`, including `tests/`, `tests/data/` and `examples/`. Its package is renamed `garns_resolver_oracle`.
- **Fixture paths.** Its relative fixture paths (`../../../tests/fixtures/…`, `../../../dev-docs/examples/…`) resolve the same from `native/oracle`; this was checked by both reviewers.
- **Permitted edits.** Exactly four, made in step 0.1 and never again:
  1. the package name;
  2. a capture module (section 3.4);
  3. two calls into it, at `resolve_scheduled` and `apply_scheduled`;
  4. source registration in its copy of `tests/support/mod.rs` and in the two tests that build their own `Session` (`template_sources.rs:730-744`, `g6au_retained_concept_resources.rs:326-362`).
- **Dependency check.** The oracle must be absent from the normal and build dependency closure of every crate except `garns_conformance`, where it is a dev-dependency, and from the wheel's dependency closure. A test in `garns_conformance` runs `cargo metadata` and asserts this.
- **Baseline.** At `c9255ad` the oracle's suite passes as follows:
  - 575 tests pass across the resolver, values and syntax crates; 1 is ignored.
  - 1 test fails in an export without `garns/`, and passes from a full checkout with Python 3.10 or later.
  - The Python unit suite passes 1,036 of 1,036 with the native wheel built from `c9255ad`. That needs `PYTHONPATH` set to the repository root, and `lark` plus `yidl-dataclass` from `requirements-module-model.txt`.

### 3.2 Case model

```rust
pub struct Case {
    documents: Vec<(String /*path*/, String /*text*/)>,
    session: SessionParams,              // max_depth, verify_deferred_composition
    script: Vec<Step>,                   // ordered, as recorded
    order: OrderClass,                   // Independent | OracleOrderDependent
    rule: Option<RuleId>,
    status: CaseStatus,
}
pub struct Step { query: QueryRef, environment: EnvRef, expected: Observed }
pub enum CaseStatus { Captured, Authoritative, Reviewed }
```

**Fields**
- `QueryRef` is the query site's file, line and column, plus the alias name when the site follows `=`.
- `EnvRef` is either empty or a rendered environment. Only `scheduler_variadics.rs:543` passes a non-empty one.

**Statuses**
- `Captured`: the oracle outcome, not yet reviewed.
- `Authoritative`: hand-written or ruled.
- `Reviewed`: a captured outcome that a reviewer has confirmed against a rule id.

**Order class**
- The runner computes it at capture time by replaying each script against the oracle three ways: in recorded order, in reverse, and with one session per query.
- A case is `Independent` when all three agree, and then the new engine must agree in all three orders, cold and warm.
- Otherwise it is `OracleOrderDependent`, and the new engine must match the recorded outcome at each script position. The pinned example is `tests/g6au_nested_supports_resources.rs:220-240`.

### 3.3 Observation

```rust
pub struct Observed { result: Rendered, class: u32, equivalent_to: Vec<u32>, dependent: bool }
pub enum Rendered { Term(String), Error(DiagnosticView) }
pub struct DiagnosticView { code: String, file: String, line: u32, column: u32,
                            related: Vec<(String, u32, u32)>, message: String }
```

**Rendering.** A total, id-free rendering of all 23 term variants, specified in step 0.2 from `test-capture-inventory.md` section 3:
- variant tag and qualified symbol path (file, owner path, name);
- environment bindings, flattened and sorted by formal path;
- pack elements in order;
- for an `Application`, the selected specialization's path;
- for a `Component`, the instance key and creation-site path;
- for a pending form, the source position of its syntax node plus its environment;
- for a constant, its value and type;
- domains as category sets, signatures as formal lists, and constraints by their spelling.

**Identity classes**
- `class` numbers each distinct result within a session, in order of first appearance. `equivalent_to` lists the earlier classes that the store's equivalence relation (`Store::equivalent`) relates to it.
- So identity is compared exactly, even where two renderings might coincide. That covers the identity assertions in `scheduler_components.rs:13` and `:39-42`, and `template_sources.rs:67-72` and `:517-522`.

**Diagnostics**
- Code, file, line, column and related positions are compared (DR-8). The message is recorded but not compared.
- A difference in message only is filed as representation-only (section 3.5).

**Two renderers, one specification.** The oracle's capture module and the engine adapter each implement the specification. On every capture case, the oracle's rendering of its own result must equal the specification's reference rendering produced in step 0.2.

### 3.4 Capture

**Hook.** In the oracle's `resolve_scheduled` and `apply_scheduled`. Every session-driven test passes through these:
- the 339 tests that go through `support::resolve`, `support::reference` and the file-local helpers;
- the graph and application entries.

The parity harness bypasses them, and its 25 tests are dropped.

**Writer**
- A recorder is created per `Session`, with the documents registered by the oracle's test support.
- It writes one file per session, named by test binary, test thread name (which is the test name) and sequence number.
- Writes go to a temporary file and are renamed on drop, so a session that ends by panic is recorded and marked incomplete.
- The re-executed child of `scheduler_review_regressions.rs:179-187` writes its own file. A file killed mid-write never appears.

**Coverage table.** For each of the 58 files, the step 0.3 exit records tests run against cases captured; every zero has a stated reason. The expected dispositions:

| Tests | Disposition |
|---|---|
| 298 through `support::resolve` / `reference`, and 41 through file-local helpers (5 files) | Captured |
| 19 graph-golden tests and the 12 `application_graph.rs` tests | Captured at the session level, and also kept as graph tests run against the facade at step 5.4 |
| 25 parity tests | Dropped with the parity harness |
| 8 declaration-level tests (`declarations.rs`) and 2 in `import_paths.rs` | Move with `garns_decl` |
| 17 Store-level tests (`templates.rs`) and 7 in `environments.rs` | Move to the kernel where their subject is carried, and are dropped otherwise (listed) |
| `variadic_coverage_reconciliation.rs` (1 test without a query) | Listed with its subject |
| The remaining files outside the support funnel (`packs.rs`, `name_lookup.rs`, `library_entry.rs`, `prototype.rs`, `substitution.rs`, `resolved_graph*.rs`) | Per file, from `test-capture-inventory.md` section 1: kept where their subject is kept, moved with their subject, or dropped with a stated reason |

**The 74 in-source unit tests** (`surface-and-crates.md` section 7)

| Tests | Disposition |
|---|---|
| 40 (runtime 21, stall graph 4, packs 8, stack 2, declaration paths 5) | Carried with their files |
| 5 matcher recorder tests | Carried, because the recorder is kept |
| 5 in kept product files | Kept; 4 are adjusted at step 5.2 |
| 17 in ported files | Re-expressed as cases or kernel tests in the step that ports their subject |
| 4 operator-shim tests | Carried with the shim |
| 3 in unassigned files | Listed in step 0.3 |

**Volume.** Growth tests generate one program per size, up to 1,024 elements. Their captures are stored as generators with parameters, not as literal sources (section 3.8).

### 3.5 The differential and its ledger

The new engine runs every case. Each difference from the expectation is a ledger entry in exactly one class:

| Class | Who files | Required evidence | Who closes |
|---|---|---|---|
| Oracle wrong | The implementer | A decided rule (a D-number, a DR row, or a dated owner ruling; a rule-index gap does not count), and an authoritative case added to the corpus | A reviewer, at the phase gate |
| Intended change | The implementer | The owner decision that allows it | The owner |
| Representation only | The implementer | Equality after the stated normalisation: message text, related-note order, or graph node-id suffixes | A reviewer, at the phase gate |
| Defect in the new engine | Anyone | The failing case | The fix plus the passing case. A defect blocks its step. |

**States.** Open, proposed (filed with evidence), or closed.

**Gate condition.** A phase gate passes with no open or proposed entries and no defects. Step 5.2 additionally requires that every captured case either agrees or has a closed entry.

### 3.6 Independent evidence

The new engine is ported by reading the oracle, so a defect present in both cannot show up in the differential. The only independent expectations are:
- the 140 hand-written rows;
- the 26 probes;
- the review counterexamples;
- the derivation table in section 2.7.

Each phase exit reports how many cases of each status it covers.

### 3.7 Cost

**Work record.** `garns_kernel` has one `Work` record of at most 12 named fields, incremented inside the pure functions whose cost the runtime cannot see:
- dependence set unions and node visits;
- projection memo misses and path steps;
- classification steps;
- matcher steps and ordering pairs;
- environment steps.

`Db::metrics()` returns `Work`, the runtime metrics (`execution.rs:43-56`), the set-store metrics (`recipe_sets.rs:49-57`) and the pack work (`packs.rs:22-35`). Nothing else counts work, and tests may read only `Db::metrics()`.

**Growth programs**
- These are the generators of the existing growth tests, carried as parameterised cases. Their files are listed in `test-capture-inventory.md` section 6, among them:
  - `scheduler_growth.rs` (all shapes);
  - the `g6au_*_growth.rs` files;
  - `retained_structural_paths.rs`, `retained_pack_expressions.rs` and `retained_member_values.rs`;
  - `selection_records.rs`, `probe_sources.rs` and `zip_failures/tests.rs`.
- Sizes are those of the source test (64 and 256, or 256 and 1,024).

**Bound.** For every metric, `b ≤ 4.5 × max(a, 1)`, where `a` and `b` are the metric at the smaller and larger size. Wall-clock time is not asserted.

**Step 1.2.** The same bound applies to the cause algebra on generated causes. It includes a negative control, a deliberately quadratic `project`, which must fail the bound.

### 3.8 Growth and session parameters in cases

- A case from a growth test stores its generator name and parameters, and the runner expands it.
- `max_depth` and `verify_deferred_composition` are session parameters (section 3.2). The one test that changes `max_depth` mid-session (`template_sources.rs:909`) is recorded as a script step that sets the parameter.

### 3.9 Size reporting

**Reporting**
- Every phase exit reports lines per crate against the targets in section 2.2, and lines per step against its figure in section 4.
- Targets and figures are reported, not enforced.
- Work stops and returns to the owner only when a crate exceeds 100% over its target (owner ruling, 15 November).

**What still shows drift.** That stop is loose: the engine and kernel stop points (24,000 and 14,000) together exceed the engine being replaced. Drift therefore shows in the per-step report and in the structure lint, not in the stop rule.

### 3.10 Structure lint

**Home.** An integration test in `garns_conformance`, written with the standard library only. It blanks comments and strings, then matches.

**Scope.** `garns_kernel`, `garns_engine` and `garns_conformance`, tests included. It does not cover `garns_decl` (moved, not rewritten), `garns_resolver` or the oracle.

| Rule | Detection |
|---|---|
| No code or message comparison | A string literal beginning `E_`, or a `.code` or `.message` operand, in a comparison or `matches!`; and any `.contains("UNSUPPORTED")` |
| No `unreachable!` | Any `unreachable!(` in `garns_engine`. In `garns_kernel`, only the listed sites in `packs.rs` (6) and `recipe_sets.rs` (1). |
| No pointer keys | `as *const … as usize` |
| No shared mutable state outside the runtime | `RefCell`, `Cell`, `Mutex`, `static mut` or `thread_local!` in `garns_engine`, except in `db.rs` |
| No glob imports between engine modules | `use super::*` in `garns_engine`. Allowed in `garns_kernel`'s carried files. |
| File size | At most 800 physical lines. Exempt by path: `packs.rs` (1,030, carried unchanged), `execution/tests.rs` (740) and `matching.rs` until step 2.5 splits it. |
| Function size | At most 120 lines, counted from the `fn` line to its closing brace. Exempt: `execution/tests.rs::fixture` (126). |
| Banned words | `retained`, `legacy`, `parity`, `v2` in identifiers, paths and comments |

The lint runs from step 0.5. Every exemption is listed in the lint source with its reason.

### 3.11 Rule index

A table with the rule id, a one-sentence statement, the source document and section, and the cases that exercise it. Seeds:
- R1–R21;
- the C1/C2 classification rules;
- the barrier;
- the cycle, limit and effects rules;
- D-9 to D-29;
- the DR rows.

Every case and every ledger entry cites a rule id. A rule with no case is listed as a gap.

## 4. Plan

**How to read it**
- Phases are milestones. Each step is one goal, and its line figure is a target, reported as in section 3.9.
- Steps marked ∥ may run in parallel once the step they follow has landed. They are still done by one implementer unless the owner assigns more.
- Each phase names a single owner for its shared files (`keys.rs`, `faults.rs`, `outcome.rs` and the evaluator's dispatch).

**Failure actions**
- A phase exit that fails stops the plan and returns to the owner with the failing evidence.
- In Phases 3 to 5, a step that would need a change to the kernel or the query contract stops and returns to the owner. It is not patched in place.

### Phase 0: baseline and harness

**Outcome.** The old engine is measurable through the neutral runner. No engine code.

| Step | Goal | Lines |
|---|---|---|
| 0.1 | Make the branch `resolver-redesign` from `c9255ad` in a gwz local lane of `garns-wz`; `c9255ad` is on origin as `codex/resolver-unification`. Add this document, its reviews and evidence to the branch. Create `native/oracle` with the permitted edits of section 3.1, register it in `native/Cargo.toml` and `native/Cargo.lock`, and add the dependency check. | copy + 150 |
| 0.2 | Write the case format, the runner and the oracle adapter. Specify the rendering of all 23 term variants, with reference renderings for one case of each. | 450 |
| 0.3 (after 0.2) | Capture module and writer. Capture the corpus and compute order classes. Produce the per-file coverage table. | 400 |
| 0.4 (after 0.2) | File the 140 rows, 26 probes, review counterexamples and section 2.7 rows as `Authoritative` cases. | 300 |
| 0.5 ∥ | Structure lint and size report. | 300 |
| 0.6 ∥ | Baseline sheet: the counts in section 1.2, as the numbers to beat. | none |

**Exit**
- The runner reproduces 100% of `Independent` captured cases against the oracle in three orders, and every `OracleOrderDependent` case in recorded order.
- 140 of 140 rows pass.
- Of the probes: 10 of 26 pass and the other 16 are marked "oracle wrong" under W1–W3. The 2 graph-entry probes run through the adapter's graph mode.
- The coverage table has no unexplained zero.

### Phase 1: design closure

**Outcome.** Every open design question is answered by an executable model or a ruling.

| Step | Goal | Lines |
|---|---|---|
| 1.1 | For DR-1 to DR-12, list the cases each affects. Obtain the owner's decision on DR-10 to DR-12. | none |
| 1.2 | Build `Facet`, `InputPath`, `Facets<Dep>`, the conditions and the seven operations as a standalone kernel module, with law tests. Then add one executable chain per row of section 2.7 and the 8 zip masks, each stating the atoms at each producer, the projection at each site, and the classification at each boundary. Then the growth bound, with its quadratic negative control. | 900 |
| 1.3 ∥ (after 1.2) | Query catalogue: the final families, keys, outcomes, lifetimes, `retire_on_cycle` and `cost`. Map every `Operation`, `Source` and `Output` variant. The type skeleton compiles. | 350 |
| 1.4 ∥ | Ledger of the 15 unsupported exits (DR-9). | none |
| 1.5 ∥ | Rule index for the template core, with its gaps listed. | none |

**Exit**
- Step 1.2 reproduces every row of section 2.7 and the zip masks, and passes the growth bound.
- If any row cannot be reproduced, the plan stops and returns to DR-1 and DR-2.

### Phase 2: kernel

**Outcome.** `garns_decl` and `garns_kernel` compile and test on their own. No behaviour changes; the old engine is untouched.

| Step | Goal | Lines |
|---|---|---|
| 2.1 | Move `cst.rs`, `intern.rs`, `stack.rs` and `declarations/` to `garns_decl`, with the 14 visibility widenings and the re-exports of section 2.2. The whole workspace and the oracle still build and pass. | move |
| 2.2 (after 2.1) | Copy the interner users, pack store and persistent sets into the kernel, with their tests. Add `Facet`, `InputPath` and `FaultKind`. | copy + 300 |
| 2.3 ∥ | Runtime changes 1–5 of section 2.3. | 350 |
| 2.4 ∥ | Terms and environments: split `model.rs`, remove the counters, add the work record, and turn code strings into `FaultKind`. | 400 edited |
| 2.5 ∥ | Matcher: kernel paths and facets, the recorder kept, `match_at` split. | 350 edited |
| 2.6 ∥ | Binder data and schedule: the `FaultKind` sites, and removal of the test-only paths. | 200 edited |

**Exit**
- Carried tests pass: runtime 21, stall graph 4, packs 8, stack 2, declaration paths 5, matcher recorder 5, plus the Store-level tests that moved.
- The lint is clean, with its listed exemptions. Sizes are reported.

### Phase 3: vertical slice (go or no-go)

**Outcome.** A thin engine resolves the cases that broke the old design. Time box: 10 working days, with step 3.7 inside it.

| Step | Goal | Lines |
|---|---|---|
| 3.1 | `Db`, `Query`, outcomes, faults, lifetimes and the runner adapter. | 450 |
| 3.2 | `Reference`, `Symbol` and `Member` with `Facets<Dep>`. | 500 |
| 3.3 | The one binder driver, and `admit` with `Compatible`. Closes W1 and W2. | 500 |
| 3.4 | `Bound`, `Check`, `Candidate` and `Selection`, with classification and the completion table. | 500 |
| 3.5 | `AliasBody`, projection and the mandatory-sibling rule. Closes W3 and the zip case. | 450 |
| 3.6 | Expansion, zip, pack and list index, and Boolean `decisive`: the minimum for the slice set. | 500 |
| 3.7 ∥ | On `resolver-redesign-inplace-probe`, from `c9255ad`: typed request wrappers and depth charged in the runtime, in place, for two days. Report the lines changed, the tests kept green and the defects found. | separate |

**Slice set**
- the 24 session probes;
- D-9 rows 1, 4, 6, 9, 13, 14, 16 and 19;
- `g6au_admission.rs:63-87` and `:113-127`;
- `scheduler_aliases.rs:144-182`;
- `scheduler_review_regressions.rs:206-257`, `:330-351` and `:449-488`;
- the alias, expansion and default rows of the hand-written set.

**Gate.** The owner rules, on the report:

| Criterion | Decided by |
|---|---|
| The slice set passes in all orders, cold and warm | The runner's report |
| Engine lines | The size report, against the 3,500 target. It stops only above 7,000. |
| No shared mutable state outside the runtime, and the lint clean | The lint |
| Growth bound on the slice cases' generators | The growth report |
| Comparison with the in-place probe | Step 3.7's report, compared by the owner |

If the gate fails, the plan returns to the owner with step 3.7's result. The fallback in section 5 needs its own reviewed plan before it starts. Phases 0 to 2 serve both routes.

### Phase 4: engine for the template core

**Outcome.** The new engine resolves everything the oracle resolves.
- One step per rule group. Each closes on its cases and its rule-index entries.
- Steps 4.1 to 4.16 may run in parallel after Phase 3, subject to the shared-file owner. Steps 4.17 to 4.19 run after them.

| Step | Rule group | Lines |
|---|---|---|
| 4.1 | Signatures and slots | 450 |
| 4.2 | Value and type defaults (R4) | 400 |
| 4.3 | Specialization patterns and ranking (DR-10) | 500 |
| 4.4 | Family patterns and the family-signature relation | 450 |
| 4.5 | Entry and fallback requirements, and exhaustion (D-19) | 400 |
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
| 4.18 | Limits and depth cost (DR-3) | 300 |
| 4.19 | Diagnostic rendering and anchoring | 300 |

Phase 3 steps total about 2,900 lines and Phase 4 steps about 8,050, together about 10,950 against the engine target of 12,000.

**Exit**
- 140 of 140 rows and 26 of 26 probes pass.
- Every captured case agrees, or has a closed ledger entry.
- The growth bound holds for every generator.
- Sizes are reported.

### Phase 5: cutover

**Outcome.** One engine in the product.

| Step | Goal | Lines |
|---|---|---|
| 5.1 | The facade of section 2.9, and `RouteAudit` in the product crate. | 300 |
| 5.2 | Prepared as one change: point `garns_resolver::templates` at the facade, delete the old engine (`templates/**` except the facade, and the copied kernel originals), delete `templates/parity/**` and `examples/template_parity.rs`, and adjust the `application.rs` in-file tests. Before committing, run step 5.4's checks on it. If they fail, it is not committed. Once committed, the rollback is reverting that one commit. | deletion + 150 |
| 5.3a | Integration tests whose subject was captured: keep their behaviour assertions and read work only from `Db::metrics()`. | 450 |
| 5.3b | Graph and application tests: run unchanged against the facade. | none |
| 5.3c | Rename files that carry lane prefixes (`g6au_`, `retained_`) by content. | rename |
| 5.4 | Checks: graph goldens match, or each difference is in the ledger as representation-only or intended. The wheel builds with `--locked`. The Python unit suite passes. The 2 graph-entry probes pass. `native/parser` is unchanged. | none |

### Phase 6: retire the oracle

| Step | Goal |
|---|---|
| 6.1 | A reviewer confirms the `Captured` cases against rule ids, which moves them to `Reviewed`. A case that cannot be tied to a rule is listed as a gap, not deleted. |
| 6.2 | When no ledger entry is open, delete `native/oracle` and its workspace entry. The cases remain. |

If step 6.1 cannot finish because cases need rulings, the oracle stays, and the open rulings are reported to the owner.

## 5. Fallback if the gate fails

A deep repair of `c9255ad` in place. It reuses Phases 0 to 2 and needs its own reviewed plan. The outline:

1. Delete the residue in S13 (about 4,000 lines), with the corpus as the safety net.
2. Introduce `FaultKind` and typed outcomes, and remove code-string control flow.
3. Replace the cause mechanisms with the step 1.2 module, behind one classifier. If step 1.2 is the reason the gate failed, this item is replaced by a repair of the existing mechanisms.
4. Replace the binder supply protocol with one driver, closing W1 and W2.
5. Type the keys, and move depth and lifetimes into the runtime.
6. Merge the two evaluators. This is the last and largest step, and the reason this route is the fallback.

The expected size is 20,000 to 23,000 lines.

## 6. Risks

- **The cause model may not reproduce a recorded outcome, or may not stay linear.** Step 1.2 tests this with executable chains, before any engine code.
- **Defects shared with the oracle are invisible to the differential.** Only the independent evidence in section 3.6 can catch them. Each phase exit reports its coverage by case status.
- **Ported logic can lose edge behaviour.** The captured corpus and the ledger are the net; anything the old tests never ran is not covered.
- **Unsupported exits are load-bearing.** Some are caught as "defer". Step 1.4 must classify them before Phase 4.
- **The mandatory-sibling rule evaluates more than the old engine did,** whenever the earlier failure was soft. Outcomes are unchanged by the reporting rule, but such evaluation can now reach a limit or a cycle that the old engine never reached. Step 4.18 checks this against the limit cases.
- **Graph golden bytes.** Node ids are content hashes, but collision suffixes follow insertion order. Step 5.4 classifies each difference.
- **Frozen oracle on live crates.** The oracle depends on `garns_syntax` and `garns_values`. Both are reference-only for this plan, so they do not change underneath it.
- **Follow-up, not in scope.** `tools/template_*.py` name a Rust example that step 5.2 deletes. Their docstrings become stale, and their removal needs a separate decision.

## 7. Working rules

- One implementer; at most two reviewers per gate.
- A replacement lands in the change that deletes what it replaces. No switch in product code chooses between engines.
- Commit at the end of each step on `resolver-redesign`. Push only when the owner asks, and only through gwz. No merge and no tag is part of this plan.
- A phase is closed by what newly passes in the runner, recorded as one ledger line.
