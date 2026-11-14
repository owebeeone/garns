# How dependence is derived at c9255ad (atom = input path x facet), the derivation rule per operation, a derivation for every D-9 program and every row of probe_sources.rs:329-360, and what "owned" means for a classifying candidate

## 0. Conventions and limits

- Everything below was established by reading the export at `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/review/snap-c9255ad/` (key files diffed equal to `git show c9255ad:`). Nothing was built or run. Pinned outcomes are the test assertions; derivations are by reading.
- Path prefixes: `T/` = `native/resolver/src/templates/`; `RS/` = `T/retained_selection/`; `SU/` = `RS/source_uses/`; `tests/` = `native/resolver/tests/`; `V/` = `native/values/src/`.
- Documents (all `git show c9255ad:dev-docs/<file>`): `CC` = `RustResolver-CausalContract.md`; `Cells` = `RustResolver-CausalContract-Cells.md`; `DR` = `RustResolver-DecisionRequests.md`; `Zip` = `Resolver-ZipFailure-Design.md`.
- Path notation: `X` = Root(X); `X.<Y>` = Binding(Root(X), Y); `Xs[i]` = Element(Root(Xs), i); `fam(X)` = Family(Root(X)); `arg_i(X)` = Argument(Root(X), i); `tgt(X)` = Target(Root(X)).
- Facet letters: V value, K kind, T type, Va validity, S shape, M member. An atom is written `(path, facet)`. `{}` means closed.

## 1. The model as implemented

### 1.1 Facet — `T/guard_proofs.rs:11-19`
```rust
pub(super) enum Facet { Value, Kind, Type, Validity, Shape, Member }
```
`Facet::project` maps each facet to one `ArgumentUse` field through one exhaustive match (`T/guard_proofs.rs:20-34`): Value→`evidence`, Kind→`kind_evidence`, Type→`type_evidence`, Validity→`validity_evidence`, Shape→`shape_evidence`, Member→`member_evidence`. `rules::ALL_FACETS` fixes the order value, kind, type, validity, shape, member (`T/rules.rs:138-145`).

### 1.2 Atom — `T/recipe_sets.rs:16-20`
```rust
pub(super) struct Atom { pub path: u32, pub facet: Facet }
```
`path` is an interned `InputPath` id. Set key = `(path << 3) | facet` (`T/recipe_sets.rs:22-34`). Sets are persistent tries (`T/recipe_sets.rs:36-47, 137-170`).

### 1.3 InputPath — `T/guard_projection.rs:10-21`
```rust
pub(super) enum InputPath {
    Root(SymbolId), Binding(u32, SymbolId), Element(u32, usize), Slice(u32, usize, usize),
    Argument(u32, usize), Family(u32), Target(u32), Reference(u32), Surface(u32),
}
```
| Variant | Denotes | Constructed at | Resolved in a caller at |
|---|---|---|---|
| `Root(sym)` | The binding of `sym` visible in the producer's own input environment. `sym` is normally a formal of the producer; it can also be a formal of an enclosing instance, because the lookup walks parent environments (`T/model.rs:895-909`). | `T/guard_projection.rs:108-112` (lookup through a projection environment with no parent path); `T/matching.rs:164` (i-th primary formal as a pattern root); `T/retained_support_composition.rs:377` | `T/guard_projection.rs:275-282` |
| `Binding(parent, sym)` | The binding of `sym` inside the instance environment of the module value at `parent` (a formal of that module's family, or a capture of its selected specialization). | `T/guard_projection.rs:108-109`; the projected argument gets that environment at `:129-132`; the environment comes from `projected_member_environment` `:181-215` (for an application: the selected body's environment) | `:283-294` |
| `Element(parent, i)` | Element `i` of the pack or list at `parent`. | `T/matching.rs:163`; `T/guard_pack_projection.rs:163-166`; an element of a slice is renumbered onto the base pack at `T/guard_proofs.rs:247-253` | `T/guard_projection.rs:295-313` |
| `Slice(parent, a, b)` | Sub-pack `[a, b)` of the pack at `parent` (a captured tail). | `T/matching.rs:586`; `T/guard_pack_projection.rs:124-127, 249-254`; nested slices flattened at `T/guard_proofs.rs:254-262` | `T/guard_projection.rs:314-344` |
| `Argument(parent, i)` | Actual argument `i` of the application term at `parent`. | `T/matching.rs:162` (from the application-vs-application match at `:474`) | `T/guard_projection.rs:345-348` via `argument_child_use` `:238-260` (it is the binding of the family's i-th formal in the application use's environment) |
| `Family(parent)` | The head family of the application at `parent`. | `T/matching.rs:467`; fallback step `T/guard_projection.rs:360` | `:349-361` |
| `Target(parent)` | The target of a transparent declared type at `parent`. | `T/matching.rs:423-430` (transparent arm); fallback step `T/guard_projection.rs:377` | `:363-378` |
| `Reference(parent)` | The reference of a non-transparent declared term at `parent`. | `T/matching.rs:427-428`; `T/guard_projection.rs:385` | `:380-415` |
| `Surface(parent)` | The module inside a `Term::Surface` at `parent`. | `T/matching.rs:326-328`; `T/guard_projection.rs:386` | `:380-415` |

### 1.4 The six facet fields of `ArgumentUse` — `T/uses.rs:41-59`
```rust
pub struct ArgumentUse {
    pub term: TermId, pub site: SiteId,
    pub evidence: EvidenceId,
    /// The source of the argument's category can be independent of its value.
    pub kind_evidence: EvidenceId,
    /// Evidence for the value's declared/result type, separate from its payload.
    pub type_evidence: EvidenceId,
    pub validity_evidence: EvidenceId,
    /// Which declaration/body supplies members, independently of instance inputs.
    pub member_evidence: EvidenceId,
    /// Evidence for a captured sequence's length, independently of its elements.
    pub shape_evidence: EvidenceId,
    pub environment: UseEnvironmentId, pub pack: Option<UsePackId>,
    pub family: Option<UseLink>, pub target: Option<UseLink>,
}
```
`Uses::argument(term, site, e)` sets all six to `e` (`T/uses.rs:226-243`). The three structural fields (`environment`, `pack`, `family`/`target`) are what `Binding`/`Argument`, `Element`/`Slice` and `Family`/`Target` paths walk.

### 1.5 Recipe — `T/guard_proofs.rs:45-54`
```rust
pub(super) enum Recipe { Closed, Input(u32, Facet), Join(RecipeId, RecipeId), Set(SetId), Composed(u32) }
```
`Composed` is a deferred projection through one application site (`Composition`, `T/guard_proofs.rs:58-68`).

Live evidence is a token DAG: `enum Evidence { Closed, Token(Token), Join(..) }` (`T/uses.rs:106-111`). The two forms convert as follows.
- **Seeding.** A frame has a `ProjectionSeed` (`T/guard_projection.rs:31-43`). The first read of a path makes six marker tokens, one per facet, recorded as `markers: Token -> (path, facet)` (`:119-157, 159-164`).
- **Abstraction** (evidence → recipe): a marker token becomes `Input(path, facet)`; a token in `recipe_markers` becomes its recipe; every other token (frame, candidate, probe) is dropped (`T/guard_proofs.rs:512-541`).
- **Instantiation** (recipe → evidence in a caller): `Input(path, facet)` becomes `facet.project(guard_projected_input(path, caller))` (`T/guard_proofs.rs:543-621`).

