# Other pinned cases cited against the draft's outcome and cause types (items a-j), verified at garns c9255ad by reading only

# Pinned cases (a)-(j) at c9255ad

Nothing was built or run. Every derivation below is by reading code and tests; where a step was not traced it is listed under "could not establish".

**Path conventions**

- `SNAP` = `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/review/snap-c9255ad`
- `T/` = `SNAP/native/resolver/src/templates/`
- `tests/` = `SNAP/native/resolver/tests/`
- Documents: `git -C /Volumes/projects/limbo/garns-wz-resolver-unification/garns show c9255ad:dev-docs/<file>`

## 0. The model the code implements (needed by every item)

| Concept | What it is at c9255ad | Where |
|---|---|---|
| Atom | `Atom { path: u32, facet: Facet }`; path is an interned `InputPath` | `T/recipe_sets.rs:16-20`; `T/guard_projection.rs:10-21` |
| Facets | Value, Kind, Type, Validity, Shape, Member; one evidence per facet on every argument use | `T/guard_proofs.rs:11-34`; `T/rules.rs:138-145` |
| Canonical cause | `Recipe` = Closed, Input(path, facet), Join, Set, Composed. A set of atoms; instantiation is a plain union | `T/guard_proofs.rs:45-54`, `:543-618` |
| Per-use evidence | Token sets (`Evidence::Closed / Token / Join`); "soft" = `contains(evidence, token)` | `T/uses.rs:894-930` |
| Rejectable codes | 17 codes; cycles, limits, E_INTERNAL, E_CONSTANT_UNSUPPORTED, E_SPECIALIZATION_AMBIGUOUS are absent | `T/rules.rs:12-30`, `:147-149` |
| Candidate boundary | Fresh token and seed per candidate. A facet of an input carries the candidate token only if the input's root formal is owned by the candidate's primary family (`permission_owner`). A marker for the atom is recorded either way | `T/retained_candidate.rs:349-364`; `T/guard_projection.rs:31-36`, `:159-179` |
| Producer frame (alias body, member body, concept body, requirement) | Fresh token and seed with `permission_owner: None`: every input of the instance carries the frame token | `T/retained_value_frames.rs:21-50`; `T/guard_projection.rs:51-62` |
| `supports` probe boundary | Fresh probe token that decorates the whole caller use environment; `context_seeds[probe] = caller seed` | `T/retained_selection/argument_task.rs:38-60`; `T/retained_selection/source_uses.rs:628-645` |
| Value result | `RetainedValue { value, ty, facets: [RecipeId; 6], failure, zip_failure, reusable, execution_complete, obligations }` plus per-frame `dependent: [bool; 6]` | `T/retained_values.rs:10-21`, `:58-63` |
| Typed formal read | Reading a `value` formal with a written constraint gives type facet = evidence of the constraint reference; untyped value formal gives type = its value evidence; non-value formal gives type closed; kind closed unless pack | `T/retained_selection/source_uses.rs:405-462` |
| Application use | Value facet = receiver value ∪ every supplied argument's value; member facet = receiver member ∪ selection choice; kind and type = receiver kind | `T/retained_selection/source_uses/application.rs:402-411`, `:514-523`, `:637-654` |

## (a) `tests/g6au_admission.rs`

### (a1) lines 62-87: `Holder[M]` into a Surface-constrained formal

Source (the loop at `:64` substitutes `{argument}` = `M` or `Holder[M]`):

```
module Required { public type T = Integer }
module Wrong { public type T = Text }
module Holder[module Unused] { public type T = Text }
module Need[module M:Required.Surface] {}
module Choose[module M] { public alias R = Integer }
specialize[module M] module Choose[M]
    requires supports(Need[{argument}]) { public alias R = Text }
module Test { public alias A = Choose[Wrong].R; public alias I = Integer }
```

Queries: `I` once, then `A` twice (`:76-78`).

| Argument | Pinned | Assertion |
|---|---|---|
| `M` | `A` equals `I` (Integer; specialization rejected, primary selected) | `:80` |
| `Holder[M]` | `A` is `Err`, code `E_CONSTRAINT` | `:82` |

Only the code is asserted; no line or column.

Derivation:

1. `Choose[Wrong]`: the specialization captures `M = Wrong`. Its guard is a support guard (`T/retained_eligibility.rs:28-55`; `T/retained_selection.rs:371-373`).
2. The probe gets a fresh token decorating the candidate's use environment (`argument_task.rs:38-60`), then binds `Need`'s arguments (`argument_task.rs:96-113`).
3. Admission of the argument to `module M:Required.Surface` is structural. On failure the cause is computed in the caller, on the argument use: `admission_failure_facet(code, admission_context(slot)).project(&value)` (`source_uses/application.rs:1103-1139`).
4. A Surface constraint gives `AdmissionContext::Structural` (`T/source_binding.rs:1065-1092`). Structural `E_CONSTRAINT` reads `Facet::Member` (`T/rules.rs:159-166`).
5. Argument `M`: the use is the candidate's projected input. Atom `(Root(M), Member)`. `M` is a formal of `Choose`, so the facet carries the candidate token, and the probe decoration adds the probe token. The probe classifies under its own token (`argument_task.rs:135-144`; `T/retained_support.rs:388-450`): soft, support False, candidate Rejected, primary selected.
6. Argument `Holder[M]`: the use is an application use. Its member facet is `receiver.member ∪ choice` (`application.rs:514-523`, `:644`). `Holder` is a closed family with no specializations, so both are closed. `M` appears only in the value facet (`application.rs:402-411`), which this admission does not read.
7. Cause closed, so `can_reject` is false: support Hard, candidate Hard (`retained_support.rs:413-444`), selection fails with that candidate's diagnostic (`T/retained_selection/completion.rs:352-365`).

Reported diagnostic: the admission failure's own `E_CONSTRAINT`. It is the only failure and it is hard at the first boundary that sees it.

### (a2) lines 113-127: value `N:Types.Small`

```
module Types { public intent Small:Integer requires $ <= 10 }
module Uses[value N:Types.Small] {}
module Choose[value N:Integer] { public alias R = Integer }
specialize[value N:Integer] module Choose[N]
    requires supports(Uses[N]) { public alias R = Text }
module Test { public alias A = Choose[5].R; public alias I = Integer }
```

Queries, twice: `A` is `Err` with code `E_CONSTRAINT` (`:123`); `I` succeeds (`:124`). Only the code is asserted.

Derivation:

1. The candidate captures `N = 5`; its own admission to `value N:Integer` passes.
2. In the guard, `N` is read as a `value` formal with written constraint `Integer`. Value facet = `(Root(N), Value)`, owned. Type facet = evidence of the reference `Integer` = closed (`source_uses.rs:405-431`, `:442-446`).
3. Admission of 5 to `value N:Types.Small` fails nominal membership with `E_CONSTRAINT`. The slot is value-only with a constraint, so the context is `AdmissionContext::Value` (`source_binding.rs:1074-1076`), which reads `Facet::Type` (`rules.rs:167-171`).
4. Cause = type evidence of the argument = closed. Hard at the probe, hard candidate, `E_CONSTRAINT`.

The owned value atom exists but is not the decisive property. The test comment (`:110-112`) says the same.

## (b) `tests/scheduler_aliases.rs:144-182`

```
module TypeKey {public alias Key=Integer}
module ValueKey {public alias Key="key"}
module Outer[module M] {
    public module Pick[value N:Integer] {public alias Result=0}
    specialize[value N:Integer] module Pick[N] requires evaluate(M.Key=="key") {public alias Result=1}
    public alias Result=Pick[1].Result
}
module Use[module M] {public alias Result=Text}
specialize[module M] module Use[M] requires supports(Outer[M].Result) {public alias Result=Integer}
module Test {public alias Direct=Outer[TypeKey].Result;public alias Probe=Use[TypeKey].Result;
    public alias Good=Use[ValueKey].Result;public alias I=Integer;public alias T=Text}
```

Orders `[Direct, Probe, Good]` and `[Good, Probe, Direct]`, each run twice in one session (`:157-161`).

| Query | Pinned | Assertion |
|---|---|---|
| `Direct` | `Err`, code `E_CONSTANT_RUNTIME` | `:171-175` |
| `Probe` | equals `T` (Text) | `:169` |
| `Good` | equals `I` (Integer) | `:164` |
| All | `assert_scheduler_roots` | `:179` |

No line or column is asserted.

### Inner boundary: `Pick`'s candidate, hard

