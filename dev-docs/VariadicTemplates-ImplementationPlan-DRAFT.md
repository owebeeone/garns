# Variadic templates: closing design and implementation plan

Syntax baseline: the root square-bracket switch is merged. Formal headers and applications use square brackets; the shared CST suffix is bracket_arguments (v3). References to prior application markers are historical. This syntax update does not change the variadic design decisions below.

Status: plan draft, 30 October 2026, written in the `variadic` local lane. Deliverable:
this document only. No source, grammar, table or test is changed by it, and no
implementation is authorized by its existence. The operator asked for a design that
closes every open hole in the draft, with an explicit statement of anything deferred.

Design authority: VariadicTemplates-DRAFT.md at member revision
`c257a84bac1b29d9447047b3758bb52b983d3545`, document blob
`86fb2ff6ed21c3404eed1ee9a1417c6eeff222cc` (workspace `f095e67482b3d795cb68fd8fba210efa42cdd935`),
including its accepted classification amendment. This plan keeps every rule the
draft states. Where the draft left a choice open, section 2 states a closing rule.
Those closing rules are **proposed language decisions that need operator approval**
(review brief: "do not promote unresolved operator language choices into chosen
policy through a fix"). Approval of this plan is that decision point.

## 1. Deferral statement

**Nothing is deferred.** Every item in the draft's "Decisions still to settle" list, and
every hole found while tracing the code for this plan, has a closing rule in section 2
and an implementation step in section 4. No behavior is left unspecified for
"a later version".

This plan does use two other categories, and keeps them separate from deferral:

- **Excluded by design, with a defined diagnostic.** These forms are not part of the
  language. Using one produces a positioned error, not undefined behavior. They are
  not planned for a later version; adding one would be a new proposal. See section 7.
- **Unchanged existing behavior.** Rules that already apply to scalar formals and
  that packs inherit without modification. These are not pack holes. See section 8.

If the operator wants any excluded form included, it moves into scope before
implementation starts. Nothing is silently dropped.

## 2. Closing rules for every open decision

Numbering D1–D8 follows the draft's open-decision list; H1–H5 are holes found in the
code that the draft does not mention.

### D1. Syntax (draft decision 1)

Grammar changes to `garns/grammar.lark` (one strict LALR grammar shared by Python Lark and
the native parser via `table.json`):

```lark
ELLIPSIS: "..."
template_parameter: [KW_PUBLIC] parameter_kind name [":" argument_type_expr] ["=" argument_expr]
                  | [KW_PUBLIC] KW_MODULE name _module_parameter_tail
                  | [KW_PUBLIC] ELLIPSIS name                    -> pack_parameter
type_arguments: APPLY_OPEN [template_argument ("," template_argument)*] ">"
?template_argument: argument_type_expr
                  | argument_type_expr ELLIPSIS                  -> pack_expansion
```

- Pack formal: `...Name`. Expansion: `Pattern...`. Whitespace between the token and
  the name is trivia (`... Args`, `Args ...` parse identically); canonical spelling
  has no space.
- `ELLIPSIS` is one terminal. The contextual lexer's longest match makes `Args...`
  a name followed by `ELLIPSIS`, never a member step `.`. `.*` (`WILDCARD_SUFFIX`)
  and member access `M.enabled` are unaffected; required tests in 5.1.
- Empty application `F[]` is admitted for every family. It means "apply with zero
  explicit actuals": defaults fill fixed formals; a required fixed formal gives `E_ARITY`;
  a pack binds empty. Bare `F` remains the unapplied family. They are never equal.
- `public` is parsed on pack formals only so the semantic pass can report
  `E_PACK_PUBLIC` with a position (section 7). Packs are not members.
- The parenthesization rule for angle comparisons in actuals is unchanged:
  `C[(N > 0)]`; the same rule applies inside an expansion pattern.

### D2. One trailing pack, no pack default (draft decision 2)

Confirmed as the rule:

- A primary/family header has at most one pack formal, and it is last
  (`E_PACK_POSITION`, `E_PACK_MULTIPLE`). A pack formal has no default (`E_PACK_DEFAULT`).
- A partial specialization's own header has at most one pack formal. It may appear
  only as the trailing expansion of a sequence pattern (D4).
- Binding (draft rule 2, kept): fixed formals bind first, positionally, with their
  defaults. Remaining actuals bind the pack. A pack is never "missing".
- A module-family formal header may declare a pack: `module M[...Xs]`. Signature
  matching rules are in H2.

### D3. Expansion scope (draft decision 3)

All of the following are in scope:

1. **Direct forwarding** `Args...`.
2. **Elementwise expansion** `Box[Args]...`: the pattern is any template argument
   containing at least one unexpanded pack name. It produces one actual per element,
   in order, substituting the element's existing binding. It does not reparse a
   spelling.
3. **Multiple packs in one pattern** `Pair[Keys, Values]...`: positional zip. Every
   pack named in the pattern must have the same length. A concrete mismatch is
   `E_PACK_LENGTH_MISMATCH`. If any length is pending, the expansion stays pending.
4. **Several expansions in one argument list** `F[A..., Integer, B...]`: in
   non-pattern (forwarding) positions they concatenate in order. No deduction is
   involved, so no ordering rule is needed.

Restrictions, each with a defined diagnostic:

- An expansion may appear only inside a template argument list. Expansion in call
  arguments, list literals, record bodies or expressions gives `E_PACK_EXPANSION_CONTEXT`.
- A pack name used without `...` gives `E_PACK_UNEXPANDED` (draft rule 6).
- `...` on a pattern with no pack name gives `E_EXPANSION_NOT_PACK`.
- A pack name already under an inner `...` cannot be expanded again by an outer one
  (`E_PACK_NESTED_EXPANSION`). This is the only nesting rule; it is listed in section 7.
- In a **specialization pattern** (a deduction context), the only expansion allowed is
  one bare trailing pack name per sequence (D4). An elementwise pattern there gives
  `E_PACK_PATTERN`, because `Box[T]...` cannot be deduced from a sequence by
  first-order matching.

### D4. Deduction and ordering for pack patterns (draft decision 4)

Representation decision, which keeps every existing positional consumer correct:

- A pattern/term has **one child per primary formal**, as today. The pack formal's
  child is a **sequence term** `('sequence', fixed_children, tail)`, where `tail`
  is either `None` or one pack variable.
- `Ref.args` likewise keeps one entry per primary formal; the pack formal's entry is
  a pack binding (D6). The existing `zip(primary.formals, ref.args)` in
  `resolved_graph/adapter.py` and both routes' `zip(candidate.patterns, patterns)` stay valid.

Matching a sequence pattern `(p1..pk, tail)` against a concrete sequence `(a1..an)`:

- With no tail: `n == k` and each `pi` matches `ai` under existing first-order matching.
- With a tail: `n >= k`, each of the first `k` matches, and the tail binds `(ak+1..an)`,
  possibly empty.
- Kind domains (`kind_domain`/`accepts_kind`) apply per fixed position. A pack
  variable's domain is every category.
- If the same pack variable occurs twice in one candidate's pattern, both
  occurrences must bind equal sequences: the same length and pairwise-equal identity.
  This extends the existing repeated-capture equality.
- Sequence terms may appear at any nesting depth, e.g. `F[Box[Head, Tail...]]`.
  The rule is the same at every level.
- On a failed match, captures are discarded; existing rollback owns this.

Subsumption (G is at least as general as S), used by the existing `most_specific`:

- G has no tail: S must have no tail, the same length, and pairwise unify.
- G has a tail with prefix `k`: S's fixed prefix length is `>= k`, the first `k`
  unify, and G's tail binds S's remaining fixed children plus S's tail (if any).
- G has no tail and S has one: G does not subsume S.

Ordering is the existing rule over this relation: a unique undominated candidate
wins, otherwise `E_SPECIALIZATION_AMBIGUOUS`. There is no counting of fixed
parameters, no declaration-order preference and no condition-strength ranking.
Worked outcomes (each one becomes a test):

| Candidates | Actual | Result |
|---|---|---|
| `<T, Rest...>` vs `<T, U>` | `<A, B>` | `<T, U>` (strictly more specific) |
| `<T, Rest...>` vs `<Integer, Rest...>` | `<Integer, B>` | `<Integer, Rest...>` |
| `<Integer, Rest...>` vs `<T, U>` | `<Integer, Text>` | ambiguous (neither subsumes) |
| `<>` vs `<T, Rest...>` | `<>` | `<>` (the other does not match) |
| `<T, Label, Rest...>` vs `<T, Rest...>` | `<A, "x">` | `<T, Label, Rest...>` |

Non-deduced contexts: value-expression positions in patterns keep the existing
`deferred` replay. A value expression *inside* a sequence's fixed prefix is replayed
by the same mechanism, once per position. The registration-time duplicate check
(identical patterns in both directions) uses the same subsumption.

### D5. Pack length and indexed access (draft decision 5)

Both are included. They are builtin variadic templates, so no new grammar is needed
beyond D1:

- `pack_length[Args...]` is a compile-time IntegerValue. It is usable in
  `evaluate(...)` guards and value positions.
- `pack_element[I, Args...]` is the element at zero-based Integer `I`, with its
  existing classification and identity (a type stays a type, a family stays a family).
  `I` must be a concrete Integer. A concrete out-of-range index is
  `E_PACK_INDEX`: hard at an explicit call site, nonviable only inside an immediate
  substitution context under the existing causal-failure rules. A pending `I` or
  pending pack stays pending.
- Both are ordinary names in the builtin scope, so lexical shadowing applies. A user
  declaration named `pack_length` hides the builtin in its scope; this is not an error.
- Fold expressions are excluded (section 7). Recursion plus `pack_length` covers the needs
  stated in the draft and elaboration.

### D6. Representation of known, dependent and unknown-length packs (draft decision 6)

Promoted (`Ref`) route:

- A concrete pack binding is an immutable `Ref` whose symbol kind is `'pack'` and whose
  `args` are the element Refs, in order. Each element keeps its own provenance,
  `substituted` set and identity. `substituted` of the pack is the union.
- A pack of known length with dependent elements is still a `'pack'` Ref; its
  elements are dependent Refs.
- A pack of **unknown length** (the formal of an unapplied template, or an expansion
  of one) is a `'dependent'` Ref flagged `'pack'`. Any application receiving it is
  deferred through the existing `_dependent_application` path. It is never
  treated as length zero.
- Arity with an unknown-length expansion: if the explicit fixed actuals alone already
  exceed a non-variadic receiver's formal count, the error does not depend on the
  pack, so it is a hard `E_ARITY` at declaration. Otherwise the application is pending.

Candidate (creation) route: add `PackValue(elements: tuple[Argument, ...])` and
`DependentPack(formal_id)` argument values. `argument_kind` returns `'pack'` /
`'dependent'`. Argument `key`s: `('pack', tuple(element keys))`.

Canonical identity in both routes: `('pack', (element identity, ...))`. An empty pack is
`('pack', ())`, which differs from an omitted/unbound formal. Per-use origin is not
part of identity (existing rule).

Graph API (`garns/resolved_graph`): pending packs never reach the graph, because the
graph exposes selected worlds and open templates have no bindings. Concrete packs are
exposed as:

- `Declaration.bindings`: the pack formal pairs with a `Pack` view.
- `Declaration.arguments`: still one entry per primary formal; the pack formal's entry
  is the `Pack` view.
- `Pack` view: `kind == "pack"`, `elements` (a tuple of declaration views, each with its
  own `constant_value`), and `length`. No repeated formals are invented, and nothing is
  truncated.
- This is an additive public API change and is documented in TEMPLATES.md and
  ResolvedGraphAPI.md. No wire format exists, so none is frozen.

### D7. Qualifiers and type ascription (draft decision 7)

There is no qualifier or ascription syntax. The amendment's single-binding rules
leave no case that needs one. The one case that needs extra type information, an
untyped empty list, is an error (`E_PACK_ELEMENT_UNTYPED`). It already has a supported
spelling with existing features: bind the list through a typed public value formal and
pass the reference, e.g.
`module Typed[public value V:list[Integer]] {}` then `Typed[[]].V`. This is a
closing decision, not a deferral: if no qualifier exists, nothing can depend on one.

### D8. Intent-typed and constrained value consumption (draft decision 8)

Pack consumption runs **exactly the scalar admission checks** for the receiving
formal, applied to the already-formed element: kind (`matches_kind`/`check_kind`),
constraint compatibility (`compatible`, including nominal intent rules and
`E_CONSTRAINT`), family signature (`match_family`), selected-component check and module
projection. The fail-closed rule is adopted: where the receiving constraint cannot be
checked by the supported constant-type service, the result is a positioned
`E_CONSTANT_UNSUPPORTED`, never silent acceptance as the base scalar type.

Compile-time evaluation of arbitrary intent predicates is not a pack question. A
scalar `value N:Bounded[0]` formal has the same limitation today. Packs neither
widen nor narrow it (section 8).

### H1. Consumption never re-forms (found in `templates.formal_argument`)

The scalar route forms an actual from syntax for its formal. For a `module` formal it
**implicitly applies** an unapplied family whose formals all have defaults. Pack
elements are already formed (amendment), so consumption must not call
`formal_argument`. That gives one intentional divergence from scalar binding, stated
in TEMPLATES.md:

- An unapplied family captured in a pack, consumed by a `module M` formal, is a kind
  mismatch: nonviable in deduction, hard when forwarded into fixed formals in a
  selected body. The spelling that works is `F[]`. A scalar `module M` actual written
  as bare `F` keeps its existing auto-apply behavior.

### H2. Family formals and variadic families (found in `specialization.match_family`)

`match_family` compares parameter counts. Closing rule: family signatures must
match exactly, including pack-ness. A variadic family satisfies a family formal only
if that formal also declares a trailing pack at the same position with the same
fixed-prefix kinds. A fixed-signature family does not satisfy a variadic family formal,
or the reverse (`E_FAMILY_SIGNATURE`). No C++ P0522-style relaxed matching.

### H3. Classification algorithm by syntax shape (makes the amendment executable)

The amendment says each element is classified by evaluation or resolution. The
concrete dispatch, used identically by both routes:

| Element syntax | Formation | Result |
|---|---|---|
| Union `A \| B`, `optional T`, `optional[T]` | `resolve_type(..., 'argument')` | type entity |
| Reference spine with only member/application steps | `resolve_reference(..., 'argument')`, dereference aliases | category of the resolved entity: type, constant value, module, bound module, family, component, concept application value, etc. |
| Reference spine containing a call or index step | none | `E_PACK_ELEMENT_RUNTIME` (no runtime execution) |
| Any other expression (literals, list literals, operators, `supports`/`evaluate`) | `resolve_constant(..., expected=None)` | constant value with its own type |
| A nested `Pattern...` | expansion (D3) | spliced elements, each already classified |

The `'argument'` purpose is chosen because it already suppresses the implicit
default application performed for `'instantiate'`/`'inherit'`/`'type'` (in
`resolve_reference.omitted`). An unapplied family therefore stays a family.

### H4. Recursion depth for pack-driven specialization (found in `ExpansionGuard`)

`substitution_context.ExpansionGuard` limits nesting to 32. Peeling one element per
specialization nests once per element, so a 40-field elaboration record would fail
with a budget error. Closing requirement (operator decision, 30 October 2026):

- **Configurable depth, default 2\*\*16 = 65,536 levels.** One setting governs the
  shared `ExpansionGuard` nesting for specialization, alias and concept expansion
  in both routes. Alias and concept expansion therefore also move from 32 to the
  configured value; cycle detection (a repeated key) is unchanged and still
  reports immediately at any depth.
- **Surface.** Add `--max-template-depth N` to `python -m garns parse`, `check` and
  `analyze`, plus a `max_template_depth` keyword on the graph-API and candidate-route
  entry points. Both routes read the same value. `N` must be a positive integer;
  zero, a negative or a non-integer value is a usage error before any input is read.
  `parse` accepts the option for a uniform CLI but does not need it.
- **The default must be reachable without crashing.** The resolver is recursive
  Python, and calls through C (`any()`, generators, context managers) use the native
  stack, which `sys.setrecursionlimit` does not protect. Required design:
  - Run semantic resolution on a dedicated worker thread whose stack size
    (`threading.stack_size`) and recursion limit are derived from the configured
    depth, using the per-level cost that Phase 0 measures.
  - If the stack 65,536 levels need exceeds what the platform allows for one thread,
    convert the recursive specialization-selection path to an explicit work loop.
    That conversion then becomes part of this feature. Lowering the default is not
    an acceptable fallback.
  - A value set above what the platform can support is refused with a usage error
    that names the supportable maximum. It must never become a stack overflow.
- **Beyond the limit:** the existing hard budget diagnostic, positioned at the recursion
  site, naming the configured limit and the option that raises it. It is never a Python
  exception or a process crash. The budget is shared across capture, alias expansion
  and nested applications and is never reset per element (amendment).
- **Runaway recursion cost.** Recursion that grows its arguments never repeats a key,
  so only the depth limit stops it. Phase 4/5 records the time and peak memory for a
  growing-argument runaway to reach the default limit, in both routes. If either is
  impractical, the cost per level is reduced; the default stays.
- **Flat packs.** Capture is iterative over elements. Flat packs of 65,536 elements are
  captured and forwarded without recursing per element.

### H5. Every templatable kind and both routes

Pack services apply to modules, worlds, builds, deployments, types, intents,
records, traits, values, recipes, profiles, general aliases, concepts and
module-family formal headers, through the shared owners. An unsupported route is an
acceptance failure, not a skip. Expansion sites include every `type_arguments`
position: references, `create`, `inherits` base specs, alias targets, field types,
guards and specialization patterns.

## 3. Pack-specific diagnostics

New codes, each positioned at the offending token or element, with notes for the formal
and the element's origin: `E_PACK_POSITION`, `E_PACK_MULTIPLE`, `E_PACK_DEFAULT`,
`E_PACK_PUBLIC`, `E_PACK_UNEXPANDED`, `E_EXPANSION_NOT_PACK`, `E_PACK_NESTED_EXPANSION`,
`E_PACK_EXPANSION_CONTEXT`, `E_PACK_PATTERN`, `E_PACK_LENGTH_MISMATCH`,
`E_PACK_ELEMENT_RUNTIME`, `E_PACK_ELEMENT_UNTYPED`, `E_PACK_INDEX`.

Reused unchanged: `E_ARITY`, `E_ARGUMENT_KIND`, `E_CONSTRAINT`, `E_CONSTANT_*`,
`E_FAMILY_SIGNATURE`, `E_NO_SPECIALIZATION` (with retained rejection evidence),
`E_SPECIALIZATION_AMBIGUOUS`, `E_TEMPLATE_REQUIREMENT`, the alias/concept cycle and
budget diagnostics. Python and native frontends must produce identical codes and positions.

## 4. Implementation plan

Expected editable components once implementation is authorized:

- `garns/grammar.lark`, the generated `native/parser/table.json`, and the native
  runtime if the lexer needs it;
- `garns/cst.py` and the CLI entry point `garns/__main__.py` (H4 option);
- the shared `frontend/template_core.py` and `substitution_context.py`;
- promoted-route adapters: `templates.py`, `specialization.py`, `concepts.py`,
  `composition.py`, `module_collector.py`;
- candidate-route adapters: `creation_binding.py`, `creation_selection.py`,
  `creation_arguments.py`, `creation_conditions.py`, plus collection/model types;
- `resolved_graph/`;
- tests, TEMPLATES.md, GRAMMAR_QUICK_REFERENCE.md, LALR-CST-Contract.md and
  ResolvedGraphAPI.md.

Reference-only: the backends, the migrator, the elaboration draft and external
projects. No new third-party dependency is needed. The adapters stay thin; neither
route may own its own sequence matching, ordering or classification algorithm.

**Phase 0 — Baseline.**
- Record the exact revision and full results of `python tools/run_tests.py` in the lane.
- Build the call-site matrix for parse/check/analyze and the candidate route:
  collection, binding, formation, candidate entry, family admission, selected-body
  entry, rollback, identity and publication.
- Measure the guard entries, Python frames and native stack bytes used per specialization
  level, in both routes (H4). Record the stack size needed for 65,536 levels.

**Phase 1 — Grammar and CST.**
- Apply the D1 grammar. Regenerate the table with `tools/generate_native_parser.py`
  and rebuild the native wheel.
- Confirm strict zero conflicts and record the new rule count in LALR-CST-Contract.md.
- Add CST roles `pack_parameter` and `pack_expansion`, and allow an empty
  `type_arguments`. Update `reference_spine` consumers so an expansion is never
  mistaken for a member step.
- Add Python/native CST parity tests for every new form.

**Phase 2 — Collection and static validation.**
- Mark pack formals (`'pack'` flag) in both routes' models.
- Enforce D2 header rules, D3 expansion-site rules (unexpanded, not-pack, nested,
  context) and D4 pattern-shape rules at declaration, independent of any application.
- Unused pack formals in a specialization reuse the existing unused-capture error.

**Phase 3 — Shared core (`template_core`).**
- Make `bind_formals` pack-aware: fixed formals first, the remainder to the pack, an
  empty pack when nothing remains. The existing independent-sibling validation and
  `recover` semantics apply per element.
- Add sequence terms to `match_pattern` and a shared `subsumes_sequence` (D4).
- Add `expand_arguments`: direct, elementwise and zip expansion with per-element
  provenance (D3), and the classification dispatch interface (H3) whose
  resolution callbacks the adapters supply.

**Phase 4 — Promoted route.**
- `templates.apply`: capture uses H3, never `formal_argument`.
- Pack Refs (D6); consumption uses the admission-only path (D8/H1).
- `specialization`: `term`, `unify`, `subsumes`, `pattern_arguments`, `select`,
  `register_specializations` and `match_family` (H2).
- Deferral through `_dependent_application`, concept clauses with packs, and alias
  forwarding.
- Implement the H4 depth setting, worker-thread stack sizing (or the work-loop
  conversion if Phase 0 requires it) and the CLI/API option.

**Phase 5 — Candidate route.**
- `PackValue`/`DependentPack`, `argument_kind`, `check_kind`, `bind`, `deduce`, `match`,
  `subsumes` and `substitute_environment`, all through the shared core.
- The same diagnostics and H4 limits as the promoted route.

**Phase 6 — Builtins.**
- `pack_length` and `pack_element` in both routes' builtin tables (D5).

**Phase 7 — Graph API.**
- Add the `Pack` view. Make `bindings`/`arguments` pack-aware, and update the
  `template_requirements` reconstruction.
- Make analysis output pack-aware.

**Phase 8 — Documentation.**
- TEMPLATES.md "Variadic parameters": syntax, binding, classification, consumption
  and the H1 divergence, expansion, ordering, builtins, limits and graph views.
- Grammar quick reference, CST contract and graph API docs.
- Update the draft's open-decision list to point to the approved rules.

## 5. Acceptance evidence

Every case in the draft's "Minimum acceptance examples" and "Amendment-specific
closure cases" lists is required. The cases below are added by this plan's closing
rules. Each must run in **both routes** wherever the route supports the construct,
with matching diagnostics.

### 5.1 Grammar

- `[]`; `...Args`; `Args...`; `... Args`/`Args ...`; `Args...>`; `M.enabled` next to
  `Args...`; `.*` imports unaffected; `C[(N > 0)...]`; `Box[Args]...`.
- Each malformed position (`...` in a call, list or record body; a pack not last; two
  packs) parses or fails exactly as D1–D3 state.
- Strict conflict-free grammar; byte-identical Python/native CST.

### 5.2 Expansion

- Direct, elementwise and zipped expansion with empty, one-element and many-element
  packs.
- Concatenation `A..., Integer, B...`.
- Length mismatch: concrete → hard; pending → pending, then rechecked.
- Every error from D3's restriction list.

### 5.3 Ordering

- The five D4 table rows.
- Nested sequence patterns `F[Box[H, T...]]`.
- Repeated pack-variable equality.
- Duplicate-pattern registration via sequence subsumption.

### 5.4 Builtins

- `pack_length` in a family guard and a local guard.
- `pack_element` returning a type, a value, a family and a bound module.
- Out-of-range index: explicit (hard) and inside an immediate substitution (nonviable).
- Shadowing by a user declaration.

### 5.5 Representation and graph

- Pending pack never treated as empty; arity hard-versus-pending per D6.
- Identity: empty versus unbound; repeated elements.
- `Pack` views from `bindings`/`arguments`; `template_requirements` on variadic
  specializations.

### 5.6 Consumption

- The H1 family-in-pack-to-module mismatch next to the unchanged scalar auto-apply.
- H2 signature cases in all four directions.
- D8 intent consumption: success, `E_CONSTRAINT` and an unsupported constraint giving a
  hard `E_CONSTANT_UNSUPPORTED`.
- The D7 `Typed[[]].V` route next to the untyped-empty-list error.

### 5.7 Limits

- With the default, 65,536-level recursion succeeds and 65,537 gives the positioned
  budget diagnostic, in both routes, with no Python exception or crash.
- `--max-template-depth 100` changes the cutoff to 100 levels; `0`, `-1` and `abc` are
  usage errors; a value above the supportable maximum is refused by name.
- A repeated-key cycle is still reported immediately at the default limit.
- Growing-argument runaway: time and peak memory to reach the limit are recorded.
- A 65,536-element flat pack is captured and forwarded without per-element recursion.

### 5.8 Elaboration seam

A fixture equivalent to Elaboration-DRAFT.md's `FieldsFrom`, using only variadic
features, without `include` or computed names. A `module First` formal consumes
`Field["id", Integer]` bound-module elements, `First.Name` and `First.Item` resolve,
and recursion ends at `<>`. This shows that variadics supplies everything elaboration
consumes from it.

### 5.9 Regression

The full database-free suite, plus the template acceptance suite named in TEMPLATES.md,
are unchanged except for intentionally updated expectations, each listed with its reason.

## 6. Review gates

Same tier and process as concepts: dual peer-blind Consistency and Safety review at
each gate, P0–P2 blocking, at most two remediation rounds per gate, verbatim reports
and a merged verdict.

- **Gate A:** phases 0–3 (grammar, CST, static validation, shared core).
- **Gate B:** phases 4–6 (both routes, builtins, limits).
- **Gate C:** phases 7–8 and all of section 5.

Before Gate A starts, the operator approves section 2. After approval, those rules are
the design authority, with the draft.

## 7. Excluded by design (defined diagnostics, not deferred)

| Form | Outcome | Reason |
|---|---|---|
| More than one pack in a primary header | `E_PACK_MULTIPLE` | Positional binding would be ambiguous. |
| Pack default | `E_PACK_DEFAULT` | An empty pack is already the "nothing supplied" case. |
| `public ...Args` | `E_PACK_PUBLIC` | Packs are not members; use `pack_element`. |
| Re-expanding a pack inside an already expanded pattern | `E_PACK_NESTED_EXPANSION` | The meaning (Cartesian or nested) is not first-order. |
| Elementwise pattern in a specialization pattern | `E_PACK_PATTERN` | Not deducible by first-order matching. |
| Expansion outside template argument lists | `E_PACK_EXPANSION_CONTEXT` | Packs are compile-time argument sequences only. |
| Fold expressions | No syntax exists (ordinary parse error) | Covered by recursion and `pack_length`. |
| Runtime variadic functions/predicates; packs in function parameters | No syntax exists | Draft boundary: functions do not gain template headers. |
| Named template arguments, skip markers | No syntax exists | Draft defaults rule. |
| Qualifier / type-ascription syntax | No syntax exists | D7. |
| Relaxed variadic family matching | `E_FAMILY_SIGNATURE` | H2. |

## 8. Unchanged existing behavior that packs inherit

- Compile-time evaluation scope: no runtime execution, and no arbitrary intent-predicate
  evaluation (D8).
- Failure boundaries: hard explicit-argument errors; causal-context rejection only in
  immediate substitution; selected-body hard barrier; ambiguity, cycles and budgets
  are never mismatches.
- Requirements: candidate-local `requires`, primary-only `requires all`, filtering before
  ordering, no condition-strength ranking.
- Specialization ownership by the family's source package; aliases do not transfer it.
- Separate creations stay separate instances; authored ASTs are shared and immutable.