### 1.6 Three kinds of permission token
| Token | Created | Attached to | Tested |
|---|---|---|---|
| Frame token | `retained_evaluation_frame` (`T/retained_value_frames.rs:21-50`), `permission_owner = None`. Used for `requires all` / `requires` of a primary (`RS/tasks.rs:157-186`), alias bodies (`RS/source_alias.rs:66-75`), member/concept bodies (`T/retained_value_frames.rs:52-119`), source Booleans (`RS/value_task.rs:374-380`) | Every facet of every binding read in the frame, inherited ones included (`T/guard_projection.rs:166` `is_none_or`) | Sets the `dependent` bits of a `ValueUse` (`T/retained_value_eval.rs:276-288`) |
| Candidate token | `retained_candidate_start` (`T/retained_candidate.rs:349-364`), `permission_owner = Some(primary)` | A facet marker only when the path's root symbol is declared in a scope `Owned(primary)` (`T/guard_projection.rs:166-178`) | `retained_candidate_failure` (`T/retained_candidate.rs:700-726`); guard failure via `value.dependent[0]` (`T/retained_value_frames.rs:196-205`) |
| Probe token | One per `supports(...)`: `RS/argument_task.rs:38-66`; `RS/source_uses.rs:636-645` | Decorates the caller's whole use environment; every binding read through it gets the token in all six facets (`T/uses.rs:309-328, 347-388, 472-516`; `T/guard_projection.rs:93-116`). Closed text does not get it. | `retained_support_failure` → `can_reject` (`T/retained_support.rs:388-416`; `T/uses.rs:995-1011`); `scalar::soft` (`SU/scalar.rs:22-33`) |

Rejection also requires the code to be in `REJECTION_PERMISSION_CODES` (17 codes, `T/rules.rs:12-30, 147-149`).

## 2. Derivation rules by operation

Contract sentences that govern all rows:
- `CC:19` "Decisive failure | The one failure that justifies a candidate's rejection; earlier successful or unused operands are not part of it".
- `CC:305` "only the input property that decided the operation supplies dependence."
- `CC:260` a rejection entry records "the inputs, as input path and facet pairs, that the decision depended on".
- `Cells:16` "Only the actual at the input path whose property decided a candidate's rejection may supply the token".

Note: the contract's own code references are stale at c9255ad. `CC:15-17` cite `uses.rs:633-638`, `:639-643`; the functions are now `Substitution::interface` `T/uses.rs:957-962` and `body` `:970-974`. Files named in `CC:170-228` such as `guard_uses.rs`, `capture_patterns.rs`, `argument_uses.rs`, `pack_index_uses.rs` do not exist at c9255ad.