1. The candidate seed has `permission_owner = Pick` (`retained_candidate.rs:355-359`).
2. The guard is not a support guard, so it is evaluated in the candidate's frame (`T/retained_selection/tasks.rs:264-298`).
3. `M` belongs to the enclosing `Outer`. Its path is `InputPath::Root(M)` (`guard_projection.rs:105-116`). Each facet gets a marker but not the candidate token, because the root is not owned by `Pick` (`guard_projection.rs:159-179`).
4. `M.Key` joins `M`'s member evidence into every facet of the result (`source_uses.rs:524-539`; `T/uses.rs:347-385`). The comparison fails with `E_CONSTANT_RUNTIME`.
5. `retained_value_from_use` records `dependent[0] = contains(proof, candidate token)` = false, and `facets[0]` = the proof abstracted over the seed's markers: a recipe naming `(Root(M), …)` (`T/retained_value_eval.rs:95-149`, `:276-305`).
6. `retained_candidate_from_value`: `rejected = permits_rejection(code) && value.dependent[0]` = false, so the stage is Hard (`T/retained_value_frames.rs:188-205`).

### What survives the hard classification

| Data | Where it is kept |
|---|---|
| The stage's `canonical_cause: Some(value.facets[0])`, set whether the stage rejected or went hard | `retained_value_frames.rs:237-251` |
| `RetainedCandidate.cause` = abstracted frame evidence joined with `canonical_cause` | `retained_candidate.rs:754-766`, `:815` |
| `RetainedCandidate.failure` (the diagnostic) and `outcome: Hard` | `retained_candidate.rs:804-819` |
| `RetainedSelection.failure_cause = Candidate(symbol)` | `completion.rs:352-365` |
| The record's diagnostic, with `caller_origin` | `T/retained_selection.rs:257-283` |
| `retained_failure_recipe(term)` = that candidate's `cause`, memoised in `retained_failure_proofs` | `T/retained_projection.rs:115-162` |

So a hard candidate keeps a canonical cause over (path, facet) atoms of the application's own input environment, including atoms the candidate did not own.

Three places do close the cause:

- a hard `supports` probe (`retained_support.rs:243-250`, `:426-433`; `T/retained_selection/call_task.rs:487-490`; `source_uses.rs:679-683`);
- a stage that failed as a framework error (`retained_selection.rs:212-225`);
- a failed slot (`retained_candidate.rs:494-502`).

### Outer consumers

- **`Direct`.** `Outer[TypeKey].Result` is a name alias, so it is transparent. Its producer evaluates `Pick[1].Result` in a frame of its own (`T/retained_selection/source_alias.rs:51-85`). The failed selection re-enters as `UseFailure { diagnostic, cause: Ordinary(evidence) }` through `retained_application_failure_use`, which instantiates the stored recipe in the consumer's context (`application.rs:471-491`; `retained_projection.rs:69-111`). The producer caches diagnostic and cause (`source_alias.rs:105-131`). At the root no boundary can reject: `E_CONSTANT_RUNTIME`.
- **`Probe`.**
  1. `supports(Outer[M].Result)` is not a support guard: `retained_call_spec` accepts one bracket step only (`T/retained_expression_plan.rs:356-390`). It plans as `ExpressionKind::Support` with `member: Some("Result")` (`retained_expression_plan.rs:301-314`, `:393-418`).
  2. `call_task` selects `Outer[TypeKey]`, then requests the member node `Member(name, probe = true)` (`call_task.rs:246-262`; `T/retained_selection/member_task.rs:252-259`).
  3. The member-probe node plans the alias right-hand side as a source-route probe (`tasks.rs:451-456`; `retained_expression_plan.rs:79-90`) in a frame over `Outer[TypeKey]`'s inputs with `permission_owner: None` (`retained_value_frames.rs:52-64`). `M` carries the frame token and the probe token there.
  4. `Pick[1]`'s selection is not re-run when already failed (`T/retained_selection/source_binding_task.rs:49-53`). The stored recipe is projected. It now contains the probe token, so the probe yields the value `false` with that evidence (`source_uses.rs:661-678`, `:687-707`).
  5. The member node stores `value = false`, `facets[0]` = recipe over `(Root(M of Outer), …)` (`member_task.rs:161-171`, `:174-188`).
  6. `member_task::call` composes each facet through the binding `Outer[M]` against `Use`'s candidate token (`member_task.rs:347-366`). `M` is `Use`'s own formal: `dependent[0] = true`.
  7. A `false` guard value rejects the candidate (`retained_value_frames.rs:207-209`). Primary selected: Text.
- **`Good`.** With `ValueKey` the comparison is true, `Pick`'s specialization is selected, the probe is true, `Use`'s specialization is selected: Integer.

In order `[Direct, Probe, Good]` the probe's answer is computed from the record stored by `Direct`. The hard inner record must therefore be memoisable with its cause.

## (c) Mandatory siblings: classification rule and reported-diagnostic rule

### The rules, exactly

**Rule C0, construction** (`T/zip_failures/required.rs:6-26`). `retain_required_failure(first, later)`:

- does nothing if `first.cause == later.cause`, or if both causes are `Ordinary`;
- otherwise sets `first.cause = Zip(Required[first, later])` and leaves `first.diagnostic` unchanged.

Nesting gives a left-leaning tree in authored order.

**Rule C0', sibling walk at formation sites.** Later siblings are examined only when the first failure is soft for the current context. A later sibling that is not soft for the current context is returned in place of the first, with its own diagnostic and cause. A later soft sibling is retained by C0. `soft` is `permits_rejection(code)` and `failure_can_reject(code, cause, token)` (`T/retained_selection/source_uses/scalar.rs:22-33`).

| Site | Where |
|---|---|
| Argument expansions | `application.rs:898-964` (`:956-960`) |
| Independent arguments | `source_binding.rs:1048-1060` |
| Index recovery | `source_uses/recovery.rs:76-107` |
| Failed index with a non-list receiver | `T/index_uses.rs:25-70` |
| Scalar operands (retains without a soft test) | `scalar.rs:524-534` |
| Description | `source_uses/description.rs:350` |
| Retained operator | `retained_value_eval.rs:468-497` |

**Rule C1, per-check classification** (`T/zip_failures.rs:204-288`). `failure_can_reject(code, cause, token)`:

1. False if `!permits_rejection(code)`, where `code` is the carrier's code (`:283-285`).
2. Otherwise true iff `contains(failure_evidence(cause, token), token)` (`:286-287`).

`failure_evidence`:

- `Ordinary(e)` gives `e` (`:219`).
- `Zip` holding a Required pair (`:223-236`): for each check in order, the result is closed if the check's own code is not rejectable (`:226-228`), or if the check's own evidence, computed recursively, does not contain the token (`:229-232`). Otherwise the result is the union of the checks' evidence. This is a conjunction: every retained check must be soft on its own.
- `Zip` holding length facts (`:237-262`):
  - `basis` = the token of the seed registered for `token` in `context_seeds`, else `token`;
  - a fact whose shape evidence contains `basis` is eligible;
  - among the others, two different lengths give closed (`:249-252`);
  - the result is the union of eligible evidence, plus `token` when `basis != token` (`:257-260`);
  - no eligible fact gives closed.

**Rule C2, diagnostic reported at an owning boundary** (`required.rs:138-162`). `failure_for_caller(error, token)`:

1. Walk the Required tree depth-first, `checks[0]` before `checks[1]` (`:152-153`).
2. The first leaf for which `failure_can_reject(leaf.code, leaf.cause, token)` is false supplies `error.diagnostic` (`:156-159`).
3. `error.cause` is not changed.
4. If every leaf can reject, the diagnostic stays the carrier's, which is the first failure's.

Callers: candidate (`retained_candidate.rs:707-709`); support probe (`retained_support.rs:396-401`); evaluation frame unless `zip_forwarding` (`retained_value_eval.rs:96-98`); source-route probe (`source_uses.rs:670-672`).

**Transport.** A Required carrier survives canonicalisation and projection check by check, each keeping its diagnostic:

- `CheckRecipe { diagnostic, cause }` (`zip_failures.rs:37-46`);
- `abstract_check` and `project_check` (`required.rs:28-72`);
- the alias cache `CachedCause::Zip` (`source_alias.rs:20-28`, `:105-123`, `:206-212`).

### (c1) `tests/scheduler_review_regressions.rs:206-257`

Source template (`:224-231`). `{args}` is a permutation of `parts = ["Items.Missing...", "Ys...", hard]` (`:222-223`):

```
module Empty {}
module Bag[...Items] {}
module Pair[module X, type Y] {}
module Holder[...Ys] {
public module Select[...Items] {public alias Result=Text}
specialize[...Items] module Select[Items...] requires supports(Bag[{args}]) {public alias Result=Integer}
public alias Result=Select[Empty].Result
}
module Test {public alias A={outer}.Result; public alias Good=Text}
```

- `hard` ∈ { `Pair[Items, Empty.Missing]...`, `Empty.Missing`, `Items.AlsoMissing...` } (`:208-212`).
- Six orders (`:213-220`).
- `outer` ∈ { `Holder`, `Holder[1]` } (`:221`).
- Queries, twice: `Good`, `A`, `Good` (`:233-251`).

