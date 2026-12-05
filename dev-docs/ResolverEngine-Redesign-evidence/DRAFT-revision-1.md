# Resolver engine redesign: failures, design and plan (DRAFT)

Status: draft, 15 November 2026. The owner has accepted the default directions
in section 2.9 and set the size stop rule at 100% over (section 3.5). The plan
has not been independently reviewed and no phase is authorised to start. No code
has been written for it.

Evidence base: the code base review of 14 November
([codebase-review-2026-11-14/README.md](codebase-review-2026-11-14/README.md),
with file and line evidence in
[Findings.md](codebase-review-2026-11-14/Findings.md)). All line references below
are to the lane commit `c9255ad` (`garns-wz-resolver-unification/garns`, branch
`codex/resolver-unification`), paths relative to `native/resolver/src/templates/`
unless stated.

## 0. Scope

**Deliverables**

- A redesigned resolver engine for the template, variadic and concept core: the
  part that today lives in `native/resolver/src/templates/**` plus `packs.rs`,
  `intern.rs` and `stack.rs` (31,648 lines at `c9255ad`).
- A neutral test corpus and runner that the old and the new engine both sit
  behind.

**May change**

- `native/resolver` (the engine is replaced; `declarations/` is moved, not
  rewritten).
- New crates under `native/`.
- `native/resolver/tests`.

**Reference-only**

- The grammar, `native/syntax`, `native/parser`, external dependencies, the
  Python frontend and its tests, the examples and the application corpus.
- `native/values`: one optional entry point is proposed in decision DR-6 and
  needs separate authorisation.

**Out of scope**

- Graph format version 2, the native application checker, and the ordinary
  language beyond what `c9255ad` already resolves (inheritance, overrides,
  roles). They stay on the preservation branch.
- A full language reference. Section 3.6 defines the smaller rule index this
  plan needs.

**Default on language behaviour.** This plan changes the representation, not the
language. The decided rules (D-9 to D-29, the causal contract) stay in force
unless the owner rules otherwise in DR-1.

## 1. The failures, exactly

### 1.1 Wrong answers (reproduced)

Probe tests: `codebase-review-2026-11-14/evidence/gap_probable_defects.rs`.
At `c9255ad` and `079e9a1`: 26 tests, 10 pass, 16 fail.

| Id | Program shape | Expected | Actual | Mechanism | First seen |
|---|---|---|---|---|---|
| W1 | `module F[...Xs] { public alias R = Pair[Xs..., Integer] }`, query `F[Text].R`. Same for `F[]`, a leading written argument, and value formals. | `Pair[Text, Integer]` | `E_INTERNAL` "binder operand was not scheduled" | The written-argument cursor has two readers that advance differently. `source_binding.rs:227-246` (`next`) and the stub at `:711-713`; the test at `:737` can never be true for a written argument. | After `e6f7502` |
| W2 | `module Need[module M:Required.Surface]`, query `Need[Names.G].R` where `Names.G` is an alias of a conforming module. Also alias templates, signature and record constraints. | Same answer as the direct spelling `Need[Good].R` | `E_INTERNAL` "structural compatibility must be requested from the scheduler". The answer changes within one session once the direct spelling has been asked. | `compatible()` answers from the Session map `compatibility` and fails with this error when the entry is missing and the check is structural (`admission.rs:35-52`). Only the direct-spelling path asks the scheduler to fill that map. | After `e6f7502` |
| W3 | Alias `Broken = Bag[As.Missing..., Bs.AlsoMissing...]` inside `Outer[...As].Inner[...Bs]`, probed from a `supports` guard where the caller supplies only one of `As`, `Bs`. | Hard `E_MEMBER`: the other failure is fixed for that caller | The fallback is selected silently. The answer flips with the order of the two arguments in the alias body. | `zip_failures/required.rs:11-18` retains nothing when both failures are ordinary; the callers then keep only the first cause (`source_uses/application.rs:1066-1070`, `recovery.rs:102-106`, `source_binding.rs:1071-1082`, `scalar.rs:604-609`). | Present at `e6f7502` |