| # | Operation | Contract sentence | Failure: decisive (operand, facet) | Success: what the result's facets are | Code |
|---|---|---|---|---|---|
| R1 | Reference to a bound formal `F` | `CC:17` "Use evidence: The tokens an argument's property depends on, kept per use, never in semantic identity"; `Cells:50` "A declared type or signature is closed because the declaration, not the caller, fixes it" | none | V, M, S (and pack/family/target links) = those of `F`'s bound use. K = closed unless `F` is a pack. T = closed for non-value formals; for `value F:C` the Value evidence of the constraint reference `C`; for `value F` without a constraint `F`'s Value; for a pack `F`'s T. Va = T. | `RS/source_uses.rs:400-462` (type cause `:405-431`; result `:436-462`) |
| R1b | Reference to a written name or literal | `CC:116` (T-L085) "Errors in explicitly written arguments stay hard, never candidate rejection" | closed | all six closed | `RS/source_uses.rs:463-478`; `T/value_uses.rs:99-100` |
| R2 | Member access `R.Name` | `CC:308` "member aliases pass evidence through"; `CC:202` (T-C07) | Missing member, or not visible: `(R, M)` only | The member is evaluated with the receiver's use environment; then every facet of the result is joined with `(R, M)`. `R`'s V, K, T, S are not read. | `RS/source_uses.rs:481-540` (failure `:494-497, 507-510`; success `:524-539`) |
| R2b | `F[args].Name` inside a probe (retained member call) | same | Absent member: the selection choice recipe of `F[args]` (R12). A failure inside the member body: closed (body barrier). | value V = choice ∪ body value V | `RS/member_task.rs:101-124, 163-170` |
| R3 | Admission of an argument `A` to a formal, failure | `CC:305` "Signature admission reads Type; structural E_CONSTRAINT reads Member, while other constraints keep their own property (D-14, D-21)"; `DR:275` "Member evidence belongs to structural E_CONSTRAINT only, not every use of that code" | By code and slot: `E_ARGUMENT_KIND`, `E_FAMILY_ARGUMENT_KIND` → `(A, K)`; `E_FAMILY_SIGNATURE` → `(A, T)`, or `(A, M)` when reached through a structural contract; `E_CONSTANT_OPERAND_TYPE` → `(A, T)`; `E_CONSTRAINT` → `(A, T)` for a value-domain slot, `(A, M)` for a Surface / signature / record / value-type / context constraint, `(A, V)` otherwise | — | Table `T/rules.rs:56-62, 159-177`; context `T/source_binding.rs:1065-1092`; sites `SU/application.rs:1103-1140`, `T/source_binding.rs:365-384, 1036-1046`, `T/retained_candidate.rs:564-590` |
| R3b | Admission, success | — | — | Candidate frame cause gains `(A, K)` unless the slot is a pack, and `(A, T)` if the slot has a constraint. A probe's formation cause gains `(A, Va)`, `(A, K)` (non-pack) and the facet R3 gives for `E_CONSTRAINT`. | `T/retained_candidate.rs:592-604`; `T/retained_support.rs:143-174` |
| R3c | Arity | `CC:305` "Arity caused by a receiver signature, expanded length or nested argument is distinguished"; `CC:209` (T-C14) | `E_ARITY` → join of the Shape evidence of every expansion in the argument list; closed when no expansion is written | — | `T/rules.rs:76`; `T/source_binding.rs:425-436, 806-814, 890-902` |
| R4 | Default of a callee formal used | `CC:37` (T-L006); `DR:166` "a default failure from a captured input rejects, an independent default stays hard (D-9)" | The default expression is formed in the callee's binding so far; its failure carries its own cause | The formal is bound to the default's use exactly as to a supplied argument; closed default text gives six closed facets; a default reading an earlier parameter carries that parameter's argument facets. Composition rebases defaulted formals like supplied ones. | `T/source_binding.rs:647-674, 315-327, 385-397`; `SU/application.rs:1008-1018, 1050-1060`; `T/retained_support_composition.rs:373-391` |
| R4b | Default of a specialization's own formal | `CC:131` (T-L100) | Classified with the candidate token | Bound into the candidate's use environment; its Validity joins the candidate cause; its six facet recipes are retained for consumers | `RS/tasks.rs:328-366`; `T/retained_candidate.rs:515-560, 700-726, 767-781`; `T/retained_projection.rs:228-261` |
| R5 | Reference to an enclosing template's formal (inherited binding) | `T/guard_projection.rs:33-35` "Candidate rejection permission covers its actual inputs, not unrelated bindings inherited from an enclosing lexical instance. Recipe markers still retain those bindings so a shared result can be projected later."; `DR:279` (D-25) | as R1/R2 with path `Root(sym)` where `sym` is the enclosing family's formal | as R1. In a candidate frame the marker carries no candidate token. At an application site the atom is not a callee formal: it is looked up in the receiver's use environment (`Outer[..].Need[..]`), or kept unchanged as an "ambient" atom when the caller is itself inside that enclosing instance. | `T/guard_projection.rs:85-117, 159-179, 275-282`; `SU/application.rs:174-177`; `T/retained_projection.rs:69-111`; ambient: `T/retained_support_composition.rs:95-101, 393-397, 429-433, 450` |
| R6 | List literal `[e0, e1, ..]` | `CC:244` "Distinguish type from payload, length from element value" | A hard element failure is returned as is | V = join of element V read by the evaluator; T from element types (a closed-typed element fixes it); S = closed; elements kept per position as a pack view | `SU/scalar.rs:121-173`; `V/validity.rs:339-351, 393-419` |
| R7 | List index `L[i]` | `T/index_uses.rs:1-2` "Range failure uses length evidence, never unrelated element payloads"; `CC:207` (T-C12) | `E_INDEX_TYPE` → `(i, T)`; `E_CONSTANT_OPERAND_TYPE` → `(L, T)`; range `E_CONSTANT_INVALID_VALUE` → `(L, S)` and `(i, V)`; negative index → `(i, V)` only | selection = `(L, S)` ∪ `(i, V)`. With a per-position view: V = `(L[i], V)` ∪ selection; S = `(L[i], S)` ∪ selection; T = M = `(L, T)`; K closed; Va = `(L, Va)` ∪ `(i, Va)` ∪ `(L, T)` ∪ `(i, T)` ∪ selection. Without a view: V = `(L, V)` ∪ `(i, V)`. | `T/rules.rs:88-107, 184-197`; `T/index_uses.rs:73-153` |
| R8 | `pack_length[Xs...]` | `T/pack_builtin_uses.rs:2` "Length and range proofs use segment shapes, not unrelated element payloads"; `CC:66` (T-L035) | `E_ARITY` → shape | V = S = join of segment shapes; K, T, Va, M closed | `T/pack_builtin_uses.rs:31-34, 62-83` |
| R9 | Pack index `Xs...[i]`, `pack_element[i, Xs...]` | `CC:74` (T-L043) | Non-Integer index → `(i, K)` ∪ `(i, T)`; negative Integer → `(i, V)`; out of range → shape ∪ `(i, V)` | The selected element's own use, with all six facets joined with selection = `(i, V)` ∪ shape of the pack(s) up to the selected segment | `SU/indexed.rs:63-97, 92, 131`; `T/pack_builtin_uses.rs:38-54, 84-93` |
| R10 | Expansion `P[Xs]...`, `Xs...` | `T/uses.rs:53` doc comment (1.4) | A length mismatch is R11 | shape = join of `(X, S)` for every expanded pack `X`. Element `k` is formed with each pack name bound to its element-`k` use. A bare `Xs...` forwards the pack view. A pack formal receiving it: V = element evidence ∪ shape; K closed; Va = pack validity ∪ shape; S = shape; a written list has S closed. | `T/expansion_uses.rs:65-103`; `SU/application.rs:694-737`; `T/source_binding.rs:145-226` |
| R11 | Zip of two or more expansions | `Zip:33` "Recipes describe only the Shape facet; element values, element type evidence and caller token decorations cannot substitute for shape causes."; `CC:51` (T-L020) | `E_PACK_LENGTH_MISMATCH` carries one fact `(length, (X, S))` per pack. For a classifying token: packs whose shape evidence holds the token are eligible; the rest are fixed and must all have one length, else the cause is closed; otherwise the cause is the join of the eligible shapes. | — | `T/expansion_uses.rs:100-108`; `T/zip_failures.rs:61-67, 212-264` |
| R12 | Arithmetic and comparison | `T/uses.rs:48` "Evidence for the value's declared/result type, separate from its payload"; `CC:33` (T-L002) | Operand-type error `E_CONSTANT_OPERAND_TYPE` → the offending operand's T (both operands' T for a mismatch); never V. A value failure (for example division) → V of the operands read. A failing operand is passed through with its own cause. | V = join of V of the operands the evaluator visited. T = join of operand T for `+`; fixed (closed) for comparison, unary, and arithmetic other than `+`. Va = join of operand Va and T. K closed; M := T; S := V. | `T/retained_value_operator.rs:286-343`; `V/validity.rs:244-253, 285-338, 355-365, 384-392`; `SU/scalar.rs:376-559` |
| R13 | `evaluate(e)` | `tests/g6au_retained_concept_permissions.rs:26-28` "evaluate does not introduce a speculative rejection boundary" | The failure of `e`, unchanged; a failed concept application under `evaluate` is closed | The value and facets of `e` | `T/retained_expression_plan.rs:298-300`; `RS/call_task.rs:113-118, 341-344` |
| R14 | `supports(e)` | `CC:15` "Immediate context"; `CC:7` "Only an actual-argument-dependent failure in an allowed immediate context may reject a candidate" | A failure of `e` whose evidence does not hold the probe token, or whose code is not permitted, propagates with a closed cause | true: V = validity proof of `e` (source probe), or interface recipe ∪ formation recipe (application probe). false: V = the failure's cause. K, T, M, S closed; Va = V. | `RS/source_uses.rs:628-708`; `T/retained_support.rs:211-300, 388-450`; `RS/call_task.rs:427-496` |
| R15 | `a and b`, `a or b`, `a implies b` | `CC:19` (decisive failure); `CC:7` "Mandatory independent-sibling validation still applies after a dependent failure" | First failing or unknown operand is the result, with its own cause only. If that failure is dependent and permitted, the remaining operands are still evaluated and a later non-deferrable failure replaces it. | V = join of V of the decisive operands only: false conjunction → its first false operand; true disjunction → the operands of the first true conjunction; false disjunction → the false operand of each conjunction; implication with false antecedent → the antecedent's decisive operands. Va = join over every evaluated operand. Operands after a deciding false are not evaluated. | `RS/value_task.rs:102-129, 147-153, 207-333` (decisive `:247-252, 260-265, 276-297, 306-311`; validity `:312-317`) |
| R16 | `not a` | — | as `a` | Value negated; V, Va kept; K, T, S, M closed | `RS/value_task.rs:73-101` |
| R17 | Guard of a specialization: false value versus failure | `CC:7` "A closed-false guard is an ordinary candidate filter (D-20 ...)"; `DR:274` "A closed-false guard remains a silent filter." | Failure: Rejected only if the code is permitted and the Value evidence holds the candidate token, else Hard | false → Rejected, with no dependence test. Candidate cause gains the guard's V recipe. | `T/retained_value_frames.rs:188-252` (`:196-205`, `:209`, `:246`) |
| R18 | `requires all` / `requires` of a primary: false or failing | `DR:273` (D-19) | `requires all` false or failing → `E_TEMPLATE_REQUIREMENT` (or its failure) with cause = the entry requirement's V recipe. `requires` false with no specializations → `E_TEMPLATE_REQUIREMENT`, cause = that requirement's V recipe. `requires` false after all specializations reject → `E_NO_SPECIALIZATION`, cause = join of every candidate cause and the requirement's. A true `requires all` contributes nothing to a later failure. | — | `T/retained_value_frames.rs:121-186` (`:181`); `RS/completion.rs:345-393`; `T/retained_projection.rs:115-162` (`:121-122`); clause mapping `T/conditions.rs:23-27` |
| R19 | Selection of a specialization | `Cells:38` "The evidence for an outcome is the join of the decisive cause of every rejected candidate plus, for a winner, its capture paths; pattern-only ranking and a candidate rejected on a written closed input add none"; `CC:36` (T-L005) | Pattern mismatch keeps only the decisive pair(s): domain-restricted variable → `(p, K)`; family variable → `(p, K)`, signature mismatch `(p, T)`; repeated capture unequal → `(p1, V)`, `(p2, V)`; different atoms → `(p, K)` if categories differ else `(p, V)`; application category `(p, K)`, argument count `(fam(p), T)`; pack length / fixed prefix → `(p, S)` | Candidate cause = matching pairs ∪ admission (R3b) ∪ default Va ∪ replay (expected V ∪ actual-path V) ∪ guard V. Consumer sees choice = join of the causes of candidates not strictly dominated. For a module application: V = Va = S = receiver V ∪ every argument's V; K = T = receiver K; M = receiver M ∪ choice. Captures are bound to the caller uses at their capture paths. | `T/matching.rs:169-187, 285-295, 346-384, 464-506, 523-526, 556-560`; `T/retained_candidate.rs:377-385, 678-696, 754-766`; `RS/completion.rs:474-499`; `T/retained_projection.rs:172-271`; `SU/application.rs:402-411, 523, 637-654` |
| R20 | Alias transparency | `CC:308` "member aliases pass evidence through; non-alias body barriers and no retry of a selected inner family remain (D-25)"; `DR:279`; `CC:136` (T-L105) | Name alias: the body's failure and cause, re-expressed over the alias instance's inputs and projected into each consumer. `type` declaration: a body failure becomes closed. | Name alias: the body result's six facets, projected; an applied alias template result is also joined with receiver M ∪ choice. `type` declaration: V, S, M from the target; K, T closed (or receiver K when applied); Va closed. One producer per (alias, environment). | `RS/source_alias.rs:51-135, 137-231, 247-310, 312-401`; `SU/application.rs:566-636`; `RS/source_uses.rs:280-386` |
| R21 | Projection through an application site (composition) | `CC:282` "Records never contain a caller's token, `UseId` or positioned caller diagnostic." | — | Each atom rooted at a callee formal is replaced by that facet of the use bound to the formal (walking structural paths); the replacement evidence is abstracted over the caller's seed. Atoms rooted elsewhere pass through. | `T/retained_support_composition.rs:57-199, 357-478`; `T/guard_proofs.rs:375-393` |