| `hard` | Pinned for `A` | Assertion |
|---|---|---|
| `Items.AlsoMissing...` | equals `Good` (Text) | `:236-237` |
| the other two | `Err`, code `E_MEMBER` | `:240` |
| the other two | line = line of the first textual `Empty.Missing` (line 6, the `specialize` line) | `:241-245` |
| the other two | column within `[col, col + 13)` of that occurrence | `:246-249` |

Derivation:

- Boundary: `Select`'s candidate, which owns `Items` = `[Empty]`. `Ys` belongs to `Holder` and is not owned.
- `Items.Missing...` fails with `E_MEMBER` whose cause is the member facet of `Items` element 0: soft.
- `Empty.Missing` fails with `E_MEMBER` and a closed cause: hard.
- `Ys...` is a pending pack when `outer` is `Holder`. It is skipped as pending in the sibling pass (`application.rs:933-935`) and must not stop it.
- By C0', the closed `E_MEMBER` is returned as the failure: when it is met first, and when it is met as a later sibling of the soft one (`application.rs:956-959`).
- The support boundary then finds it hard (`retained_support.rs:388-450`), the candidate is Hard, and the selection reports that candidate's diagnostic.
- When both failures are owned (`Items.AlsoMissing...`), both causes are `Ordinary`. C0 keeps only the first; the result is soft either way: Rejected, primary, Text.

Reported diagnostic: the hard sibling's `E_MEMBER` at `Empty.Missing`, in all six orders. It is the first check the owning boundary cannot reject. The soft `E_MEMBER` at `Items.Missing` has a different column, and the test tells them apart by column.

### (c2) `:330-351`, `alias_zip_witness_must_survive_different_caller_input_ownership`

```
module Triple[value A:Integer,value B:Integer,value C:Integer] {}
module Bag[...Items] {}
module Outer[...As] {public module Inner[...Bs] {
public alias Broken[...Cs]=Bag[Triple[As, Bs, Cs]...]
}}
module Pick[...Xs] {public alias Result=Text}
specialize[...Xs] module Pick[Xs...] requires supports(Outer[Xs...].Inner[1].Broken[1,2]) {public alias Result=Integer}
module Test {public alias A=Pick[1].Result; public alias Good=Text}
```

Twice: `A` is `Err` with code `E_PACK_LENGTH_MISMATCH` (`:344-347`); `Good` succeeds (`:348`).

Derivation:

- `Broken`'s producer records the facts `[(1, shape As), (1, shape Bs), (2, shape Cs)]`, cached as a zip recipe (`zip_failures.rs:61-67`; `source_alias.rs:112-117`).
- Projected to `Pick`: `As ← Xs` is owned; `Bs ← [1]` and `Cs ← [1,2]` are written, so their shape is closed.
- C1 facts branch: fixed lengths 1 and 2 differ: closed. Hard.

### (c3) `:353-390`, `shared_zip_failure_keeps_fixed_contradictions_across_query_orders`

```
module Triple[value A:Integer,value B:Integer,value C:Integer] {}
module Bag[...Items] {}
module Outer[...As] {public module Inner[...Bs] {
public alias Broken[...Cs]=Bag[Triple[As,Bs,Cs]...]
public alias Wrap[...Cs]=Broken[Cs...]
}}
module PickA[...Xs] {public alias Result=Text}
specialize[...Xs] module PickA[Xs...] requires supports(Outer[Xs...].Inner[1].Wrap[1,2]) {public alias Result=Integer}
module PickB[...Xs] {public alias Result=Text}
specialize[...Xs] module PickB[Xs...] requires supports(Outer[1].Inner[Xs...].Wrap[1,2]) {public alias Result=Integer}
module PickC[...Xs] {public alias Result=Text}
specialize[...Xs] module PickC[Xs...] requires supports(Outer[1].Inner[1].Wrap[Xs...]) {public alias Result=Integer}
module Test {public alias A=PickA[1].Result; public alias B=PickB[1].Result; public alias C=PickC[1,2].Result; public alias Good=Text}
```

Orders `[A,B,C]` and `[C,B,A]`, twice.

| Query | Owned participant | Fixed lengths | Pinned |
|---|---|---|---|
| `A` | As | Bs = 1, Cs = 2 | `Err E_PACK_LENGTH_MISMATCH` (`:379`) |
| `B` | Bs | As = 1, Cs = 2 | `Err E_PACK_LENGTH_MISMATCH` (`:379`) |
| `C` | Cs | As = 1, Bs = 1 | equals `Good` (`:377`) |

Also: `source_alias_bodies` unchanged on the second pass (`:382-385`); `assert_scheduler_roots` (`:387`).

### (c4) `:449-488`, receiver `"1"`

Source (`:458-465`):

```
module Pair[value A:Integer,value B:Integer] {} module Bag[...Items] {}
module Outer[...As] {public alias Broken[...Cs]=Bag[Pair[As,Cs]...]}
module Carrier[value R] {public alias Bad[...Cs]=R[Outer[1].Broken[Cs...]]}
module Pick[{formals}] {public alias Result=Text}
specialize[{formals}] module Pick[{pattern}] requires supports(Carrier[{receiver}].Bad[Xs...]) {public alias Result=Integer}
module Test {public alias A=Pick[{supplied}].Result;public alias Good=Text}
```

| receiver | formals | pattern | supplied | Pinned for `A` |
|---|---|---|---|---|
| `1` | `...Xs` | `Xs...` | `2,3` | `Err`, code `E_CONSTANT_OPERAND_TYPE` (`:472-473`) |
| `[1]` | `...Xs` | `Xs...` | `2,3` | equals `Good` (`:475-476`) |
| `V` | `value V,...Xs` | `V,Xs...` | `1,2,3` | equals `Good` (`:475-476`) |

Orders `[A,Good]` and `[Good,A]`, twice. Also `:479-482` (`source_alias_bodies` stable) and `:484`. No line or column asserted.

Derivation for receiver `1`:

1. `Broken`'s producer fails with zip facts `[(1, shape As), (2, shape Cs)]`, code `E_PACK_LENGTH_MISMATCH`.
2. In `Bad`'s producer frame all of its inputs are owned, so the index failure is soft there. `index_failed_use` then checks the receiver. The constant `1` is not a list, so it builds `E_CONSTANT_OPERAND_TYPE` "indexing requires a list" with cause `receiver.type_evidence` (`index_uses.rs:42-53`).
3. That too is soft in `Bad`'s frame, so C0 retains the pair (`index_uses.rs:58-67`). The carrier is `Required[ E_PACK_LENGTH_MISMATCH (zip), E_CONSTANT_OPERAND_TYPE (type of R) ]`. Its diagnostic is still `E_PACK_LENGTH_MISMATCH`.
4. `R` is declared `value R` with no constraint, so the type facet of a read of `R` is `R`'s value evidence (`source_uses.rs:442-446`).
5. The alias caches the Required recipe (`source_alias.rs:105-123`). `Pick`'s guard is a source-route probe (three reference steps; `retained_expression_plan.rs:301-326`), which receives the projected carrier (`source_alias.rs:206-212`).
6. C2 at the probe (`source_uses.rs:670-672`):
   - check 0, the zip: `As` fixed at 1, `Cs ← Xs` owned: can reject;
   - check 1: `R ← 1`, a literal with closed evidence: cannot reject.
   The diagnostic becomes `E_CONSTANT_OPERAND_TYPE`.
7. C1: check 1's evidence lacks the token: closed. Hard (`source_uses.rs:673-684`). The candidate is Hard.

Receiver `V`: `R ← V`, captured and untyped, so its value evidence is owned. Both checks are soft: probe false, Rejected, Text. Receiver `[1]`: no receiver failure, the zip alone is soft: Text.

### (c5) `T/zip_failures/tests.rs:335-348`

- `error` = `{ E_PACK_LENGTH_MISMATCH, cause }`, where `cause` was asserted soft for `token` (`:319-326`).
- `fixed` = `{ E_MEMBER "fixed sibling", Ordinary(closed) }` (`:336-339`).
- After `retain_required_failure(&mut error, &fixed)` (`:340`):
  - `failure_can_reject("E_PACK_LENGTH_MISMATCH", error.cause, token)` is false (`:341-344`);
  - `failure_for_caller(error, token).diagnostic.code == "E_MEMBER"` (`:345-348`).

## (d) `tests/g6au_retained_concept_permissions.rs:140-169`

Source (`:146-149`), for `body` ∈ { `evaluate(B)`, `not evaluate(B)` }:

```
concept C[value B:Boolean] = {body}
module Parent[value B:Boolean] {public alias Result=Integer}
specialize[value K:Boolean] module Parent[K] requires evaluate(C[K]+1>0) {public alias Result=Text}
module Test {public alias Yes=Parent[true].Result; public alias No=Parent[false].Result}
```

Orders `[Yes,No]` and `[No,Yes]`, twice.

| Pinned | Assertion |
|---|---|
| every query is `Err`, code `E_CONSTANT_OPERAND_TYPE` | `:156-157` |
| `error.line == 3` | `:158` |
| work counters unchanged on the second pass | `:160-161` |
| `retained_concept_bodies == 2` | `:165` |

No column is asserted.

Derivation:

1. `C[K]` is evaluated. Its body runs once per argument value, so the value does depend on `K`.
2. `complete_retained_concept` closes four facets of any Boolean concept result: indices 1, 2, 4 and 5 (kind, type, shape, member), and sets `ty = BOOLEAN` (`completion.rs:284-291`). `Not` does the same (`T/retained_selection/value_task.rs:88-96`).
3. The value facet keeps `choice ∪ body` (`completion.rs:231-233`). Through the binding `C[K]` it instantiates to `K`'s value evidence, which is owned (`application.rs:561-564`; `retained_value_eval.rs:219-238`).
4. `C[K] + 1` is Boolean + Integer: `E_CONSTANT_OPERAND_TYPE`. The operator reads the operands' type facets (`scalar.rs:415-421`, `:485-492`). Both are closed, so the error is not dependent and its cause is closed.
5. `retained_candidate_from_value`: `dependent[0]` is false: Hard (`retained_value_frames.rs:196-205`).

Reported diagnostic: the operator's `E_CONSTANT_OPERAND_TYPE` on line 3.

An in-file test pins the same rule on the retained operator: permission follows the type facet (`retained_value_eval.rs:531-570`).

## (e) Exhaustion and selection failure

### Which failure a completed selection produces

`finish_retained_selection`, `completion.rs:331-504`, in this order:

| Condition | Result | `failure_cause` | Lines |
|---|---|---|---|
| Actual arguments dependent | Pending, no failure | - | `:341-344` |
| Entry requirement False or Failure | Requirement diagnostic; `E_TEMPLATE_REQUIREMENT` "family requirement is false for X" when False | `EntryRequirement` | `:345-351`, `:506-542` |
| Some candidate Hard (first in registration order) | That candidate's diagnostic | `Candidate(symbol)` | `:352-365` |
| Fallback requirement Failure | Its diagnostic | `PrimaryRequirement` | `:368-371` |
| Fallback False, no candidates registered | `E_TEMPLATE_REQUIREMENT` | `PrimaryRequirement` | `:373-381` |
| Fallback False, candidates registered (D-19) | `E_NO_SPECIALIZATION` "no matching implementation for X" | `ExhaustionPlusPrimary` | `:382-392` |
| No viable candidate and the primary is declaration-only | `E_NO_SPECIALIZATION` | `Exhaustion` | `:398-409` |
| No viable candidate, the primary has a body, fallback not false | Primary selected (not a failure) | - | `:417-421` |
| Ambiguity | `E_SPECIALIZATION_AMBIGUOUS` | stays `Closed` | `:422-441` |
| Duplicate public formal member | `E_DUPLICATE` | stays `Closed` | `:451-467` |

The exhaustion diagnostic is anchored at the demand site and stored with `caller_origin`, so each consumer re-anchors it at its own site (`retained_selection.rs:233-283`).

### Which cause it carries

`retained_failure_recipe`, `retained_projection.rs:115-162`:

| `failure_cause` | Recipe |
|---|---|
| `Closed` | closed |
| `EntryRequirement` | `entry.cause` |
| `PrimaryRequirement` | `fallback.cause` |
| `Candidate(symbol)` | that candidate's `cause` |
| `Exhaustion` | join (union) of every candidate's `cause` |
| `ExhaustionPlusPrimary` | the same, joined with `fallback.cause` |

A requirement's cause is `value.facets[0]` (`retained_value_frames.rs:175-185`). A rejected candidate's cause comes from pattern causes, the admission facet, replay evidence or the guard's `facets[0]` (`retained_candidate.rs:377-385`, `:574-580`, `:678-693`, `:754-766`).

### How an outer consumer classifies it

| Consumer | Rule | Where |
|---|---|---|
| Support guard `supports(F[args])` | Compose the recipe through the prepared binding. `dependent` = OR over atoms of "the caller's evidence for that atom contains the token". Atoms whose root is not a formal of the child (ambient, inherited lexically) also set `dependent = true`. Soft iff the code is rejectable and `dependent`. On False the composed cause is kept as `canonical_cause`; on Hard it is closed | `retained_support.rs:222-253`; `T/retained_support_composition.rs:357-400` (`:389`, `:393-397`), `:90-128` |
| Module call inside a retained expression | Same composition against the frame token | `call_task.rs:264-300` |
| Concept or member node of the failed application | Value failed with `facets = [recipe; 6]` | `completion.rs:54-73`; `member_task.rs:63-76` |
| Source-route application | `UseFailure { diagnostic, Ordinary(recipe instantiated in the caller's context) }` | `application.rs:471-491`; `retained_projection.rs:69-111` |

In every case classification is a disjunction over the union of atoms: one owned atom is enough. The exhaustion code `E_NO_SPECIALIZATION` is rejectable (`rules.rs:21`).

### Tests that pin an outer probe over an inner selection failure

1. `tests/retained_structural_paths.rs:91-111`, with `SUM` at `:41-43` (`module Sum[...Xs];` is declaration-only):

   ```
   module Sum[...Xs];
   specialize module Sum[] { public alias Result = 0 }
   specialize[value H:Integer, ...T] module Sum[H, T...] { public alias Result = H + Sum[T...].Result }
   module One[value K] { public alias Result = Text }
   specialize[value K] module One[K] requires supports(Sum[K]) { public alias Result = Integer }
   module Many[value K] { public alias Result = Text }
   specialize[value K] module Many[K] requires supports(Sum[K, 2, 3]) { public alias Result = Integer }
   module Written[value K] { public alias Result = Text }
   specialize[value K] module Written[K] requires supports(Sum["w", K]) { public alias Result = Integer }
   module Test { public alias I = Integer; public alias T = Text;
       public alias OneGood = One[2].Result; public alias OneBad = One["x"].Result;
       public alias ManyGood = Many[2].Result; public alias ManyBad = Many[true].Result;
       public alias WrittenBad = Written[1].Result }
   ```

   | Query | Pinned (`:104-110`, checked at `:252-277`) |
   |---|---|
   | `OneGood`, `ManyGood` | `I` |
   | `OneBad`, `ManyBad` | `T`: inner exhaustion, soft for the outer probe |
   | `WrittenBad` | `Err E_NO_SPECIALIZATION`: hard |

   For `WrittenBad` the union of the two rejection causes names only the written list's shape and its element 0 (`"w"`). Both are closed in the caller. `K`, at element 1, is read by no rejection.

   A second test runs the same table in both orders with a warm pass (`:307-330`).

2. `tests/retained_structural_paths.rs:187-203`. `Use[M] requires supports(Len[M])`: `Use[Tuple["x"]]` gives Text; `Use[Integer]` gives `E_ARGUMENT_KIND`.

3. `tests/scheduler_aliases.rs:144-182`: a hard inner candidate under an outer probe (item b).

4. `tests/g6au_retained_concept_permissions.rs:26-86`: a false entry requirement of concept `Need[value N:Integer=0] requires evaluate(N>0)`, consumed by `evaluate(Need[arg])` or `supports(Need[arg])`.

   | Consumer | Argument | Pinned |
   |---|---|---|
   | `supports` | captured `K` (query 4) | primary (soft) (`:64-65`) |
   | `supports` | local default `Z` (query 6) | primary (soft) (`:64-65`) |
   | `supports` | literal `0`, or omitted | `Err E_TEMPLATE_REQUIREMENT` |
   | `evaluate` | any of the four | `Err E_TEMPLATE_REQUIREMENT` |

   Hard cases: line `3 + 2*index`, column 69, or 87 for index 2 (`:68-70`).

5. Root level only, no probe: `tests/g6au_retained_requirements.rs:198-238` pins `E_NO_SPECIALIZATION` versus `E_TEMPLATE_REQUIREMENT` for the three exhaustion shapes, at lines 4 and 5.

## (f) The body barrier

### Documents