W3's expected outcome rests on the causal contract read with D-24 and D-25. The
owner confirms it in DR-7.

### 1.2 Structural failures (measured at `c9255ad`)

| Id | Failure | Evidence | Consequence |
|---|---|---|---|
| S1 | **A task is not a function of its key.** Results travel through shared mutable state. | Job and plan are keyed by application only; the first creator fixes `at`, `scope` and `depth` (`retained_selection.rs:385-403`). The `Formal` task returns `Stage(Ok(()))`; its real result is a mutation of `frames[index]` (`retained_selection/tasks.rs:299-377`). Expression and call tasks read `job.evaluations[owner]`, which the requester inserted (`tasks.rs:489`). 497 `host.borrow` sites. | Memoisation and order independence hold by convention. W2 is this failure in miniature. |
| S2 | **Two memo layers.** | `Runtime::new` per root query (`retained_selection.rs:435`). The real memo is about ten Session maps, checked and written by each task (`source_task.rs:110`, `:342`, `:493`; `completion.rs:12-51`). Selection publishes into seven maps. | Every task re-implements check, request, publish. |
| S3 | **Results are untyped per key.** | One `Operation` enum (14 variants, one wrapping a 12-variant `Source`) and one `Output` enum (11 variants). 30 `let Output::X = .. else` sites, 28 ending in `unreachable!()`; 85 `unreachable!(` in all. | A mismatch is a runtime panic, not a compile error. |
| S4 | **Soft versus hard failure is encoded three ways.** | Evidence sets where "closed" means hard (`zip_failures.rs:204-264`); `FailureCause::Ordinary(closed)` used as "hard" in 59 places; rejection decided by code string (`rules.rs:147-149`, 13 classifier functions taking a code, 29 call sites, 14 direct comparisons, 2 on message text). | Nothing in the types separates hard, rejected, unclassified and resource failure. |
| S5 | **No single place classifies a failure for its caller.** | The same sequence is hand-written at ten sites, each slightly different (`retained_candidate.rs:707-717`, `retained_support.rs:398-418`, `source_uses.rs:861-883`, `retained_value_eval.rs:96-146`, `source_binding.rs:838-849`, and five more). | Seven review rounds each found a site that dropped the cause. W3 is one more. |
| S6 | **The cause model is three unrelated mechanisms.** | OR as token sets; AND-of-OR as zip facts; AND as `Required` pairs filed under the `Zip` variant (`reference_uses.rs:16-19`, `zip_failures.rs:18-26`). The same sum type exists three times (`FailureCause`, `CheckCause`, `CachedCause`). Two dependence representations (`Evidence`, `Recipe`) with a converter and a hybrid join (`guard_proofs.rs:156-186`, `:472-496`). | The accepted zip design said "a general Boolean proof algebra is not adopted"; the code then grew one by accident. |
| S7 | **Caller identity leaks into shared work.** | Causal keys carry the caller's token (`source_uses.rs:54-57`), against the runtime's own rule (`execution.rs:3-5`). Caller-relative classification is steered by a mutable flag and an overloaded `Option` on a shared seed (`guard_projection.rs:32-44`). | Shared results need per-caller rebasing code: about 955 lines in three projection files. |
| S8 | **Two evaluators for one written reference.** | A plain route returning terms and a causal route returning uses, mutually recursive. 14 files (7,407 lines) handle both models. Scalar operators are walked by three evaluators; one (`scalar_task.rs`, 320 lines) is unreachable. | Every rule must be kept consistent in two walkers. |
| S9 | **Binding and admission are each implemented several times.** | Three positional/default/admit schedules; a 17-method supply protocol over side tables (`source_binding.rs`, 1,184 lines); admission split across four layers joined by a Session cache. | W1 and W2. Protocol errors surface to the user as `E_INTERNAL`. |
| S10 | **Depth is a hidden input to memoised results.** | First-requester table `source_depths` (`source_task.rs:252-255`); 45 functions carry a `depth` parameter; results are marked non-reusable after the fact by flags (`reusable` 95 sites, `execution_complete` 79, `contextual_failure` 38, `failure_at_callsite` 45). | Which request reports a limit depends on evaluation order. |
| S11 | **Cycle reporting has three routes.** | A closure in the driver (`retained_selection.rs:442-581`), pointer identity as map keys (`:444`, `:469`), and an identity token carried on the diagnostic. 58 pointer-cast keys in all. | Diagnostics are recognised by code and pointer, then rewritten. |
| S12 | **No internal boundaries.** | Session has 50 fields; 37 `impl Session` blocks; 70 files open with `use super::*`. `GuardProofs` has 23 fields accessed 260 times from 26 files. | Any module can write any table. |
| S13 | **Migration residue in production code.** | 1,796 lines of parity harness with no production caller; 826-line prototype; `RouteAudit` never written; 102 counter fields of which 11 are read by production; dead planner and eligibility code (about 900 lines); 186 identifiers named `retained`. | A reader cannot tell live mechanism from residue. |
| S14 | **Oversized units.** | 7 files over 1,000 lines; 45 functions over 120 lines, holding 27% of the engine; `tasks.rs::task` is 436 lines. | Review of one rule needs the whole file. |