## 3. The D-9 programs

### 3.1 Common frame (`tests/probe_sources.rs:216-308`)

Source, built at `:300-302`:
```
1: module Present {public type Key = Integer; public alias N = (1)} module Missing {}
2: <definition>
3: module Choose[module M] {} specialize[module M] module Choose[M] requires supports(<call>) {}
4: module Test {public alias A = Choose[Present]}
```
Query: `resolve(session, scope, "A")`, that is `Choose[Present]`. Pinned for all 20: `Err`, `code == "E_TEMPLATE_REQUIREMENT"` (`:305`), `line == 3` (`:306`). No column is asserted.

Facts used in every row:
- In `Choose[M]`'s guard, a reference to `M` has V, M, S = {marker(Root(M)), candidate token, probe token}; K, T, Va closed (R1). Written names and literals are closed (R1b).
- For 19 rows the guard is exactly `supports(Module[args])`, so it runs as a support guard (`T/retained_eligibility.rs:28-55`; `T/retained_selection.rs:371-373`; `RS/support_task.rs`). The child selection's failure recipe is composed through the site (`T/retained_support.rs:222-253`). If the composed evidence lacks the probe token the outcome is `SupportOutcome::Hard` and the candidate is Hard (`:413-444`); selection then fails with the child's diagnostic (`RS/completion.rs:352-365`). Row 13 runs as a source probe instead (see the row).
- In all 20 rows the cause that reaches `Choose[M]`'s candidate is `{}`. The candidate owns `(M, V)`, `(M, M)`, `(M, S)` but none of them is in the projected cause.
- `M` appears in the call text of 16 of the 20 programs; rows 1, 2, 3 and 11 do not mention `M`.

### 3.2 Table