- Contract section 2: "Body barrier | A selected definition body (`Substitution::body`, `uses.rs:639-643`); it hides the caller's token, so failures inside are hard unless a new probe opens its own context" (`RustResolver-CausalContract.md:16`).
- Contract section 9, Boundaries: "member aliases pass evidence through; non-alias body barriers and no retry of a selected inner family remain (D-25)" (`RustResolver-CausalContract.md:308`).
- `ExpressionValues-DRAFT.md:251-285`: the table at `:260-268`. Row `:267` is "Selected non-alias definition body … Hard diagnostic, even when the body was reached from an outer candidate probe". Lines `:278-279`: dependence "does not propagate failure permission through the non-alias body barrier".
- Closure case 6, `ExpressionValues-DRAFT.md:305-308`: a selected nested non-alias body with a failing member lookup is hard; dependent argument formation before the body rejects the outer candidate; nested ambiguity is hard.
- D-25, `RustResolver-DecisionRequests.md:156` (request) and `:279` (disposition (a)): member aliases are transparent, and "Ordinary non-alias body barriers remain intact". The request text records that at c46fa30 "barriers open only for type, concept and field-type definitions".

### Is it enforced on the scheduler route at c9255ad?

Yes, but not through `Substitution::body`. `body()` (`T/uses.rs:970-974`) has no production caller. Its only uses are inside a `#[test]` function at `T/retained_candidate.rs:32` and in `tests/substitution.rs:136`.

The barrier is implemented by closing the cause at each consumer:

| Definition kind / site | What is closed | Where |
|---|---|---|
| Concept body failure | `value.facets = [closed; 6]` ("Selected body failures cross the hard concept-body boundary") | `completion.rs:231-238` |
| Entry requirement of the selected concept, when it fails or is false | facets closed | `completion.rs:182-199` |
| Concept consumed by an ordinary (non-`supports`) call | failure rebuilt with closed facets ("only supports introduces a new rejection permission") | `call_task.rs:115-117`, `:341-344` |
| Concept consumed under `supports` | only a selection (interface) failure is classifiable; a reached body failure is closed | `call_task.rs:314-340` |
| Concept failure consumed on the source route | `cause: Ordinary(closed)` | `application.rs:555-559` |
| `type` definition (Kind::Type, not a name alias) | target failure re-raised with a closed cause | `source_uses.rs:353-359`; `application.rs:618-621` |
| Declared type of a field | closed cause | `source_uses/description.rs:219-237` |
| Member alias body on the retained member node | facets closed on failure | `member_task.rs:161-170` |
| Member read `F[args].Name` or `Head.Name` by a non-probe consumer | `failed.facets = [closed; 6]` | `member_task.rs:307-310`, `:542-546` |
| Hard result of an inner `supports` probe | evidence and canonical cause closed | `retained_support.rs:243-250`, `:426-433`; `call_task.rs:487-490`; `source_uses.rs:679-683` |

What is not a barrier:

- Name aliases, member aliases and alias templates are transparent. One producer per (alias, environment) caches the diagnostic and cause, and each consumer projects them (`source_alias.rs:51-135`, `:199-228`; `source_uses.rs:353-355`; `application.rs:606-617`).
- A `supports(F[args].Name)` probe evaluates the member alias's right-hand side as a probe operand in the member's own frame (`tasks.rs:451-456`).
- A missing member under a member probe takes the selection choice as its cause, not the supplied values (`member_task.rs:101-124`).

The rule as the code implements it: a failure raised while evaluating the body of a selected concept, type or field type, or surfaced by an ordinary (non-`supports`) concept call or member read, reaches every consumer with a closed cause. A failure of the application's interface keeps its cause: argument formation, admission, entry or fallback requirement, candidate checks, exhaustion. A failure inside a name alias is projected.

### Tests

| Test | What it pins |
|---|---|
| `tests/g6au_retained_concepts.rs:263-305` | `concept Add[value N] = evaluate(N + 1 > 0)` consumed by `evaluate(Add[K])`, `supports(Add[K])` and `supports(Add[false])`. `Direct`, `Evaluated`, `Probed`, `Literal` are all `Err E_CONSTANT_OPERAND_TYPE` on line 1 (`:288-290`); `Good` equals Text; `retained_concept_bodies == 2` (`:299-302`). The concept-body barrier at source level |
| `tests/probe_sources.rs:590-609` | `public type Bad[module X] = X.Missing` under `supports(Definitions.Bad[M])` with `M` captured gives `E_MEMBER` (`:600`). The type-body barrier. The alias form `Bad[module X] = Known.Missing` is hard because its cause is closed. The third program (`:603-608`) gives `E_MEMBER` |
| `tests/scheduler_variadics.rs:621-633` with golden `tests/data/templates/inline_member_support_preserves_missing_member_and_body_failure_boundaries.resolved.garns.json` | Roots: `good` → Integer; `missing` → Text (dependent failure in a member alias is soft); `independent` failed with `E_MEMBER` "Missing has no member Key" at 1:158; `absent` failed with `E_MEMBER` "Empty has no member Result" at 1:607 |
| `tests/template_sources.rs:923-932` | A selected body error gives `E_NAME`, with no fallback to the primary (root level) |
| `tests/substitution.rs:118-160` | The `Substitution` API only, including the unused `body()` |

Source for the golden test (one line, `scheduler_variadics.rs:624`):

```
module Good {public alias Key=Integer} module Missing {} module Read[module M] {public alias Result=M.Key} module Hard[module M] {public alias Result=Missing.Key} module Empty[module M] {} module Pick[module M] {public alias Result=Text} specialize[module M] module Pick[M] requires supports(Read[M].Result) {public alias Result=Integer} module Broken[module M] {public alias Result=Text} specialize[module M] module Broken[M] requires supports(Hard[M].Result) {public alias Result=Integer} module Absent[module M] {public alias Result=Text} specialize[module M] module Absent[M] requires supports(Empty[M].Result) {public alias Result=Integer} module Test {public alias good=Pick[Good].Result; public alias missing=Pick[Missing].Result; public alias independent=Broken[Good].Result; public alias absent=Absent[Good].Result}
```

Column 158 is the `.Key` step of `Missing.Key` in `Hard`. Column 607 is the `.Result` step of `Empty[M].Result` in `Absent`'s guard.

## (g) Cycles

### Runtime API (`T/execution.rs`)

- `StallCause::Cycle(Rc<[K]>)` or `SchedulerInvariant` (`:26-33`). "Members are an unordered set of semantic keys; their storage order must not select a public diagnostic".
- `run_closed_selective(terminal: FnMut(&K, StallCause<K>) -> Option<V>)` (`:483-559`):
  - drain, then classify the live graph;
  - for each SCC, call `terminal` once per member; `Some(v)` publishes `v` for that key and `None` leaves it live;
  - if no member of an SCC is retired, return `Err(UnretiredStall::Cycle)` (`:542-544`);
  - loop until no live task remains.
- `run_closed` retires every key (`:478-481`).

### Which keys are cut (`retained_selection.rs:442-606`)

| Stalled SCC | Keys cut | Diagnostic |
|---|---|---|
| Contains at least one `Operation::Source` member | Every member key | One shared diagnostic from `source_task::cycle_error`. Code: `E_INSTANCE_CYCLE` if a Creation source is a member, else `E_CONCEPT_CYCLE` if any member application is a concept, else `E_ALIAS_CYCLE`. Message "cyclic source dependency". Anchored at the least Source member by (rank Apply 0 / Reference 1 / other 2, file, position). `retained_selection.rs:443-462`; `T/retained_selection/source_task.rs:913-963` |
| No Source member | Only `Operation::Guard(i)` of a support-guard candidate, and `Operation::Call(owner, expr, i)` whose plan is Concept, Support or Scalar. Every other operation returns `None` | `T/retained_selection/cycle_projection.rs:39-61`; `retained_selection.rs:497-517` |
| Nothing cut | Second pass retires everything with `E_INTERNAL` "retained selection cycle has no retiring call" | `retained_selection.rs:582-606` |

### Per-entry projection, for an SCC that contains a concept

`cycle_projection::prepare`, `cycle_projection.rs:92-201`.

Data it needs:

1. The SCC member keys (application and operation).
2. Per application, `job.call_targets: Operation → (target application, target is a concept)`. It is recorded at each request site: `T/retained_selection/support_task.rs:168-171`; `call_task.rs:185-187`; `member_task.rs:249-251`, `:525-527`. Declared at `retained_selection.rs:183`.
3. An authored order per edge: `(phase, candidate index, line, column, call index)`. Phase is Entry 0, Candidate(i) 1, Fallback 2, ConceptEntry 3, Concept 4, Member(n, false) 5, Member(n, true) 7 (`cycle_projection.rs:30`, `:62-80`).
4. The edge's source node and scope: the last bracket step of the call (`:71-80`).
5. The kind of each application's primary (`:107`, `:167-175`).

Algorithm:

1. Each application keeps one outgoing edge: the least-ordered call that targets another SCC application (`:115-137`).
2. Walk that functional graph from every application (`:143-155`).
3. Each application on the cycle gets a diagnostic (`:156-179`):
   - code `E_CONCEPT_CYCLE` "cyclic concept NAME" if its own primary is a concept, else `E_ALIAS_CYCLE` "cyclic specialization selection";
   - anchored at the edge of its predecessor on the cycle, which is the call that re-enters it.