### 1.3 Open gaps (not defects of structure)

- **15 exits return `E_SCHEDULER_UNSUPPORTED`** (`source_task.rs:205`, `:693`,
  `:872`, `:995`; `source_creation.rs:71`, `:81`, `:99`;
  `source_uses/application.rs:167`, `:381`, `:454`; `source_uses.rs:276`, `:793`;
  `scalar.rs:303`; `description.rs:162`; `source_signature.rs:72`). Nothing
  records which are language restrictions and which are unfinished work.
- **Requirement clauses are compared by token text** (`admission.rs:138`,
  `specializations.rs:225`). Whether that is the language rule is undecided.
- **One named-concept boundary difference and 20 concept cases have no ruling.**

### 1.4 Evidence failures

- **Variadic expectations are mostly self-generated.** Since `6d820a6` the
  variadic tests compare against graph JSON snapshots that the implementation
  can rewrite. The 140 hand-written rows pass, but only 2 expect an error.
- **Tests pin internals.** 349 counter reads in 35 test files and 172 route-audit
  references. Of 58 test files, 7 touch no internal at all.
- **No second implementation.** The Python frontend rejects every pack form.

## 2. Design

### 2.1 Principles

1. A query's key is its whole input; its result type is fixed by its key type.
2. One memo, owned by the runtime, for the life of the session.
3. Shared results never mention a caller.
4. A failure is one typed value. Whether it rejects a candidate is decided in
   one function, at the boundary that owns the candidate.
5. One evaluator, one binder, one admission path.
6. Dependencies point one way, and the compiler enforces it.

### 2.2 Crates

| Crate | Contents | Source | Ceiling |
|---|---|---|---|
| `garns_decl` | Declarations model, collect, link | `native/resolver/src/declarations` moved unchanged | as today |
| `garns_kernel` | Interner, stack guard, pack store, persistent sets, query runtime, terms and environments, canonical identity, matcher, binder schedule, cause algebra | Lifted from `c9255ad` (section 2.8) | 6,000 |
| `garns_engine` | Queries, outcomes, the single evaluator, selection, diagnostics rendering | New, porting logic by reading | 13,000 |
| `garns_resolver` | Product crate: facade, application roots, version 1 graph publisher | Existing; `templates/` deleted at cutover | shrinks |
| `garns_resolver_oracle` | `c9255ad` engine, frozen, test-only | Copy | never edited |

Ceilings count lines the way the 31,648 figure does (in-file tests included).
Direction: `syntax` ← `values` ← `decl` ← `kernel` ← `engine` ← `resolver`. No
product crate depends on the oracle.

### 2.3 Query contract

Built on the existing runtime (`execution.rs`, 565 lines, kept).