| # | Lines | Definition (line 2) | Call | Failing or false operation (in which producer) | Atoms in that producer | What is written at those paths | Cause at Choose's candidate |
|---|---|---|---|---|---|---|---|
| 1 | 219-222 | `module Need[module X] requires supports(X.Key) {}` | `Need[Missing]` | `X.Key` member lookup fails (Need's `requires`) | `(X, M)` | `X` ← closed text `Missing` | `{}` |
| 2 | 223-226 | `alias Key[module X] = X.Key module Need[...Xs] requires supports(Key[Xs...]) {}` | `Need[Missing]` | `X.Key` in alias `Key`, reached from Need's `requires` | Key: `(X, M)`; Need: `(Xs[0], M)` | `Xs` ← written list; `Xs[0]` = `Missing` | `{}` |
| 3 | 227-230 | `module Need[module X = Missing] requires supports(X.Key) {}` | `Need[]` | `X.Key` member lookup fails | `(X, M)` | `X` ← Need's default, closed text `Missing` | `{}` |
| 4 | 231-234 | `module Container[module X, module Y] {public alias Key = Y.Key} module Need[module X] requires supports(X.Key) {}` | `Need[Container[M, Missing]]` | `Y.Key` in Container's alias `Key`, reached from Need's `requires` | Container: `(Y, M)`; Need: `(X.<Y>, M)` | `X.<Y>` ← closed text `Missing`. `M` is at `X.<X>` | `{}` |
| 5 | 235-238 | `module Container[module X, module Y] {public alias Key = Y.Key} module Need[module X] requires supports(X.Absent) {}` | `Need[Container[M, Missing]]` | `X.Absent` member lookup fails | `(X, M)` | `(X, M)` of `Container[M, Missing]` = `Container`'s M ∪ selection choice = closed | `{}` |
| 6 | 239-242 | `module Need[module X, value N:Integer] requires supports(X.Key) and evaluate(N > 0) {}` | `Need[M, -1]` | `N > 0` is false; `supports(X.Key)` is true and not decisive | `(N, V)` | `N` ← literal `-1` | `{}` |
| 7 | 243-246 | `module Types {public type View[type T, module Ignore] = T} module Need[type T] requires supports(T.Key) {}` | `Need[Types.View[Integer, M]]` | `T.Key` member lookup fails | `(T, M)` | `(T, M)` of `Types.View[Integer, M]` = receiver M ∪ choice = closed. `M` is bound to `Ignore`, never read | `{}` |
| 8 | 247-250 | `module Types[module Ignore] {public type View = Integer} module Need[type T] requires supports(T.Key) {}` | `Need[Types[M].View]` | `T.Key` member lookup fails | `(T, M)` | Member access keeps only `(Types[M], M)` = closed; `View`'s body `Integer` is closed. `M` is in `(Types[M], V)` only | `{}` |
| 9 | 251-254 | `module Need[...Xs] requires supports(Xs...[0].Key) {}` | `Need[Missing, M]` | `.Key` on the selected element fails | `(Xs[0], M)`, `(Xs, S)` | `Xs` ← written list: shape closed; `Xs[0]` = `Missing`. `M` is `Xs[1]` | `{}` |
| 10 | 255-258 | `module Need[...Xs] requires supports(pack_element[0, Xs...].Key) {}` | `Need[Missing, M]` | same as row 9 | `(Xs[0], M)`, `(Xs, S)` | same as row 9 | `{}` |
| 11 | 259-262 | `module Need[...Xs] requires evaluate(pack_length[Xs...] > 0) {}` | `Need[]` | `pack_length[Xs...] > 0` is false | `(Xs, S)` | `Xs` ← empty written list: shape closed | `{}` |
| 12 | 263-266 | `module Need[...Xs] requires supports(Xs...[0].Key) {} alias Drop[module Head, ...Tail] = Need[Tail...] module Peel[...Xs] requires supports(Drop[Xs...]) {}` | `Peel[M, Missing, M]` | `.Key` on `Xs[0]` in Need; reached through alias `Drop`; makes Peel's `requires` false | Need: `(Xs[0], M)`, `(Xs, S)`; Drop: `(Tail[0], M)`, `(Tail, S)`; Peel: `(Xs[1], M)`, `(Xs, S)` | `Xs` of Peel ← written list: shape closed; `Xs[1]` = `Missing`. `M` is `Xs[0]` and `Xs[2]` | `{}` |
| 13 | 267-270 | `module Outer[module X, module Y] {public module Need[module Z] requires supports(Y.Key) {}}` | `Outer[M, Missing].Need[M]` | `Y.Key` member lookup fails (Need's `requires`) | `(Y, M)`, `Y` a formal of `Outer`, not of `Need` | `Y` is found in the receiver's environment: closed text `Missing`. `M` is at `Outer.X` and `Need.Z` | `{}` |
| 14 | 271-274 | `module Need[value Items:list[Integer]] requires evaluate(Items[0] > 0) {}` | `Need[[0, M.N]]` | `Items[0] > 0` is false | `(Items[0], V)`, `(Items, S)` | `Items` ← list literal: shape closed; `Items[0]` = literal `0`. `M.N` is `Items[1]` | `{}` |
| 15 | 275-278 | `module Selected[module X, module Y] {} specialize[module A, module B] module Selected[A, B] {public alias Key = B.Key} module Need[module X] requires supports(X.Key) {}` | `Need[Selected[M, Missing]]` | `B.Key` in the selected specialization's alias `Key` | Selected body: `(B, M)`; Need: `(X.<B>, M)` | `X.<B>` ← capture path `Root(Y)` of Selected ← closed text `Missing`. Choice reads `(X_S, K)`, `(Y_S, K)`: both closed | `{}` |
| 16 | 279-282 | `module Selected[type X, type Y, module Ignore] {} specialize[type A, module Ignore] module Selected[A, A, Ignore] {} module Need[module X] requires supports(X.Key) {}` | `Need[Selected[Integer, Integer, M]]` | `X.Key` member lookup fails (selected body is empty) | `(X, M)` | `(X, M)` = choice = `(X_S,K)`,`(X_S,V)`,`(Y_S,K)`,`(Y_S,V)`,`(Ignore_S,K)`: `Integer`, `Integer` closed; `(Ignore_S, K)` ← Kind of `M` = closed | `{}` |
| 17 | 283-286 | `module Selected[...Xs] {} specialize[module Head, ...Tail] module Selected[Head, Tail...] {} module Need[module X] requires supports(X.Key) {}` | `Need[Selected[Integer, M]]` | `X.Key` member lookup fails (primary body is empty) | `(X, M)` | `(X, M)` = choice = `(Xs_S[0], K)` ← closed text `Integer`. `M` is `Xs_S[1]`, not read | `{}` |
| 18 | 287-290 | `module Selected[type X, type Y, module Ignore] {} specialize[type A, module Ignore] module Selected[A, A, Ignore] {} module Need[module X] requires supports(X.Key) {}` | `Need[Selected[Integer, Text, M]]` | `X.Key` member lookup fails (primary body is empty) | `(X, M)` | `(X, M)` = choice = `(X_S, V)`, `(Y_S, V)` ← closed text `Integer`, `Text`. `M` at `Ignore`, not reached | `{}` |
| 19 | 291-294 | `module Holder[module X] {} module Selected[module Item] {} specialize[module X] module Selected[Holder[X]] {} module Need[module Item] requires supports(Selected[Item].Key) {}` | `Need[Holder[M]]` | `Selected[Item].Key`: member absent in the selected body | Selected choice: `(fam(Item_S), V)`, `(arg_0(Item_S), K)`; Need: `(fam(Item), V)`, `(Item.<X>, K)` | `fam(Item)` ← closed text `Holder`; `Item.<X>` ← `M`, Kind facet = closed | `{}` |
| 20 | 295-298 | `module Types {public type Wrapped[type T, module Ignore] = list[T]} module Selected[type Item] {} specialize[type X] module Selected[list[X]] {public alias Item = X} module Need[module Item] requires supports(Item.Item.Key) {}` | `Need[Selected[Types.Wrapped[Integer, M]]]` | `.Key` on `Item.Item` (= `Integer`) fails | `(Item.<X>, M)`, `(Item, M)` | `Item.<X>` ← capture path `arg_0(tgt(Item_S))` ← closed text `Integer`; `(Item, M)` = choice = `(fam(tgt(Item_S)), V)`, `(arg_0(tgt(Item_S)), K)` ← `list`, `Integer`: closed. `M` at `Ignore`, never read | `{}` |

### 3.3 Derivation per row

1. `X.Key` fails `E_MEMBER` with cause `(X, M)` (R2, `RS/source_uses.rs:505-510`). The probe token is present in Need's frame, so `supports` is false, Need's `requires` is false, and `Need[Missing]` fails `E_TEMPLATE_REQUIREMENT` with recipe `{(X, M)}` (R18). At the site, `X` is bound to the use of written `Missing`: closed.
2. `Key[Xs...]` binds alias formal `X` to element 0 of the expansion (`T/source_binding.rs:290-298`). The alias body fails on `(X, M)`; alias projection (R20) rewrites it to `(Xs[0], M)` in Need. At the site `Xs` is the written list; element 0 is `Missing`.
3. As row 1 inside Need. At `Need[]` the formal is bound to its default's use, formed from closed text (R4). Composition treats the defaulted formal like a supplied one (`T/retained_support_composition.rs:373-391`).
4. `X.Key` finds `Key` in Container's body. The body `Y.Key` fails on Container's `(Y, M)`; seen from Need this is `(X.<Y>, M)` (`T/guard_projection.rs:105-116, 129-132`). The failure propagates without adding `(X, M)` (`RS/source_uses.rs:524-536`). At the site, `X` is the application use whose environment binds Container's `Y` to written `Missing`.
5. No member `Absent`: `(X, M)`. The Member facet of a module application is receiver M ∪ choice (`SU/application.rs:523, 644`); `Container` is closed text with no specializations. `M` contributes to `(X, V)` only (`:402-411`).
6. Operand 1 is true (`Present` has `Key`), operand 2 is false for `N = -1`. Only the false operand is decisive (R15, `RS/value_task.rs:247-252`), so the requirement's cause is `{(N, V)}`. `(X, M)`, which does project onto `M`, is in the conjunction's Validity facet only (`:312-317`).
7. `T.Key` fails on `(T, M)`. For a `type` alias application the Member facet is receiver M ∪ choice and the Value facet is the alias target's (`SU/application.rs:622-635`). `Ignore` is never read by the body `T`.
8. `T.Key` fails on `(T, M)`. `Types[M].View`: member access joins only the receiver's Member facet (`RS/source_uses.rs:537-539`), which is closed for `Types[M]`; `View`'s body is closed text. The receiver's Value facet, where `M` is, is not read.
9. Selection = `(Xs, S)` ∪ index value (`SU/indexed.rs:92`); the element use is decorated with it (`:131`); `.Key` fails on the element's Member facet, giving `(Xs[0], M)` and `(Xs, S)`. A written argument list has closed shape (`T/source_binding.rs:148-157, 215`).
10. Shares row 9's derivation; selection comes from `T/pack_builtin_uses.rs:84-93`.
11. `pack_length` has V = S = `(Xs, S)` (R8); the comparison is false with that Value (R12). `Need[]` binds `Xs` to an empty written list.
12. Need as row 9. In `Drop`, `Need[Tail...]` binds Need's `Xs` to `Tail` with shape `(Tail, S)`. In Peel, `Drop[Xs...]` binds `Head` to `Xs[0]` and `Tail` to the slice `[1, n)` with shape `(Xs, S)` (`T/source_binding.rs:151-159`); `Element(Slice(Xs,1,3), 0)` is renumbered to `Xs[1]` (`T/guard_proofs.rs:247-253`). Peel's `requires` is false and `Peel[...]` fails `E_TEMPLATE_REQUIREMENT` on line 3. Need's failure on line 2 was soft inside Peel.
13. Need's requirement reads `Y` through the parent environment, path `Root(Y)` (`T/guard_projection.rs:105-112`). The guard has three reference steps, so it is not a call spec and runs as a source probe (`T/retained_expression_plan.rs:301-327`; `RS/source_uses.rs:628-708`). `Outer[M, Missing].Need` carries the Outer application's use environment (`RS/source_uses.rs:524-535`; `SU/application.rs:174-177`); the failure recipe is instantiated against it (`T/retained_projection.rs:69-111`), finding written `Missing`. The probe error is not soft (`RS/source_uses.rs:670-684`); the guard fails with `dependent[0] = false`, so the candidate is Hard (`T/retained_value_frames.rs:196-205`).
14. Index result V = `(Items[0], V)` ∪ `(Items, S)` (R7); the comparison is false. A list literal keeps one use per position and closed shape (`SU/scalar.rs:158-172`).
15. `Selected[M, Missing]` selects the specialization. `Key = B.Key` fails on the body's `(B, M)`, seen from Need as `(X.<B>, M)`. At the site the application use's environment binds captures to the caller uses at their capture paths (`T/retained_projection.rs:218-227`): `B` ← `Root(Y)` ← `Missing`.
16. The specialization matches; its cause is the pattern pairs plus admitted kinds. `X.Key` fails on `(X, M)` = choice. The position where `M` is written is read, in the Kind facet only, which R1 closes for a non-pack formal (`RS/source_uses.rs:455`).
17. The pattern fails at `Head`: module-domain variable against type `Integer`; decisive pair `(Xs_S[0], K)` (`T/matching.rs:346-358, 556-575`). Primary selected. This is the F1 shape described at `Cells:15-16`.
18. Repeated capture of `A` is unequal: decisive pairs `(X_S, V)`, `(Y_S, V)` (`T/matching.rs:285-295`). Primary selected. This program is the example quoted in D-9 (`DR:46`).
19. A member-of-application probe (`T/retained_expression_plan.rs:306-313`; `RS/call_task.rs:246-262`). Absence takes the choice recipe (`RS/member_task.rs:101-124`), which is `(fam(Item_S), V)` and `(arg_0(Item_S), K)` (`T/matching.rs:464-475, 346-358, 492-506`). Composed into Need the Argument step becomes a Binding under `Root(Item)` (`T/guard_projection.rs:238-260`). At the site the argument position holds `M`, read in the Kind facet only.
20. `Selected[...]` selects `Selected[list[X]]` through the transparent target (`T/matching.rs:415-438`). `Item.Item` evaluates alias `Item = X` and is joined with `(Item, M)` (R2); `.Key` then fails on that Member facet. Both atoms project to uses of written `Integer` / `list`.

Rows 9 and 10 share one derivation. Rows 16 and 18 share a definition and differ only in the decisive pattern pair. No other rows share a derivation.

### 3.4 The trailing program of the same test (`tests/probe_sources.rs:309-325`)

Source (one line): `module Missing {} module Present {} module Need[module X] requires supports(X.Key) {} module Forward[module M] {public alias Result = Integer} specialize[module M] module Forward[M] requires supports(Need[M]) {public alias Result = Text} module Literal[module M] {} specialize[module M] module Literal[M] requires supports(Need[Missing]) {} module Test {public alias A = Forward[Missing].Result; public alias B = Literal[Present]; public alias C = Forward[Missing].Result; public alias D = Integer}`

| Query | Pinned | Derivation |
|---|---|---|
| `A` | equals `D` (Integer) (`:312-315`) | `Need[Missing]` recipe `{(X, M)}`; at `Need[M]`, `X` ← `M`, whose Member facet holds the probe token; supports false; candidate rejected; primary |
| `B` | `E_TEMPLATE_REQUIREMENT` (`:316-319`) | Same semantic instance `Need[Missing]`; at `Need[Missing]`, `X` ← closed text; hard |
| `C` | equals `D` (`:320-323`) | As `A`, after the hard query |

### 3.5 `evaluated_primary_guards_keep_closed_false_conditions_hard` (`tests/probe_sources.rs:328-360`)

Source for rows E1–E4, built at `:340-342`: `module Positive[value N:Integer] <guard> {} module Choose[value N:Integer] {} specialize[value N:Integer] module Choose[N] requires supports(Positive[<argument>]) {} module Test {public alias A = Choose[<actual>]}`. Query `A`. Pinned: `code == "E_TEMPLATE_REQUIREMENT"` (`:344-348`); no position asserted.

| # | Line | Guard | actual | argument | False operation in `Positive` | Atoms | At the site | Outcome |
|---|---|---|---|---|---|---|---|---|
| E1 | 331 | `requires evaluate(N > 0)` | `1` | `-1` | `N > 0` false | `(N, V)` | `N` ← literal `-1` | hard |
| E2 | 332 | `requires evaluate(false)` | `1` | `N` | literal `false` | `{}` | nothing to project; the caller's `N` is supplied but not read | hard |
| E3 | 333 | `requires evaluate(N > 0) and evaluate(false)` | `1` | `N` | second operand false; first is true and not decisive (R15) | `{}` | nothing to project | hard |
| E4 | 334-338 | `requires all evaluate(N > 0) requires evaluate(false)` | `1` | `N` | `requires all` is true; `requires` is false; a true entry requirement adds nothing (`T/retained_projection.rs:121-136`) | `{}` | nothing to project | hard |

Row E5 (`:351-359`). Source: `module Positive[value N:Integer] requires all evaluate(N > 0) requires evaluate(false) {} module Choose[value N:Integer] {public alias Result = Integer} specialize[value N:Integer] module Choose[N] requires supports(Positive[N]) {public alias Result = Text} module Test {public alias A = Choose[-1].Result; public alias B = Integer}`. Pinned: `A` equals `B`. Derivation: `requires all` is false with cause `(N, V)` (R18, `RS/completion.rs:345-351`); at `Positive[N]`, `N` ← the candidate's `N`, whose Value facet holds the probe token; supports false; candidate rejected; primary.

### 3.6 `alias_template_arguments_keep_their_own_causal_binding` (`tests/probe_sources.rs:362-377`)

Source: `module Known {} alias Key[module X] = X.Missing` / `module Choose[module M] {public alias Result = Integer} specialize[module M] module Choose[M] requires supports(Key[<argument>]) {public alias Result = Text} module Test {public alias A = Choose[Known].Result; public alias B = Integer}`. Alias cause `(X, M)`. Argument `M`: pinned `A == B`; `X` ← `M`, Member facet holds the probe token. Argument `Known`: pinned `E_MEMBER`; `X` ← closed text.

## 4. What "owned" means at c9255ad

There is no single owned set. Three tests exist, selected by the kind of boundary.

**4.1 The candidate token (`permission_owner`).**
- Set only for specialization candidates: `permission_owner = Some(primary)`, where `primary` is the owner of the candidate's input environment (`T/retained_candidate.rs:355-359`; `T/model.rs:832-834`).
- A facet marker gets the candidate token only if the root symbol of its path is declared in a scope whose role is `ScopeRole::Owned(primary)` (`T/guard_projection.rs:159-179`; a formal prefix scope is `Owned(owner)`: `native/resolver/src/declarations/model.rs:151-152`).
- Owned under this test: every formal of the primary family, and every structural path below such a root. This holds whether the formal was bound by a written argument or by the primary's own default; both are plain bindings in the input environment (`SU/application.rs:388-389`).
- Captures: a specialization's deduced formal is bound to the projected input at its capture path (`T/retained_candidate.rs:370-376, 386`), so it carries the token of that input.
- The specialization's own defaults: formed in the candidate's context and bound into its environment (`RS/tasks.rs:346-363`; `T/retained_candidate.rs:551-558`). They carry the candidate token only as far as the default expression reads owned inputs; a closed default is closed.
- Not owned: bindings inherited from an enclosing lexical instance. They get a marker but no token (`T/guard_projection.rs:33-36, 173-178`).
- Used to classify: failed default formation, failed admission of a default, failed replay (`T/retained_candidate.rs:700-726`); a failing non-`supports` guard (`T/retained_value_frames.rs:196-205`).

**4.2 The probe token (`supports`).**
- It decorates the caller frame's whole use environment (`RS/argument_task.rs:43-60`; `RS/source_uses.rs:636-645`). Every binding read through that environment carries it: captures, the primary's formals, the specialization's own defaulted formals even when their default is closed text, and inherited bindings (`T/uses.rs:309-328, 347-388, 472-516`; `T/guard_projection.rs:93-116`).
- Closed text written inside the probe, and a callee's omitted default, do not carry it.
- A support guard is classified with this token only (`T/retained_support.rs:205, 413-416`).
- Pinned: `tests/g6au_nested_supports.rs:243-287`. `supports(Need[K])` with captured `K` is soft; `supports(Need[Z])` with the specialization's own `value Z:Integer=0` is soft; `supports(Need[0])` is hard at line 5; `supports(Need[])` (child default) is hard at line 9.

**4.3 Unconditional outcomes.**
- A guard whose value is false rejects with no dependence test (`T/retained_value_frames.rs:209`).
- A pattern mismatch rejects (`T/retained_candidate.rs:387`).
- A captured formal's admission failure with one of five codes rejects without a token test (`T/retained_candidate.rs:576-580`; `T/rules.rs:34-40`).

**4.4 `evaluate` adds no boundary.** A failed concept application under `evaluate` is hard even from a captured input: pinned at `tests/g6au_retained_concept_permissions.rs:26-85` (all four `evaluate` cases hard; under `supports` the captured and local-default cases are soft, the literal and omitted-default cases hard). Code: `RS/call_task.rs:113-118, 341-344`.

**4.5 Classification happens again at each outer boundary.** A candidate that is Hard keeps its cause recipe (`T/retained_candidate.rs:754-766`); the failed selection's recipe is that candidate's cause (`T/retained_projection.rs:137-145`) and is projected into each consumer. Pinned: `tests/scheduler_aliases.rs:144-182`. `Outer[TypeKey].Result` is a hard `E_CONSTANT_RUNTIME` (Pick's guard reads inherited `M` under `evaluate`), while `Use[TypeKey].Result` is `Text` (the same failure projects onto `Use`'s own `M` inside a `supports`).

**4.6 Answer to the four sub-questions.**
| Input | Candidate token (4.1) | Probe token (4.2) |
|---|---|---|
| Candidate's own actual arguments (primary formals, any sub-path) | yes | yes |
| Captures of the specialization | yes, through the captured input | yes |
| Primary formal bound by the primary's default | yes (root is a primary formal) | yes when read by name in the guard |
| Specialization's own defaulted formal | only if the default reads owned inputs | yes, even for a closed default (pinned) |
| Callee's omitted default at an inner application | no (closed unless it reads an earlier owned parameter) | no (pinned hard) |
| Inherited lexical binding | no | yes by reading the code; no pinned test found |

## 5. Files

- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/review/snap-c9255ad/native/resolver/src/templates/` (engine, as cited)
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/review/snap-c9255ad/native/resolver/tests/probe_sources.rs`
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/review/snap-c9255ad/native/values/src/validity.rs`
- Document copies exported for line numbers (identical to `git show c9255ad:dev-docs/...`): `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/factfind/CausalContract.md`, `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/factfind/Cells.md`, `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/factfind/DecisionRequests.md`, `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/factfind/Zip.md`
- Object under revision: `/Volumes/projects/limbo/garns-wz/garns/dev-docs/ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`

## Could not establish
- No test was run and nothing was built. Every derivation in sections 3.3 to 3.6 is by reading; only the outcome (code, and line 3 for the 20 D-9 programs) is pinned by the test assertions.
- Whether a specialization guard of the form supports(...) over an inherited lexical binding rejects softly is not pinned by any test I found. By reading (T/guard_projection.rs:93-116, T/uses.rs:309-328) the probe token reaches inherited bindings, so such a failure makes supports false and the candidate is rejected. The comment at T/guard_projection.rs:33-36 states the opposite intent for candidate permission; the code applies that restriction to the candidate token only.
- Which composition route (root-only, deferred Composed node, or eager) runs for each D-9 row. T/retained_support_composition.rs:50-56 states they denote the same result; I did not determine the route per row.
- Row 20: argument_child_use (T/guard_projection.rs:238-260) requires the builtin list head to be a Term::Family with a signature. I did not read how the builtin list family is represented, so the Argument step of that row rests on the test passing.
- Row 7: member_identity follows Term::Declared.reference (RS/source_task.rs:972-975), so the lookup is on the View alias application and not on the target Integer. I did not confirm the exact diagnostic message or which symbol's members are searched beyond that reading.
- What admission does for a formal constrained by a concept. T/admission.rs:78-109 gives either false (E_CONSTRAINT) or E_CONSTANT_UNSUPPORTED depending on application_context; I did not trace which applies and read no test for it.
- Where D-16's 'substituted receiver signature' evidence for E_ARITY enters. In the binder I found only expansion-length evidence (T/source_binding.rs:425-436, 806-814, 890-902).
- The column of the pinned diagnostics for the D-9 programs. The test asserts line 3 only.
- The source of the '16 of the 20' figure the consistency review attributes to 'the cited skeptic'. I did not find it in the two reviews. What I can state is that M appears in the call text of exactly 16 of the 20 programs (all except rows 1, 2, 3 and 11).
- Whether the contract cells document states a per-operation rule for Boolean operators or list elements. I read CausalContract.md in full and Cells.md only for rows T-L001 to T-L005 and by search; the sentences quoted in section 2 for R6, R15 and R16 are the general ones (CC:7, CC:19, CC:244), not operation-specific cells.

## Corrections to reviews
- Consistency P2-3, required correction: 'the candidate's own actual inputs, excluding inherited lexical bindings and defaults' is imprecise on defaults. At c9255ad a specialization's own defaulted formal permits rejection inside supports even when the default is closed text: tests/g6au_nested_supports.rs:243-287 pins Local[1] (specialize[value K:Integer,value Z:Integer=0] ... requires supports(Need[Z])) as soft, and tests/g6au_retained_concept_permissions.rs:26-85 pins the same for a concept (index 6). What stays hard is a callee's omitted default (Need[], line 9 of that test) and a written literal (Need[0], line 5). Mechanism: the probe token decorates the candidate's use environment (RS/argument_task.rs:43-60), not the candidate token.
- Consistency P2-3, violated invariant: 'The permission set of a candidate is its own actual inputs' describes only the candidate token (T/guard_projection.rs:159-179, T/retained_candidate.rs:355-359). The test is 'path root is a formal declared in a scope Owned(primary)', which also covers a primary formal bound by the primary's own default. A supports guard is not classified with that token at all; it uses the probe token (T/retained_support.rs:205, 413-416). A false guard value and a captured-admission failure reject with no token test (T/retained_value_frames.rs:209; T/retained_candidate.rs:576-580).
- Consistency P2-3 and P2-1 do not mention that evaluate adds no rejection boundary for a failed application: tests/g6au_retained_concept_permissions.rs:26-85 pins evaluate(Need[K]) with a captured K as hard E_TEMPLATE_REQUIREMENT, while supports(Need[K]) is soft (RS/call_task.rs:113-118, 341-344). 'Owned' therefore depends on the boundary kind, not only on the input.
- Consistency P2-1(c): 'In each, the failing property sits at a sub-path of the argument ... that is written closed, while another part of the same argument mentions M' is not accurate for rows 15, 16 and 19 (probe_sources.rs:275-282, 291-294). There the decision reads the very position where M is written, in the Kind facet, which is closed because a reference to a non-pack formal has closed Kind (RS/source_uses.rs:455): row 16 choice includes (Ignore, Kind); row 19 includes (Argument 0 of Holder[M], Kind); row 15 includes (X, Kind). A path-only atom does not separate these; the facet does. For rows 5, 16, 17 and 18 the failing atom is the Member facet of the whole argument (receiver Member joined with the selection choice, SU/application.rs:523, 644), not a sub-path.
- Consistency P2-1(c) lists 9 programs as coming out soft under union deps and (d) adds one more (239-242). The 'failed attacks' note says 219-226 and 243-266 come out hard by 'closed arguments, element ranges or alias projection'. For rows 9, 10 and 12 (251-258, 263-266) the cause at c9255ad has a second atom on the whole pack, (Xs, Shape), from index selection (SU/indexed.rs:92; T/pack_builtin_uses.rs:84-93); an element-range atom alone does not cover it. Those rows are hard only because a written argument list has closed shape (T/source_binding.rs:148-157, 215). Row 11 (259-262) is decided by (Xs, Shape) alone.
- Consistency P2-1: 'matching.rs records (InputPath, Facet) at about fifteen sites'. Exact count at c9255ad: 12 state.proof(...) calls carrying 15 (path, facet) pairs (T/matching.rs:291-295, 317-321, 356, 368, 372-376, 380, 465, 472, 488, 505, 525, 559).
- Consistency P2-1(a) and (b) line ranges are slightly off but identify the right tests: fixed_scalar_type_cannot_soften_an_intent_mismatch starts at tests/g6au_admission.rs:114 (doc comment from 110); structural_constraint_evidence_tracks_members_not_unused_arguments starts at :63. The stated outcomes (hard E_CONSTRAINT) match the assertions. The code reason for (a): a value formal's Type facet is the evidence of its constraint reference (RS/source_uses.rs:405-431) and a value-slot E_CONSTRAINT reads Type (T/rules.rs:167-171). For (b): a structural E_CONSTRAINT reads Member (T/rules.rs:162-166) and the Member facet of Holder[M] is closed (SU/application.rs:523, 644).
- Consistency P2-1: 'project ... gives no answer for a defaulted formal (D-9 row at 227-230) or for an enclosing-instance binding (row at 267-270)'. Correct as a description of the draft. The c9255ad answers are: a defaulted formal is bound to the default's own use formed in the callee's binding so far (T/source_binding.rs:647-674; T/retained_support_composition.rs:373-391); an enclosing-instance atom is looked up in the receiver's use environment at the site (SU/application.rs:174-177; T/guard_projection.rs:275-282) or passed through unchanged when the consumer is inside the same instance (T/retained_support_composition.rs:393-397).
- Safety P2-10 step 3 cites tests/g6au_retained_concept_permissions.rs:140-166; the test concept_results_do_not_lend_input_type_permission_to_arithmetic is at :144-170 (doc comment :140-142). Its stated content is accurate: C[K]+1>0 is pinned as hard E_CONSTANT_OPERAND_TYPE at line 3. The code reason is that a type error takes the operand's Type proof, never its Value (V/validity.rs:384-392), and a concept result's facets are composed per facet (RS/call_task.rs:358-381).
- Both reviews cite the causal contract's facet vocabulary correctly, but the contract's own code references in section 2 and tables 3.2 and 3.3 predate c9255ad: CC:15-17 cite uses.rs:633-643, now T/uses.rs:957-974; guard_uses.rs, capture_patterns.rs, argument_uses.rs and pack_index_uses.rs named in CC:170-228 do not exist at c9255ad. A revision that cites the contract for code locations should cite the c9255ad lines in section 2 of this report instead.