4. An application on a path into the cycle inherits its edge target's diagnostic (`:184-187`).
5. The result is stored per application in `plan.cycle_projection` with an identity token (`:193-199`).

A cut key first reports a provisional diagnostic carrying the identity token (`retained_selection.rs:518-551`). Each application, when it completes, replaces any error carrying that token with its own projected diagnostic: `Plan::project_cycle` (`cycle_projection.rs:15-28`), applied at `retained_selection.rs:672-682`, `:729`, `:769` and `completion.rs:277-283`.

### Each member's outcome, and reuse

- A cut key completes with a failure whose cause is closed (`retained_selection.rs:129-167`, `:552-558`):
  - Guard: `RetainedStage { outcome: Hard, evidence: closed, canonical_cause: Some(closed), contextual_failure: contextual, execution_complete: false }` (`:565-577`);
  - Value: `RetainedValue::failed(closed, …)` with `reusable = !contextual` (`:559-564`).
- Cycle codes are not rejectable (`rules.rs:12-30`), so a cycle is hard under any probe.
- In an SCC with a concept, a projected record is not reusable:
  - `record.reusable = false; record.execution_complete = false` (`retained_selection.rs:675-677`);
  - `value.reusable = false` (`completion.rs:278-282`);
  - an aborted selection is reusable only if no projection applies (`retained_selection.rs:769`);
  - member values are stored only when reusable and complete (`member_task.rs:176-183`);
  - non-reusable records are dropped at the next job (`retained_selection.rs:331-355`).
  Each new root query re-runs the cycle and projects for its own entry.
- In a pure-module SCC (`prepare` returns `Some(false)`, `:112-114`) the code is `E_ALIAS_CYCLE` "cyclic retained selection dependency", anchored at the guard's support source, with `reusable = true`.
- Tasks outside the SCC resume normally and apply ordinary error handling (`execution.rs:473-477`).

### Pinned diagnostics (`tests/g6au_retained_concept_resources.rs`)

**Test `:91-150`, part 1.** Source `:93-99`:

```
concept C[value N:Integer] = supports(M[N])
module M[value N:Integer] {}
specialize[value K:Integer] module M[K] requires evaluate(C[K]) {}
concept Healthy[value N:Integer] = evaluate(N>0)
module Test {public alias Concept=C[1]; public alias Module=M[1]; public alias Good=Healthy[1]}
```

One session, orders `[Concept, Module]` and `[Module, Concept]`, twice (`:100-103`).

| Query | Pinned (code, line, column) (`:105-114`) | Anchor |
|---|---|---|
| `Concept` | `E_CONCEPT_CYCLE`, 3, 60 | `[` of `C[K]` on line 3 |
| `Module` | `E_ALIAS_CYCLE`, 1, 40 | `[` of `M[N]` on line 1 |

After each, `Good` is Boolean true (`:115-116`). Also `retained_runs > 0` and `retained_stall_passes > 0` (`:119-120`).

Derivation: edges C → M (1:40) and M → C (3:60). `C` is re-entered by M's edge and is a concept. `M` is re-entered by C's edge and is a module.

**Test `:91-150`, part 2.** Source `:132-140`, one program per `root`:

```
concept C[value N:Integer] = supports(M[N])
concept P[value N:Integer] = evaluate(C[N])
concept Q[value N:Integer] = evaluate(C[N])
module M[value N:Integer] {}
specialize[value K:Integer] module M[K] requires evaluate(Q[K]) {}
specialize[value K:Integer] module M[K] requires evaluate(P[K]) {}
module Test {public alias Bad={root}[1]; public alias Again={root}[1]; public alias Good=Integer}
```

Queries `Bad`, `Again`, `Bad`, each followed by `Good` (`:142-146`).

| root | Pinned (`:126-131`, asserted `:144`) |
|---|---|
| `C` | `E_CONCEPT_CYCLE`, 3, 40 |
| `P` | `E_CONCEPT_CYCLE`, 3, 40 |
| `M` | `E_ALIAS_CYCLE`, 1, 40 |
| `Q` | `E_CONCEPT_CYCLE`, 5, 60 |

Derivation: `M`'s first edge is candidate 0, so M → Q (5:60). Q → C (3:40). C → M (1:40). The cycle is C → M → Q → C. `P` → C is a prefix, so `P` inherits C's diagnostic.

**Test `:156-195`, a shared mixed cycle reached from an outside root.** Source `:164-173`, with guards `[evaluate(C[K]), supports(M[K])]` when `concept_first`, reversed otherwise:

```
concept C[value N:Integer] = supports(M[N])
module M[value N:Integer] {}
specialize[value K:Integer] module M[K] requires evaluate(C[K]) {}
module Root[value N:Integer] {public alias Result=Integer}
specialize[value K:Integer] module Root[K] requires {guards[0]} {public alias Result=Text}
specialize[value K:Integer] module Root[K] requires {guards[1]} {public alias Result=Text}
module Test {public alias Bad=Root[1].Result; public alias Again=Root[1].Result; public alias Good=Integer}
```

| `concept_first` | Pinned for `Bad`, `Again`, `Bad` (`:177-184`) |
|---|---|
| true | `E_CONCEPT_CYCLE`, 3, 60 |
| false | `E_ALIAS_CYCLE`, 1, 40 |

On the first query `retained_runs == 1` and `retained_stall_passes == 1` (`:185-188`).

`Root` is outside the SCC. Each of its candidates goes hard with the diagnostic of the application it called. The first hard candidate in registration order wins (`completion.rs:352`).

**Other pinned cycle tests in the same file.**

- `:46-86`: self and mutual concept cycles give `E_CONCEPT_CYCLE`; line 2 when mutual and the query is `Bad`, else line 1 (`:65-66`). Healthy queries stay usable, with no work on repeat (`:74-78`).
- `:198-228`: an earlier candidate's `E_NAME` is not masked by a later candidate's cycle; with the order reversed the result is `E_CONCEPT_CYCLE` (`:214-222`).

## (h) Limits and order dependence

### Depth-cost rule at c9255ad

| Where | What costs one |
|---|---|
| Source request whose requester is itself a Source task (`source_task.rs:227-251`) | `depth(child) = depth(parent) + 1` if (a) the child is `Source::Alias` or `Source::Creation`, or (b) the child's site differs from the parent's site and the child is `Source::Reference` or a causal `Form`, `Reference` or `Describe`. Otherwise `+ 0` ("Continuation adapters do not expand the language program") |
| Source request from a non-Source task (`source_task.rs:249-251`) | The `depth` argument the caller passed; for example `job.plan.depth` (`value_task.rs:38-41`; `tasks.rs:427`) |
| First requester fixes the value (`source_task.rs:252-255`) | `source_depths.entry(key).or_insert(depth)`; later requesters do not change it. The table is cleared per root run, and the root is 0 (`source_task.rs:115-116`, `:158-159`) |
| Child application job (support guard, call, member, formal member) | `plan.depth + 1`, charged only when a new job is created. Completed results and existing jobs are free. `support_task.rs:107-146`; `call_task.rs:153-169`; `member_task.rs:221-232`, `:506-515` |
| Source-route application job (`source_binding_task.rs:73`) | `depth + 1`, stored in the plan |
| Synchronous walks | `Store::frame(depth)` at each recursive step, for example `zip_failures.rs:83`, `:141`, `:179`; `uses.rs:912` |

The check (`source_task.rs:339-353`):

1. Consult the cross-run memo `source_results` first, and return it without charging (`:339-348`).
2. Otherwise `budget(depth, at, scope)` calls `Store::frame`, which fails with `E_ALIAS_LIMIT` when `depth >= max_depth` (`T/model.rs:1025-1037`; `T/resolve.rs:265-269`).
3. A limit increments `retained_context_limits` (`:350-352`).

`E_ALIAS_LIMIT` is renamed `E_CONCEPT_LIMIT` for concept applications (`call_task.rs:158-161`; `value_task.rs:44-51`; `argument_task.rs:126-134`).

Limit results are never memoised:

- `source_results` stores an `Err` only for Entry sources and never for limit or internal codes (`source_task.rs:477-498`);
- records and values hit by a limit are marked non-reusable (`retained_candidate.rs:216-225`; `completion.rs:352-354`; `retained_value_eval.rs:110-116`; `support_task.rs:116-146`).

### Pinned order-dependent outcome

`tests/g6au_nested_supports_resources.rs:218-240`, program `countdown()` at `:186-196`, `max_depth` 64:

```
module Loop[value N:Integer,value More:Boolean];
specialize[value K:Integer] module Loop[K,false] {}
specialize[value K:Integer] module Loop[K,true] requires supports(Loop[K-1,K>1]) {}
module Outer[value N:Integer] {
    public module Pending[value X:Integer];
    specialize[value K:Integer] module Pending[K] requires supports(Loop[N,true]) {}
    public alias Result = Pending[1]
}
module Test {public alias Deep=Loop[96,true]; public alias Shallow=Loop[48,true]; public alias Open=Outer.Result}
```

| Session | Step | Pinned | Line |
|---|---|---|---|
| 1 | `Deep` (cold) | `Err E_ALIAS_LIMIT` | `:223` |
| 1 | `Shallow` | Ok, not dependent | `:224-225` |
| 1 | `Shallow` again | same term, work counters unchanged | `:226-228` |
| 1 | `Deep` again | Ok, not dependent | `:229-230` |
| 1 | `Deep` once more | same term, work unchanged | `:231-233` |
| 2 | `Shallow`, then `Deep` | both Ok; `retained_stall_passes == 0` | `:235-239` |

The same query `Deep` has two outcomes at the same limit, depending on whether `Loop[48,true]` and its suffix were completed before. The test comment (`:218-219`): "A completed suffix may legitimately make Deep succeed."

Related pins:

- `tests/g6au_nested_supports_resources.rs:242-264`: unbounded distinct-instance recursion gives `E_ALIAS_LIMIT` on both rounds, at most 64 child requests per round, `retained_stall_passes == 0`, `retained_context_limits == 2`.
- `tests/scheduler_review_regressions.rs:5-30`: at limit 64, `A` is `E_ALIAS_LIMIT` in both orders.
- `tests/g6au_retained_concept_resources.rs:271-290`: `E_CONCEPT_LIMIT`, then a shallow query succeeds.

## (i) Effects

| Fact | Where |
|---|---|
| `Key { effects: bool, application, environment, operation }`; "Creation is an ordinary source effect, never a signature/probe effect" | `retained_selection.rs:105-112` |
| Root: `effects = !matches!(source, Registration \| Signature \| Alias)` | `source_task.rs:106-109` |
| `run_use` roots are `effects: false` | `source_task.rs:163-169` |
| Child source key: `key.effects && !(Alias \| Signature \| Registration \| PatternArguments \| Causal(Probe \| Describe))`. Once false it stays false for all descendants | `source_task.rs:188-200` |
| Every non-source child key is `effects: false` | `support_task.rs:174`; `call_task.rs:190`; `member_task.rs:254`, `:530`; `source_binding_task.rs:81`; `application.rs:544` |
| A `Source::Creation` request without effects fails with `E_SCHEDULER_UNSUPPORTED` "creation is unavailable in read-only source evaluation" | `source_task.rs:201-210` |
| Reading a symbol of `Kind::Instance` without effects fails with `E_SCHEDULER_UNSUPPORTED`, "including after another query warms the cache" | `source_uses.rs:269-279` |
| `effects` is part of the memo key and the depth key | `source_task.rs:25`, `:110`, `:254`, `:345`, `:493` |
| The only allocation site in the engine: `store.creation(parent, symbol)`, `store.instance(InstanceKey{…})`, `component_definitions.insert`. It runs after every validity check in that function | `T/retained_selection/source_creation.rs:168-183`; checks at `:61-167` |
| `creation_sites(creation)` is a read of the persistent parent chain; `creation()` interns `(parent, site)` | `model.rs:938-951` |
| Readers of `creation_sites` | `SNAP/native/resolver/src/resolved_graph/build/application.rs:54`, `:508` |

So a probe cannot make a creation visible: the allocation is reachable only through `Source::Creation`, which is refused unless the path from the root carried `effects = true`, and a probe, alias, signature, registration or description edge clears the bit for everything below it.

Tests (`tests/scheduler_components.rs`):

| Test | Pinned |
|---|---|
| `:130-141` `component_observation_in_guards_cannot_allocate_an_unselected_creation` | `supports(box)` in a guard gives `E_SCHEDULER_UNSUPPORTED` (`:136`); `instances == 0` (`:137`) |
| `:227-256` `signature_defaults_and_constraints_cannot_allocate_during_read_only_queries` | Probe `A` and alias `Alias` give `E_SCHEDULER_UNSUPPORTED` with the instance count unchanged, cold and after `Real` warmed the creation (`:239-251`) |
| `:64-87` | Invalid creation targets publish no instance (`:79-81`) |
| `:116-128` | Recursive owned creation gives `E_INSTANCE_CYCLE`; `instances == 1` |
| `:6-24` | Two sites give two distinct `Term::Component` terms; a repeat allocates nothing (`:13-19`) |

## (j) Pending

### Representation as a Term

- `Term` (`model.rs:75-168`) has no single pending constructor. The dependent forms are:
  - `Variable`, `FamilyVariable`;
  - `Member { receiver, name }`;
  - `DependentPack(SymbolId)`;
  - `PendingApplication { family, segments: Vec<Segment> }`;
  - `PendingReference { syntax, steps, template }`;
  - `PendingExpansion { syntax, environment }`;
  - `PendingValue { syntax, environment }`;
  - `PendingIndex { receiver, index }`;
  - `PendingPackIndex { syntax, environment }`.
- `Segment` is `Known(PackId)` or `Pending(TermId)` (`T/binding.rs:89-92`).
- Dependence is a flag computed once at interning. The forms above are dependent. `Application`, `Pack`, `Sequence`, `FamilyView`, `Surface`, `Component`, `Alias` and `Declared` are dependent iff a part is (`model.rs:604-638`). It is read by `Store::contains_dependent` (`model.rs:677-679`). A second flag, `requires_replay`, is at `:639-666`.
- How a pending result becomes a Term:
  - a pending scalar: `defer_constant` makes `PendingValue { syntax, environment }` (`T/constants.rs:17-33`; `retained_value_eval.rs:249-257`);
  - an application with dependent arguments, or with a pending selection: `PendingApplication { family, segments: [Known(arguments)] }` (`application.rs:412-430`, `:493-513`);
  - a member of an unresolved receiver: `Member { receiver, name }` (`source_uses.rs:511-523`).
- Inside the engine, pending is a completed outcome and not a wait:
  - `RetainedValue { value: None, failure: None, obligations }` (`retained_values.rs:38-49`);
  - `RetainedOutcome::Pending` (`retained_candidate.rs:16-22`);
  - `SupportOutcome::Pending` (`retained_support.rs:14-20`);
  - `SelectionOutcome::Pending` (`completion.rs:341-344`, `:411-416`, `:447-449`).
  The runtime header states the same rule (`execution.rs:3-5`).

### How tests assert it

Tests contain 36 `contains_dependent` call sites, and 19 test files reference `contains_dependent` or a `Term::Pending*` variant (grep count over `tests/*.rs`).

Five representative assertions:

| # | Test | Program and query | Assertion |
|---|---|---|---|
| 1 | `tests/scheduler_pending.rs:6-35` | `Holder[...Ys]` with an inner guard `evaluate(pack_length[Ys...] > 1)`; query `Open = Holder.Result` | `assert!(s.store.contains_dependent(actual))` (`:27`). The bound forms give Integer or Text (`:28-29`) |
| 2 | `tests/template_sources.rs:704-715` | `module Open[...Xs] { public alias Result = Tuple[Box[Xs]...] }`; query `Open.Result` | `let Term::PendingApplication { segments, .. } = s.store.term(a)` and `matches!(segments.as_slice(), [Segment::Pending(_)])` (`:710-713`) |
| 3 | `tests/template_sources.rs:772-782` | `module Open[type X] { public alias Result = Only[X].Result }`; query `Open.Result` | `matches!(s.store.term(open), Term::Member { .. })` (`:777-778`) |
| 4 | `tests/template_sources.rs:587-601` | `public alias Empty = Args...[0]`; query `Index.Empty` with the pack unbound | `matches!(s.store.term(open), Term::PendingPackIndex { .. })` (`:598-599`) |
| 5 | `tests/scheduler_variadics.rs:542-584` | `module Test[value A:Integer,value B:Integer] {public alias E=A+1}`, resolved in two environments | `matches!(s.store.term(l), Term::PendingValue{environment,..} if *environment==left)`, the same for `right`, and `assert_ne!(l, r)` (`:575-581`) |

Further forms:

- `tests/variadic_closeout.rs:142-159`: `PendingApplication` with segments `Known(1), Pending, Known(1)` (`:153-159`).
- `tests/g6au_nested_supports_resources.rs:212-213`: `contains_dependent(open)` for `Outer.Result`.
- `tests/retained_structural_paths.rs:254`: the table value `"PENDING"` is checked with `contains_dependent`.
- An in-file test checks a candidate's retained obligation against a `Term::PendingValue`'s syntax (`retained_candidate.rs:43-94`).