```rust
pub trait Query: Copy + Eq + Hash + Into<AnyKey> + 'static {
    type Outcome: 'static;                  // fixed by the key type; immutable once published
    const COST: u32 = 0;                    // depth charged by the runtime on the request edge
    fn run<'r>(self, cx: Cx<'r>) -> LocalFuture<'r, Volatile<Self::Outcome>>;
    fn on_cycle(self, db: &Db, members: &[AnyKey]) -> Self::Outcome;   // one rule per family
}

pub type Volatile<T> = Result<T, Abort>;    // Ok is memoised; Abort never is
pub enum Abort { Limit { kind: LimitKind, site: SiteId }, Internal(&'static str) }

impl<'r> Cx<'r> {
    pub fn db(&self) -> &'r Db;             // declarations and interners only
    pub async fn get<Q: Query>(&self, q: Q) -> Volatile<Rc<Q::Outcome>>;   // the only request path
    pub async fn all<Q: Query>(&self, qs: impl IntoIterator<Item = Q>) -> Volatile<Vec<Rc<Q::Outcome>>>;
}
```

- `Db` holds the linked declarations, the append-only interners and the runtime
  memo. It has no other tables. Engine modules are `Query` implementations and
  free functions; none adds a field to `Db`.
- The runtime gains three things: it lives for the session, it evicts aborted
  entries, and it charges `COST` per edge. This replaces `source_depths`, the 45
  `depth` parameters and the four reuse flags (S2, S10).
- A cycle is a property of the key graph, so `on_cycle` returns an ordinary
  memoised outcome. A limit is a property of the path from the root, so it is an
  `Abort` and is reported by the root (S10, S11).

### 2.4 Outcomes and faults

```rust
pub enum Outcome<T> {
    Known { value: T, dep: Dep },       // dep: which producer inputs the value depends on
    Pending(Obligations),               // semantic deferral; a completed outcome
    Failed(Failure),
}
pub struct Failure { fault: Fault, cause: Cause }      // canonical; no caller in it
pub struct Fault { kind: FaultKind, anchor: Anchor, detail: Detail }
pub enum Anchor { Site(SiteId), Requester }            // the consumer re-anchors
pub enum CandidateOutcome { Selected(Rc<BoundFrame>), Rejected(Failure), Hard(Fault) }
```

- `FaultKind` is an enum (48 codes today). `permits_rejection()` and
  `is_resource()` are methods on it. The code string exists only in the
  renderer. No code or message is compared anywhere (S4).
- A shared failure is neither soft nor hard. Only `Candidate` turns a `Failure`
  into `Rejected` or `Hard`, by calling `classify` (section 2.5). That is the one
  classifier (S5).

### 2.5 Cause algebra

This replaces `Evidence`, `Recipe`, `FailureCause`, `CheckCause`, `CachedCause`,
`ZipUse`, `ZipRecipe`, the token table and the three projection files (S6, S7).

**Definitions**

- An **atom** is an input of a producer: one of its formals, with an element
  range when the formal is a pack.
- A **dep** is a set of atoms: the value could differ only if one of them did.
  The empty dep means closed.
- A **cause** is a conjunction of conditions. It says what must change for the
  failure to go away.
  - `AnyOf(dep)`: one of these inputs must change. `AnyOf(∅)` can never be
    satisfied, so the failure is fixed.
  - `Zip(entries)`: each entry is a length and the dep of the pack that has it.

**Operations (all in one module, pure)**

| Operation | Meaning |
|---|---|
| `join(dep, dep)` | Union. A value built from two inputs depends on both. |
| `and(cause, cause)` | Both failures must go away. Used for mandatory siblings. |
| `project(x, args)` | At an application site, replace each callee atom by the dep of the argument written there, in the caller's atoms. Closed arguments vanish. |
| `classify(cause, owned)` | Soft if every condition can be satisfied by changing only owned atoms; otherwise hard. |

- `AnyOf(d)` is satisfiable when `d` meets `owned`.
- `Zip` is satisfiable when some length `L` exists such that every entry with
  another length has a dep that meets `owned`.

**The recorded hard cases under this model**

| Case | Cause | Result |
|---|---|---|
| Zip lengths As=1, Bs=1, Cs=2; caller owns only As | `Zip[(1,{As}), (1,{Bs}), (2,{Cs})]` | For L=1, Cs must change: not owned. For L=2, Bs must change: not owned. Hard. Matches the phase-two counterexample. |
| Same, caller owns Cs | same | L=1 works. Soft. |
| W3: `Bag[As.Missing..., Bs.AlsoMissing...]`, caller supplies As only | `AnyOf{As}` and `AnyOf{Bs}`; projected: `AnyOf{Xs}` and `AnyOf(∅)` | Hard `E_MEMBER`, in both argument orders. |
| Two dependent failures, caller supplies both | `AnyOf{Xs}` and `AnyOf{Xs}` | Soft. |

**Rules that go with it**

- After a failure in one mandatory operand, independent siblings are still
  evaluated and their causes are combined with `and`. Nothing is discarded.
- Causes and deps are hash-consed in the persistent set store that already
  exists (`recipe_sets.rs`, kept). Projection is memoised per cause and binding.
- A condition implied by another is dropped on construction.

**What is not yet shown.** That this model reproduces every recorded ownership
outcome, and that it stays linear on the growth cases. Step 1.2 proves or
refutes both before any engine code is written.

### 2.6 Query families

The final list is fixed in step 1.3. The intended shape:

| Family (key) | Outcome | Replaces |
|---|---|---|
| `Signature { family }` | signature | `Operation::Signature` |
| `Slot { formal, environment }` | `Outcome<Slot>` | `Operation::Slot` |
| `Reference { site, environment, mode }` | `Outcome<TermId>` | 12 `Source` variants and the causal duplicate |
| `Symbol { symbol, environment, mode }` | `Outcome<TermId>` | same |
| `Member { receiver, name }` | `Outcome<TermId>` | three member mechanisms |
| `Value { site, environment }` | `Outcome<Value>` | `Expression`, `Call`, three scalar walkers |
| `Compatible { actual, expected }` | `Outcome<()>` | the Session compatibility cache (W2) |
| `Bound { application, candidate }` | `Outcome<BoundFrame>` | `Formal`, the frames table, three binder schedules |
| `Check { application, candidate, index }` | check stage | `Replay`, `Guard` |
| `Candidate { application, candidate }` | `CandidateOutcome` | `Candidate` and ten classifier sites |
| `Selection { application }` | selection record | `Selection`, seven Session maps |
| `AliasBody { instance }` | `Outcome<TermId>` | alias producer and its cached cause |
| `Concept`, `Requirement`, `Creation` | typed | as today, typed |

- **One evaluator (S8).** Every reference returns `Outcome<TermId>` with its
  dep. The plain route is the case where the dep is empty.
- **One binder (S9, W1).** The resumable binder schedule is kept. One async
  driver feeds it from one cursor over the written arguments, and it is the only
  caller. `Bound` is its result; nothing mutates a frame after that.
- **One admission path (S9, W2).** `admit(cx, slot, argument)` requests
  `Compatible` like any other query.
- **Selection is its own complete result (S1, S2).** `published_application`
  becomes a read of the memo.

### 2.7 External surface (unchanged)

The product crate calls the engine through a small surface today. The new engine
implements the same one, so the graph publisher and the tests do not change:

`Session::new(core, max_depth)`, `resolve` / `resolve_scheduled(at, scope,
environment)`, `apply_scheduled`, `published_application`,
`published_application_environment`, `published_component`,
`declaration_environment`, `creation_sites`, and read access to terms,
environments, instances and packs.

### 2.8 What is carried from `c9255ad`

| As code | Lines | Change |
|---|---|---|
| `intern.rs`, `stack.rs`, `packs.rs` | 1,193 | none |
| `execution.rs`, `execution/graph.rs`, `execution/tests.rs` | 1,523 | session lifetime, abort eviction, edge cost |
| `recipe_sets.rs` | 242 | renamed |
| `semantic.rs` | 105 | follows the term type |
| `model.rs` (store, environments) | 1,038 | counters removed; names interned |
| `matching.rs` | 1,110 | evidence recorder detached; counters removed |
| `binding.rs`, `binder.rs` | 662 | test-only paths removed |

About 17,000 lines of engine logic are ported by reading, with the old engine as
oracle. The list is in the review (Findings, "engine-adjudication", set b).
About 10,000 to 13,000 lines are not carried: parity, prototype, the dead
planner, the driver and its side tables, the projection files, the duplicate
walkers.