## Could not establish
- Nothing was executed. Every derivation is by reading the code and tests at c9255ad. Each outcome labelled 'pinned' is asserted by a test at the cited line; the intermediate steps are my reading of the route.
- (a), (b), (c2)-(c4), (e), (f) concept and type tests: the tests assert only the diagnostic code (plus a line in some). I could not give a pinned line and column where none is asserted.
- (b) Which facet of M the E_CONSTANT_RUNTIME failure of `M.Key=="key"` names. M's Member evidence is joined into every facet of `M.Key` (source_uses.rs:524-539), so (Root(M), Member) is certainly in the cause. I did not trace the comparison operator's proof selection to say whether other facets of M are also in it.
- (c1) For outer = `Holder` (pending `Ys...`) the binder goes through `pending::bind` (application.rs:801-835). I read the shared sibling check but not the body of `pending::bind`.
- (c4) Which token is current inside the alias producers `Bad` and `Broken` when `index_failed_use` calls `failure_can_reject_current`. I inferred it is the producer frame's token from retained_value_eval.rs:55-64 and the `zip_forwarding` frame setup; I did not trace the enter/leave sequence on the source route.
- (e) Test 1: the exact diagnostic code with which `Sum[H, T...]` rejects a Text or Boolean head (pattern stage or captured admission). The outcomes are pinned; the rejecting stage and code were not traced.
- (e) Test 4: why the candidate's local default `Z` (query 6 at g6au_retained_concept_permissions.rs:35, :64) carries rejection permission although its default expression is the literal 0. The outcome is pinned; the mechanism was not traced.
- (e) The ambient-root rule: retained_support_composition.rs:393-397 sets `dependent = true` when a child cause contains a root that is not one of the child's formals, and a `supports` probe token decorates the whole caller environment (argument_task.rs:38-60). I found no test that isolates this for an ordinary (non-zip) failure whose only cause is an enclosing binding, so I cannot say which outcome is pinned for that shape. For zip facts the opposite holds and is pinned: ambient participants are not owned (zip_failures.rs:237-256; tests/scheduler_review_regressions.rs:259-302).
- (f) Whether a failure in a module's nested non-alias declarations other than concept, type and field type (for example a `create` in a selected module body) is closed for an outer probe. I found closing sites only for the kinds listed.
- (g) Whether the `Operation::Source` branch at retained_selection.rs:463-465 is reachable for a Cycle cause. `cycle_error` returns Some whenever an SCC has a Source member, which appears to pre-empt it.
- (g) For pure-module SCCs I read the code path (E_ALIAS_CYCLE, reusable) but did not derive the position pinned by tests such as g6au_nested_supports_resources.rs:160-184, which assert the code only.
- (h) The exact depth at which cold `Deep` fails, and which `Loop[n,true]` records are discarded after the failure. I established the rule and the pinned outcomes, not the arithmetic.

## Corrections to reviews
- Consistency P3-6 says the token table 'is what implements the barrier (uses.rs:939-970)' and that it 'did not establish whether the scheduler route at c9255ad enforces the barrier'. At c9255ad `Substitution::body` (T/uses.rs:970-974) has no production caller: its only uses are a #[test] function at T/retained_candidate.rs:32 and tests/substitution.rs:136. The barrier is enforced on the scheduler route by closing causes at consumer sites: completion.rs:182-199 and :231-238 (concept entry and body); call_task.rs:115-117 and :314-344; application.rs:555-559 and :618-621; source_uses.rs:353-359; description.rs:219-237; member_task.rs:161-170, :307-310, :542-546.
- Consistency P3-6 says 'The only test naming the rule is tests/substitution.rs:118-160'. Source-level tests pin the barrier on the scheduler route: tests/g6au_retained_concepts.rs:263-305 (concept body, hard through `evaluate` and `supports` callers, line 1); tests/probe_sources.rs:590-609 (`type Bad[module X] = X.Missing` under `supports` is E_MEMBER although X is the caller's captured M); tests/g6au_retained_concept_permissions.rs:26-86 (`evaluate(Need[K])` is hard, `supports(Need[K])` is soft).
- Consistency P2-3 asks for `owned` to be defined as 'the candidate's own actual inputs, excluding inherited lexical bindings and defaults'. That holds for a candidate's own checks (guard_projection.rs:31-36, :159-179; retained_candidate.rs:355-359) but not for every boundary. (1) A `supports` probe uses a fresh token that decorates the whole caller use environment (argument_task.rs:38-60; source_uses.rs:636-645), and ambient roots count as dependent when composing a child cause (retained_support_composition.rs:393-397). (2) Zip facts under a probe are tested against the enclosing seed's token, not the probe token (zip_failures.rs:237-260). (3) A candidate's own local default is pinned as carrying permission (tests/g6au_retained_concept_permissions.rs:35, :64, query 6); what stays hard is a literal argument and the callee's omitted default (queries 5 and 7).
- Consistency P2-3 describes scheduler_aliases.rs:144-182 as 'Use's candidate does own M, so the same failure rejects it'. More precisely, the failure is classified three times. It is hard at Pick's candidate, with the cause retained (retained_value_frames.rs:237-251; retained_candidate.rs:754-766). It is soft at a source-route probe inside the member-probe node of `Outer[TypeKey].Result`, whose frame owns all of Outer's inputs (tasks.rs:451-456; source_uses.rs:661-678), which turns it into the value `false` with a cause recipe. Use's candidate then rejects on a false guard value whose value facet composes to Use's own M (member_task.rs:347-366; retained_value_frames.rs:207-209). Use's candidate never classifies the E_CONSTANT_RUNTIME failure itself.
- Consistency P2-3's reading that a Hard result must keep its cause needs one qualifier from the code: not every hard result keeps it. A hard candidate from its own guard, admission, default or replay keeps its canonical cause. A hard result of a `supports` probe is closed for all outer consumers (retained_support.rs:243-250, :426-433; call_task.rs:487-490; source_uses.rs:679-683), as are framework stage errors (retained_selection.rs:212-225) and failed slots (retained_candidate.rs:494-502).
- Consistency P2-2 cites required.rs:138-162 for the reported diagnostic in scheduler_review_regressions.rs:207-257. In that test the hard sibling's diagnostic is selected earlier, at formation: `check_expansion_siblings` returns the later non-soft failure outright (application.rs:956-959). `failure_for_caller` decides the diagnostic only when the carrier reaches a boundary as a retained Required pair, as in the receiver-`1` test (:449-488) and zip_failures/tests.rs:335-348. Also, `failure_for_caller` replaces only the diagnostic; the carrier's cause is unchanged (required.rs:156-161).
- Consistency P2-1(a) derives g6au_admission.rs:113-127 with 'the admission failure has cause AnyOf{N} in Uses'. At c9255ad an admission or binding failure is never expressed in callee atoms. Its cause is computed in the caller, on the argument use, as the facet selected by code and admission context (application.rs:1103-1139; source_binding.rs:365-384, :1036-1046; rules.rs:159-177). Only selection, requirement, guard and body causes are stored in callee atoms and projected.
- Consistency P3-7 says 'only Guard, Call and source keys are cut (cycle_projection.rs:39-61; execution.rs:483-495)'. Two refinements. (1) When a stalled SCC contains any `Operation::Source` member, every member key of that SCC is cut, with one shared diagnostic from `source_task::cycle_error` (retained_selection.rs:443-462; source_task.rs:913-963). (2) In an SCC with no Source member, a Guard key is cut only when the candidate has a support guard (cycle_projection.rs:40-49); a plain `evaluate(...)` guard key is not cut, its inner Call key is.
- Consistency section 3 (residual risks) says 'a reference costs one only when its site differs from the parent's (source_task.rs:230-248)'. The rule has more cases. `Source::Alias` and `Source::Creation` always cost one whatever the site (source_task.rs:245-248). Causal `Form` and `Describe` requests count like references (:232-242). The rule applies only when the requester is a Source task; otherwise the caller-supplied depth is recorded (:249-251). The first requester fixes the value (:252-255). Child application jobs cost one only on creation (support_task.rs:107-146; call_task.rs:153-169; member_task.rs:221-232, :506-515; source_binding_task.rs:73).
- Line-range precision for citations in both reviews. `fixed_scalar_type_cannot_soften_an_intent_mismatch` is tests/g6au_admission.rs:113-127 with the assertion at :123. `concept_results_do_not_lend_input_type_permission_to_arithmetic` is tests/g6au_retained_concept_permissions.rs:143-169 (assertions :157-158, :165), where Safety P2-10 cites :140-166. `contextual_depth_failure_does_not_poison_a_shallow_suffix` is tests/g6au_nested_supports_resources.rs:220-240 and also contains a second session (:235-239) in which Shallow then Deep both succeed with zero stall passes, which Safety P2-4 does not mention.