### 2.9 Decisions for the owner

On 15 November the owner accepted the "default in this plan" direction for every
row below. They are recorded here as the working rulings; step 1.1 lists the
cases each one affects.

| Id | Decision | Default in this plan (accepted) |
|---|---|---|
| DR-1 | Failure rule: keep the causal per-caller rule, or adopt a positional rule with a definition-time check | Keep. Under the simpler rule, `dep` and `cause` become empty types and steps 1.2 and 3.5 shrink. |
| DR-2 | Atom granularity: whole formal, or pack element ranges | Element ranges, as today. Decided on the step 1.2 tables. |
| DR-3 | A limit is reported by the root for every requester, not by the first requester only | Accept; pinned limit diagnostics are reviewed in step 4.9. |
| DR-4 | The crate split and names in section 2.2 | As proposed. |
| DR-5 | Where the work lands: a new branch from `c9255ad` in the garns repository | Yes; name to be given. |
| DR-6 | Add a value-level operator entry point to `native/values`, or keep the 562-line shim | Keep the shim until authorised. |
| DR-7 | W3's expected outcome is a hard `E_MEMBER` | Yes. |
| DR-8 | Are diagnostic message text and position part of the contract | Code and position yes; text no. |
| DR-9 | The 15 unsupported exits: restriction or to implement | Classified one by one in step 1.4. |

## 3. Using the existing engine and tests as tests

### 3.1 The frozen oracle

The `c9255ad` engine is copied to `native/oracle` as `garns_resolver_oracle`. Its
source is never edited. It is green today (575 Rust tests). It is the behavioural
reference except where a case says otherwise.

### 3.2 One runner, two engines

```rust
pub trait Resolver { fn run(&mut self, program: &Program, query: &Query) -> Observed; }
pub enum Observed { Term(String), Error { code: String, line: u32, column: u32 } }
```

A case is a GARNS source, a list of queries, an expected `Observed` for each, a
rule id and a status. The runner executes every case in three orders
(declaration, reverse, one session per query), cold and warm. That makes order
independence a property of every case, not of special tests.

### 3.3 Where the cases come from

| Source | Count | Authority |
|---|---|---|
| Hand-written rows (`tests/data/templates/*.expected`) | 140 | Authoritative |
| Probe tests for W1, W2, W3 | 26 | Authoritative; 16 marked "oracle wrong" |
| Review counterexamples (`scheduler_review_regressions.rs`, zip masks, D-29) | counted in step 0.4 | Authoritative |
| Captured from the existing suite | every program the support-driven tests run | Oracle outcome, until reviewed |

**Capture.** 40 of the 58 test files (366 of 489 tests) drive the engine through
three functions in `tests/support/mod.rs` (`program`, `reference`, `resolve`). A
record mode in the oracle's copy of that file writes each source, query and
outcome to a case file. Running the old suite once yields the corpus without
hand-porting tests.

The other 18 files (123 tests) are handled by kind:

- graph tests (`resolved_graph*`, `application_graph`, `library_entry`,
  `template_goldens`): kept as they are and run against the facade at cutover;
- declaration, lookup, import and pack-store tests: move with `garns_decl` and
  the kernel;
- store-level matcher and binder tests (`templates.rs`, `substitution.rs`): the
  kernel parts move; the parts that pin the removed evidence model are dropped;
- prototype and parity tests: dropped with their subjects.

### 3.4 The differential and its ledger

The new engine runs every case. A difference from the oracle is filed in a
ledger as exactly one of:

- **oracle wrong**, with the rule id (W1, W2, W3 start the list);
- **intended change**, with the owner decision that allows it;
- **defect in the new engine**, which blocks the step.

A phase cannot close with an unclassified difference.

### 3.5 Cost and structure checks

- **Growth gates** read the runtime's public metrics (unique tasks, requests,
  polls) and the pack store's work counts, at 64 and 256 and one larger size.
  The 102 internal counters are not carried.
- **Structure lint**, run with the tests from the first commit. It rejects:
  comparison of a fault code or message, `unreachable!` on an outcome, a pointer
  cast used as a key, `use super::*` in engine modules, a file over 800 lines, a
  function over 120, and the words `retained`, `legacy`, `parity`, `v2`.
- **Budget check**: lines per crate against the ceilings in section 2.2, reported
  at every phase exit. The ceilings are targets. Work stops and reports only
  when a crate is more than 100% over its ceiling (owner ruling, 15 November).

### 3.6 Rule index

A table, not a language reference: rule id, one-sentence statement, source
document and section, and the cases that exercise it. Every case and every
ledger entry cites a rule id. Rules with no case are listed as gaps.

## 4. Plan

Phases are milestones. Each step is one goal; the line figure is a target, not a
limit. Steps marked ∥ can run in parallel with the others in their phase.

### Phase 0: baseline and harness

Outcome: the old engine is measurable through a neutral runner. No engine code.

| Step | Goal | Lines |
|---|---|---|
| 0.1 | Branch from `c9255ad`. Copy the engine to `native/oracle`; add the check that no product crate depends on it. | copy |
| 0.2 ∥ | Case format, runner and the oracle adapter. | 350 |
| 0.3 ∥ | Record mode in the oracle's test support; capture the corpus. | 250 |
| 0.4 ∥ | File the 140 rows, 26 probes and review counterexamples as authoritative cases. | 200 |
| 0.5 ∥ | Structure lint and budget check. | 250 |
| 0.6 ∥ | Baseline sheet: the counts in section 1.2, as the numbers to beat. | none |

Exit: the runner reproduces 100% of captured cases against the oracle; 140 of
140 rows; probes 10 of 26 with the 16 marked.

### Phase 1: design closure

Outcome: every open design question is answered on paper or by an executable
model, and the owner has reviewed it. This phase is the fix to the design.

| Step | Goal | Lines |
|---|---|---|
| 1.1 | For each accepted ruling DR-1 to DR-8, list the cases it affects, so the ruling can be revisited on evidence. | none |
| 1.2 | Cause algebra as a standalone kernel module with law tests and the ownership tables: 8 zip masks, the W3 shapes, D-29, the D-9 list, and growth at three sizes. | 450 |
| 1.3 ∥ | Query catalogue: final families, key fields, outcome types, cycle rule and cost for each; a mapping from every old `Operation` and `Source` variant. Type skeleton compiles. | 300 |
| 1.4 ∥ | Ledger of the 15 unsupported exits (DR-9). | none |
| 1.5 ∥ | Rule index for the template core, with gaps listed. | none |

Exit: step 1.2 reproduces every recorded ownership outcome, or the plan stops
and returns to DR-1. Owner review of this document as amended.

### Phase 2: kernel

Outcome: the kernel compiles and tests alone. No behaviour change.

| Step | Goal | Lines |
|---|---|---|
| 2.1 | Move `declarations/` to `garns_decl` (relocation only). | move |
| 2.2 ∥ | Interner, stack guard, pack store, persistent sets, with their tests. | move |
| 2.3 ∥ | Runtime: session lifetime, abort eviction, edge cost. | 250 |
| 2.4 ∥ | Terms, environments, canonical identity; counters removed. | 300 edited |
| 2.5 ∥ | Matcher, detached from the evidence model; carried tests pass. | 300 edited |
| 2.6 ∥ | Binder data and schedule; test-only paths removed. | 150 edited |

Exit: kernel within 6,000 lines; lint clean; carried tests pass (runtime 21,
packs 8, matcher and ordering cases).

### Phase 3: vertical slice (go or no-go)

Outcome: a thin engine resolves the cases that broke the old design. Time-boxed.

| Step | Goal | Lines |
|---|---|---|
| 3.1 | `Db`, `Query`, outcomes, faults, the runner adapter. | 450 |
| 3.2 | `Reference`, `Symbol`, `Member` for plain references. | 450 |
| 3.3 | The one binder driver and `admit` with `Compatible`. Closes W1 and W2. | 500 |
| 3.4 | `Bound`, `Check`, `Candidate`, `Selection` with `classify`. | 500 |
| 3.5 | `AliasBody` with canonical causes and projection. Closes W3 and the zip case. | 400 |
| 3.6 | Pack expansion and zip, the minimum for the slice cases. | 400 |
| 3.7 ∥ | Comparison probe: on a separate `c9255ad` branch, typed request wrappers and edge-charged depth in place, two days. | separate |

**Gate (owner rules).** Go if all of:

- the slice set passes in all orders, cold and warm: the alias, expansion and
  default rows; the zip ownership programs; all 26 probes;
- at most 3,500 new engine lines;
- lint clean; no shared mutable state between queries;
- growth gates linear on the slice cases.

If not, the fallback in section 5 applies. Steps 0.x, 1.x and 2.x are used by
both routes.

### Phase 4: engine for the template core

Outcome: the new engine resolves everything the oracle resolves. One step per
rule group; each closes on its cases. All are ∥ once Phase 3 has passed, with
one owner per file set.

| Step | Rule group | Lines |
|---|---|---|
| 4.1 | Signatures, slots, value and type defaults | 450 |
| 4.2 | Specialization patterns, ranking, family patterns | 450 |
| 4.3 | `requires`, `supports`, `evaluate`; entry and fallback requirements | 500 |
| 4.4 | Value expressions and Boolean scheduling | 500 |
| 4.5 | Concepts | 450 |
| 4.6 | Packs: indexing, peeling, builtins, pack expressions | 500 |
| 4.7 | Nested probes, member support, member values | 450 |
| 4.8 | Creation, component identity, library roots | 400 |
| 4.9 | Cycles and limits (DR-3) | 300 |
| 4.10 | Diagnostic rendering: codes and positions | 300 |

Exit: 140 of 140 rows; 26 of 26 probes; every captured case agrees or is in the
ledger; growth gates pass; engine within 13,000 lines.

### Phase 5: cutover

Outcome: one engine in the product.

| Step | Goal | Lines |
|---|---|---|
| 5.1 | Facade implementing the surface in section 2.7. | 300 |
| 5.2 | Point the product crate at the facade and delete `templates/`, the prototype and the parity harness in the same change. | deletion |
| 5.3 | Keep the behaviour assertions of the old integration tests; move work-count assertions to the public metrics; name files by content. | per file |
| 5.4 | Version 1 graph goldens match, or each difference is in the ledger. Python wheel builds; the Python unit suite passes. | none |

### Phase 6: retire the oracle

When every captured case has a reviewed expectation and the ledger has no open
entry, delete `native/oracle`. The cases remain.

## 5. Fallback if the gate fails

Deep repair of `c9255ad` in place, reusing Phases 0 to 2:

1. Delete the residue in S13 (about 4,000 lines), with the corpus as the net.
2. Introduce `FaultKind` and typed outcomes; remove code-string control flow.
3. Replace the cause mechanisms with the step 1.2 module behind one classifier.
4. Replace the binder supply protocol with the one driver (closes W1, W2).
5. Type the keys and move depth into the runtime.

Expected size 20,000 to 23,000 lines. The two evaluators are the last and
largest step, and the reason this is the fallback.

## 6. Risks

- **The cause algebra may not reproduce a recorded outcome, or may not stay
  linear.** Step 1.2 exists to find that out first.
- **Ported logic can lose edge behaviour.** The captured corpus and the ledger
  are the net; anything the old tests never ran is not covered.
- **Unsupported exits are load-bearing.** Some are caught as "defer". Step 1.4
  must classify them before Phase 4.
- **Size figures are estimates.** No route has been measured. The Phase 3 gate
  and the per-phase budget report replace the estimates with numbers. The stop
  rule is loose (100% over), so the report, not the stop, is what shows drift.
- **Limit diagnostics change** (DR-3).
- **Graph goldens are byte comparisons.** They may differ for reasons that are
  not semantic; step 5.4 classifies each.

## 7. Working rules

- One implementer per file set; at most two reviewers per gate.
- A replacement lands in the change that deletes what it replaces. No switches
  that choose between engines in product code.
- Nothing uncommitted overnight; nothing local-only.
- A phase is closed by what newly passes in the runner, recorded as one ledger
  line.
