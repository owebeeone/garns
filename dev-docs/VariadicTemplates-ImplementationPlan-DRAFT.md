# Variadic templates: closing design and implementation plan

Syntax baseline: the root square-bracket switch is merged. Formal headers and applications use square brackets; the shared CST suffix is bracket_arguments (v3). References to prior application markers are historical.

The switch does affect pack design, because indexing and application now share one bracket syntax. This revision covers that in five places:
- D1 grammar, with a `...[` token;
- receiver dispatch for `F[]`;
- receiver dispatch for `...` inside brackets (D3);
- H3 bracket-step classification;
- the operator-selected `Pattern...[I]` indexing form (D5).

**Implementation superseded (31 October 2026)** by RustResolver-ImplementationPlan-DRAFT.md:
the resolver is redeveloped in Rust, with variadic from the first commit and one route.
Section 2 (closing rules D1–D8, H1–H3, H6), section 3 (diagnostics), section 7
(excluded by design) and section 8 (unchanged behavior) **remain the language
authority**. Section 4 (Python implementation phases) and section 6 (gates) are
replaced by that plan. H4 is replaced by its R4; H5 and every "both routes" here mean
the single Rust resolver. Section 5 (acceptance tests) still applies, in that one route.

Original status: plan draft, 30 October 2026, written in the `variadic` local lane. Deliverable:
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

Numbering D1–D8 follows the draft's open-decision list; H1–H6 are holes found in the
code that the draft does not mention.

### D1. Syntax (draft decision 1)

Grammar changes to `garns/grammar.lark` (one strict LALR grammar shared by Python Lark and
the native parser via `table.json`):

Baseline: the accepted square-bracket switch (lane merge `16d477f`). Headers and
applications use `[...]`. Indexing and application share the `bracket_arguments`
postfix, and receiver resolution decides which applies (TEMPLATES.md,
LALR-CST-Contract.md). Changes against that grammar:

```lark
ELLIPSIS: "..."
PACK_INDEX_OPEN: "...["
template_parameter: [KW_PUBLIC] parameter_kind name [":" type_expr] ["=" expr]
                  | [KW_PUBLIC] KW_MODULE name _module_parameter_tail
                  | [KW_PUBLIC] ELLIPSIS name                    -> pack_parameter
bracket_arguments: "[" [template_argument ("," template_argument)*] "]"
?template_argument: type_expr
                  | type_expr ELLIPSIS                           -> pack_expansion
postfix_part: "." name | bracket_arguments | PACK_INDEX_OPEN expr "]" -> pack_index
            | "(" [argument ("," argument)*] ")" | KW_WITHOUT "{" name_list "}"
```

- **Pack formal** `...Name`, last in a `[...]` header: `module Pairs[...Args];`.
- **Expansion** `Pattern...`, only as a complete element of `bracket_arguments`.
  Elsewhere `...` is a parse error: call arguments, list literals, record bodies,
  expressions. The pattern is the whole argument, so `A | Args...` expands the union
  pattern `A | Args`.
- **Pack indexing** `Pattern...[I]` is a postfix step, so it works both in argument
  lists and in expressions (`evaluate(Args...[0] == 1)`).
  - `...[` is one terminal. The lexer's longest match picks it over `...` whenever `[`
    follows immediately. Expansion (`...` followed by `,` or `]`) and indexing therefore
    never compete in the parser: no shift/reduce conflict and no lexical role trick.
  - Consequence: no whitespace inside `...[`. `Args... [0]` lexes as an expansion
    followed by `[` and is a positioned parse error. Canonical and only spelling:
    `Args...[0]`.
- **Spacing elsewhere.** Whitespace around `ELLIPSIS` is trivia (`... Args` and
  `Args ...`). The canonical spelling has no space.
- **Tokens.** Longest match also keeps `Args...` distinct from a member step `.`.
  `.*` (`WILDCARD_SUFFIX`) and `M.enabled` are unaffected. `[...Args]` lexes as `[`
  followed by `...`, never as `...[`.
- **Empty brackets** `X[]` (the grammar now allows an empty `bracket_arguments`)
  dispatch on the receiver, like every bracket suffix:
  - **Family:** empty application. Defaults fill fixed formals; a required fixed formal
    gives `E_ARITY`; a pack binds empty. Bare `F` remains the unapplied family; `F` and
    `F[]` are never equal.
  - **Indexable value:** `E_INDEX_EMPTY`. Indexing needs an index.
  - **Pending receiver:** pending, rechecked after binding.
  - The list literal `[]` is an atom, not a suffix, so `Typed[[]]` is still the
    application of `Typed` to an empty list.
- **`public`** is parsed on pack formals only so the semantic pass can report
  `E_PACK_PUBLIC` with a position (section 7). Packs are not members.
- **Comparisons** need no grouping inside brackets (`C[N > 0]`), also inside an
  expansion pattern.
- **Phase 1 grammar checks:** the strict zero-conflict check confirms both the empty
  `bracket_arguments` state and the `pack_index` postfix against the existing
  `list_literal` and index states.

### D2. One trailing pack per primary header, several per specialization, no pack default (draft decision 2)

Confirmed as the rule:

- A primary/family header has at most one pack formal, and it is last
  (`E_PACK_POSITION`, `E_PACK_MULTIPLE`). A pack formal has no default: the grammar rejects
  one as a parse error (amended 1 November 2026 by operator decision D-10, which dropped
  `E_PACK_DEFAULT`).
- A partial specialization's own header may declare **several** pack formals
  (operator decision). Each one may appear only as the trailing expansion of a
  sequence pattern, and each sequence has at most one such tail (D4). For example,
  `specialize[...A, ...B] module F[Tuple[A...], Tuple[B...]]` is valid: each pack is
  deduced from its own sequence. A specialization pack may sit anywhere in the
  specialization's own header, because those formals are deduced, not bound by position.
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
   `E_PACK_LENGTH_MISMATCH`. A mismatch already determined by known lengths is reported
   without waiting for other pending lengths; hard versus soft follows the decisive
   evidence and boundary. Otherwise an unknown required length keeps the expansion
   pending (operator decision D-17, 1 November 2026).
4. **Several expansions in one argument list** `F[A..., Integer, B...]`: in
   non-pattern (forwarding) positions they concatenate in order. No deduction is
   involved, so no ordering rule is needed.

Restrictions, each with a defined diagnostic:

- An expansion may appear only inside a *template* argument list. Outside
  `bracket_arguments`, `...` is a parse error (D1). Inside brackets the receiver
  decides:
  - a family receiver accepts the expansion;
  - an indexable-value receiver, as in `xs[Args...]`, gives `E_PACK_EXPANSION_CONTEXT`;
  - a pending receiver, as in `M.Items[Args...]` with `M` unbound, stays pending and is
    checked after binding.
- A pack name used without `...`, and not as the receiver of `...[I]`, gives
  `E_PACK_UNEXPANDED` (draft rule 6).
- `...` on a pattern with no pack name gives `E_EXPANSION_NOT_PACK`.
- A pack name already under an inner `...` cannot be expanded again by an outer one
  (`E_PACK_NESTED_EXPANSION`). This is the only nesting rule; it is listed in section 7.
- In a **specialization pattern** (a deduction context), the only expansion allowed is
  one bare trailing pack name per sequence (D4). Different sequences in the same
  pattern may each end in their own pack. An elementwise pattern there gives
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
- A candidate may contain several pack variables, each the tail of a different
  sequence term, e.g. `F[Tuple[A...], Tuple[B...]]`. Each sequence is matched on its
  own, so its pack's binding never depends on another sequence's length. Every
  pack formal in the specialization header must occur as such a tail. Otherwise it
  is unused and reuses the existing unused-capture error.
- Two tails in one sequence (`F[A..., B...]`) or a tail that is not last
  (`Tuple[A..., Integer]`) is `E_PACK_PATTERN`: the split point is not deducible.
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
| `[T, Rest...]` vs `[T, U]` | `[A, B]` | `[T, U]` (strictly more specific) |
| `[T, Rest...]` vs `[Integer, Rest...]` | `[Integer, B]` | `[Integer, Rest...]` |
| `[Integer, Rest...]` vs `[T, U]` | `[Integer, Text]` | ambiguous (neither subsumes) |
| `[]` vs `[T, Rest...]` | `[]` | `[]` (the other does not match) |
| `[T, Label, Rest...]` vs `[T, Rest...]` | `[A, "x"]` | `[T, Label, Rest...]` |
| `[Tuple[A...], Tuple[B...]]` vs `[Tuple[A...], Tuple[Integer, B...]]` | `[Tuple[Text], Tuple[Integer]]` | `[Tuple[A...], Tuple[Integer, B...]]` |
| `[Tuple[Integer, A...], Tuple[B...]]` vs `[Tuple[A...], Tuple[Integer, B...]]` | `[Tuple[Integer], Tuple[Integer]]` | ambiguous (neither subsumes) |

In the last two rows, `F` is `module F[module X, module Y]` and `Tuple` is
`module Tuple[...Items]`. Subsumption applies sequence by sequence: G subsumes S only
if it does so in every sequence. The module-formal correction is operator decision
D-27, 1 November 2026; the type-formal domain is unchanged.

Non-deduced contexts: value-expression positions in patterns keep the existing
`deferred` replay. A value expression *inside* a sequence's fixed prefix is replayed
by the same mechanism, once per position. **Operator amendment D-15, 1 November
2026:** registration duplicates require alpha-identical patterns/signatures and
identical normalized guards. Equivalent but non-identical family signatures tie
at selection under H2 when both candidates are viable; mutual subsumption alone
does not make them registration duplicates. Different guards remain permitted.
Typed value formals retain their consuming type in the registration key.

### D5. Pack length and indexed access (draft decision 5)

Operator decision (30 October 2026): **indexing syntax `Pattern...[I]`**, with the C++26
spelling (P2662 `Ts...[N]`), plus two builtins. All three share one implementation
in the shared core.

- **`Pattern...[I]`**: element `I` (zero-based) of the expansion of `Pattern`.
  - `Args...[0]` indexes a pack directly. `Box[Args]...[0]` indexes an elementwise
    expansion: it is `Box[` element 0 of `Args` `]`.
  - The result keeps its existing classification and identity: a type stays a type, a
    family stays a family.
  - It consumes the pack. `Args...[0]` is not an unexpanded use, and `Args...[0]...` is
    `E_EXPANSION_NOT_PACK`, because nothing is left to expand. `...[I]` on a pattern
    with no pack is also `E_EXPANSION_NOT_PACK`.
  - With several packs in the pattern, their lengths must match (D3 zip rule) before
    indexing.
- **`pack_element[I, ...]`** (builtin) indexes any argument sequence. That includes
  concatenations that no single pattern can express, such as
  `pack_element[I, Integer, Rest...]`. For a single pattern,
  `pack_element[I, X...]` and `X...[I]` are defined to be identical: the same result,
  diagnostics and pending behavior, checked by a cross-form test.
- **`pack_length[...]`** (builtin) is a compile-time IntegerValue, usable in
  `evaluate(...)` guards and value positions, e.g. `pack_length[Args...]`.
- **Index rules, all three forms:**
  - `I` must be a compile-time Integer. A non-Integer gives `E_PACK_INDEX`.
  - A concrete out-of-range index is `E_PACK_INDEX`: hard at an explicit site, nonviable
    only inside an immediate substitution context under the existing causal-failure
    rules.
  - A pending `I` or pending pack stays pending.
- **Shadowing.** The two builtins are ordinary names in the builtin scope, so a user
  declaration named `pack_length` hides the builtin in its scope (as `identity` can be
  hidden today); this is not an error. `...[` is syntax and cannot be shadowed.
- Fold expressions are excluded (section 7). Recursion, indexing and `pack_length`
  cover the needs stated in the draft and elaboration.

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

**Operator amendment D-22, 1 November 2026:** nominal intent compatibility is a
supported admission check, not arbitrary predicate evaluation. A formed Integer
constant that does not satisfy the nominal intent gives `E_CONSTRAINT`, equally
for scalar and captured arguments; a constrained candidate may be nonviable. An
enclosing probe may soften a failure only when its decisive cause genuinely
depends on that probe's substituted input (D-9). Reserve hard
`E_CONSTANT_UNSUPPORTED` for checks the supported service cannot perform. No
arbitrary intent-predicate evaluator is authorized by this amendment.

### H1. Consumption never re-forms (found in `templates.formal_argument`)

The scalar route forms an actual from syntax for its formal. For a `module` formal it
**implicitly applies** an unapplied family whose formals all have defaults. Pack
elements are already formed (amendment), so consumption must not call
`formal_argument`. That gives one intentional divergence from scalar binding, stated
in TEMPLATES.md:

- An unapplied family captured in a pack, consumed by a `module M` formal, is a kind
  mismatch: nonviable in deduction, hard at a concrete forwarding use or behind
  a reached non-alias body barrier. A selected body's member alias is transparent
  to evidence and can reject an enclosing probe when the mismatch is genuinely
  dependent; the selected inner family is never retried (D-25, 1 November 2026). The spelling that works is `F[]`. A scalar `module M` actual written
  as bare `F` keeps its existing auto-apply behavior.

Operator decision (31 October 2026): **keep this divergence.**
- Scalar auto-apply is unchanged, so existing sources need no migration.
- Packs never auto-apply. Removing auto-apply everywhere, and applying it at capture,
  were both considered and rejected.
- Diagnostic: when the mismatch is hard, the `E_ARGUMENT_KIND` message names the
  family and suggests `F[]`, with a note at the element's capture site. D-23
  (1 November 2026) gives scalar and captured arguments the same final
  first-provenance anchor and forwarding/formal/declaration notes; Phase 6 owns
  complete presentation, and temporary Phase 3 bracket positions remain explicit
  limitations rather than permanent pack-specific anchors.
- Required tests (section 5.6):
  - the same family passed directly (`Uses[Store]`, auto-applied) and through a
    forwarding pack (error suggesting `Store[]`);
  - `Store[]` passed through the pack, which succeeds;
  - a deduction candidate consuming `Store` with `module M` (nonviable) next to one
    consuming it with a family formal (selected).

### H2. Family formals and variadic families (found in `specialization.match_family`)

`match_family` compares parameter counts, so it has no answer once one side has a pack.
Probing the current compiler also found four existing holes that this rule closes:

- nested family formals (`module M[module G[type T]]`) are never compared;
- a specialization pattern variable's family signature is never checked;
- the candidate route compares kinds only, ignores defaults, and cannot apply a
  family parameter at all ("not yet supported");
- when a family formal declares a default, the *supplied* family's default value is
  used, and the formal's value is ignored.

Operator decision (31 October 2026): **relaxed family matching**, in the spirit of C++
P0522. It is defined by one relation, used everywhere a family is checked against a
family signature.

**The relation.** Family A *satisfies* signature S when every argument list a body can
write against S, completed with S's defaults, is an argument list A accepts. With
S = `s1..sn [, ...P]` and A = `a1..am [, ...Q]`, A satisfies S exactly when all of
these hold:

1. **Length.**
   - If S has a pack, A has a pack, and A's pack starts at or before S's (`m <= n`).
   - If S has no pack, A has a pack or `m >= n`.
   - A's fixed parameters past position `n` all have defaults.
2. **Kinds.** For each `i <= n`, A's slot at `i` (`ai`, or `Q` once `i > m`) accepts
   `si`'s kind under `accepts_kind`. A pack slot accepts every kind. S's pack
   elements map only to A's pack.
3. **Constraints.** A's slot is unconstrained or token-identical to `si`'s
   constraint. This is today's conservative proof, kept unchanged. Pack slots are
   unconstrained (D7).
4. **Nested families.** When `si` and A's slot are both family formals, the check
   recurses with the direction reversed: S's nested signature (as the supplied side)
   must satisfy A's nested signature (as the formal). Recursion follows the syntax
   depth of the headers, so it terminates.

A failure of any rule is `E_FAMILY_SIGNATURE`, naming the rule and the position. The
family-versus-instance check (`E_FAMILY_ARGUMENT_KIND`) is unchanged.

**Completion.** A body's application `M[...]` of a family formal is first completed
against **the formal's** signature: missing trailing arguments take S's defaults, and
the length is checked against S (`E_ARITY`). The completed list is then passed to the
supplied family. So `M[Boolean]` means the same thing whichever family is passed. When
the list contains an expansion whose length is pending, completion and the length
check run once the length is concrete; until then the application stays pending (D3).

*Changed existing behavior.* Today the supplied family's default wins. For example,
with `module C[module M[type T, type U=Text]]` and `Pair[type T, type U=Integer]`,
`M[Boolean]` currently gives `Pair[Boolean, Integer]`. Under this rule it gives
`Pair[Boolean, Text]`. Phase 0 scans the corpus and tests for family formals with
defaults and records every program whose meaning changes.

**Where the relation is used.**
- `match_family` at binding, in both routes. The candidate route gains family-parameter
  application and default handling; these are no longer "not yet supported".
- Structural surface checks (`structural`) that compare family-kinded requirements.
- Specialization pattern variables of family kind: a family matches a pattern
  variable `N[sig]` only if it satisfies `sig`.
- **Ordering.** When one family matches several family-pattern candidates, a candidate
  whose signature S1 satisfies another candidate's signature S2 is at least as
  specific. A family whose own signature is a candidate's signature therefore always
  selects that candidate, so programs that select today keep their selection.
  Equivalent signatures tie, and the tie is `E_SPECIALIZATION_AMBIGUOUS`.

**Result contracts.** `module M[sig]: Surface[...]` contracts (`expected_surface`) bind
the formal's own parameters from the completed list. That includes a pack formal of S,
bound as a pack (D6).

**Not provable at binding, unchanged.** The supplied family's own `requires` clauses
are still checked when the body's application is selected (`E_NO_SPECIALIZATION` /
`E_TEMPLATE_REQUIREMENT`), exactly as today (section 8).

Worked outcomes, each one a test (`Box[type T]`, `Pair[type T, type U]`,
`Opt[type T, type U=Text]`, `Tuple[...Items]`, `Head[type T, ...Rest]`):

| Formal | Supplied | Result |
|---|---|---|
| `module M[type T]` | `Box` | satisfies |
| `module M[type T]` | `Tuple` | satisfies (`M[X]` → `Tuple[X]`) |
| `module M[type T]` | `Opt` | satisfies (A's extra parameter is defaulted) |
| `module M[type T]` | `Pair` | `E_FAMILY_SIGNATURE` (A's extra parameter has no default) |
| `module M[type T, type U=Text]` | `Tuple` | satisfies (`M[X]` → `Tuple[X, Text]`) |
| `module M[...Xs]` | `Tuple` | satisfies |
| `module M[...Xs]` | `Head` | `E_FAMILY_SIGNATURE` (`M[]` is not accepted by `Head`) |
| `module M[type T, ...Xs]` | `Head` | satisfies |
| `module M[...Xs]` | `Box` | `E_FAMILY_SIGNATURE` (no pack) |
| `module M[target T]` | `Box` | `E_FAMILY_SIGNATURE` (kind) |
| `module M[module G[type T]]` | `W[module G[type T, type U]]` | `E_FAMILY_SIGNATURE` (nested, reversed: `G[type T]` does not satisfy `G[type T, type U]`) |
| `module M[module G[type T, type U]]` | `W[module G[type T]]` | `E_FAMILY_SIGNATURE` (nested, reversed: `G[type T, type U]` does not satisfy `G[type T]`) |
| `module M[module G[...Xs]]` | `W[module G[type T]]` | satisfies (`G[...Xs]` satisfies `G[type T]`) |

### H3. Classification algorithm by syntax shape (makes the amendment executable)

The amendment says each element is classified by evaluation or resolution. The
concrete dispatch, used identically by both routes:

| Element syntax | Formation | Result |
|---|---|---|
| Union `A \| B`, `optional T`, `optional[T]` | `resolve_type(..., 'argument')` | type entity |
| Reference spine with member and bracket steps only | `resolve_reference(..., 'argument')`, dereference aliases; each bracket step dispatched on its receiver (below) | category of the resolved entity: type, constant value, module, bound module, family, component, concept application value, etc. |
| Reference spine containing a call step `(...)` | none | `E_PACK_ELEMENT_RUNTIME` (no runtime execution) |
| `Pattern...[I]` | indexing (D5) | the selected element, with its existing classification |
| Any other expression (literals, list literals, operators, `supports`/`evaluate`) | `resolve_constant(..., expected=None)` | constant value with its own type |
| A nested `Pattern...` | expansion (D3) | spliced elements, each already classified |

Bracket steps. Since the square-bracket switch, application and indexing share one
syntax, so the shape alone no longer separates them. Each bracket step is resolved
through its receiver, left to right, exactly as the accepted switch does elsewhere:

- **Template family:** an application, classified by its selected result.
- **Compile-time constant list:** constant indexing (H6). The element is the selected
  list element, a constant value. If the index is not a compile-time constant, the
  element gives `E_PACK_ELEMENT_RUNTIME`.
- **Any other indexable value** (a runtime list, a catalogue): runtime indexing, so
  the element gives `E_PACK_ELEMENT_RUNTIME`.
- **Pending receiver:** the element stays pending with its syntax and environment. It is
  classified once the receiver is bound and is never guessed in the meantime.

The `'argument'` purpose is chosen because it already suppresses the implicit
default application performed for `'instantiate'`/`'inherit'`/`'type'` (in
`resolve_reference.omitted`). An unapplied family therefore stays a family.

### H4. Recursion depth (RustResolver-ImplementationPlan-DRAFT.md, R4)

Variadic templates loop by recursion, so instantiation depth equals pack length.
Probing the Python resolver showed depth limits (12 and 32), crashes, quadratic cost
and two correctness errors (findings in ResolverDepthAndPerformance-Plan-DRAFT.md
section 1). Operator decision (31 October 2026): the resolver is redeveloped in Rust,
with variadic from the first commit. Depth is governed by that plan's R4:
- one `--max-template-depth N` setting (default 2\*\*16 = 65,536, operator decision of
  30 October 2026) replacing every existing limit;
- resolution on a thread sized from the limit, with a depth counter that reports the
  budget diagnostic before the stack can run out;
- cycle detection by instance identity.

Cost is governed by its R1 (no quadratic algorithms) and R2 (complexity tests).

Variadic-specific requirements within that design:
- **Budget sharing.** One depth budget is shared across capture, alias expansion and
  nested applications, and is never reset per element (amendment).
- **Flat packs.** Capture is iterative over elements. A flat pack of 65,536 elements is
  captured and forwarded without recursing per element.
- **Pack-driven depth tests.** Peeling recursion (`Pairs`, `FieldsFrom`) at 2, 40,
  1,000 and 65,536 levels, meeting R2's linearity check.

### H5. Every templatable kind and both routes

Pack services apply to modules, worlds, builds, deployments, types, intents,
records, traits, values, recipes, profiles, general aliases, concepts and
module-family formal headers, through the shared owners. An unsupported route is an
acceptance failure, not a skip. Expansion sites include every template `bracket_arguments`
position: references, `create`, `inherits` base specs, alias targets, field types,
guards and specialization patterns.

### H6. Compile-time constant list indexing (found in `values/evaluator`)

Operator decision (31 October 2026): **add list indexing to the constant-evaluation
whitelist.** This closes the item the square-bracket switch left outside the
whitelist (SquareBracketTemplates-Verdict.md; TEMPLATES.md). Without it, H3 would reject
`Limits[0]` as runtime even when `Limits` is a known constant.

The rule is language-wide, not pack-only. There is one constant evaluator, shared by
both routes, and it serves value template arguments, `requires` clauses and guards,
concept clauses and pack elements. `xs[i]` is a compile-time constant in all of them
or in none. A pack-only rule would accept `Tuple[Limits[0]]` but reject
`F[Limits[0]]` for `module F[value N: Integer]`.

**Evaluation.** In a constant context, a bracket step is decided by its receiver,
left to right, as in H3:

- template family: application, as today;
- a receiver that evaluates to a constant list: indexing;
- a known string receiver: `E_CONSTANT_OPERAND_TYPE` (D-18, 1 November 2026);
- other receivers: the appropriate existing outcome, with pending only where
  unknown information is needed to determine it (D-17).

**Rules.**
1. **Lists only.** The receiver must be a `list` constant. Strings are not indexable
   (there is no character type); they report `E_CONSTANT_OPERAND_TYPE` (D-18).
   Catalogues have no compile-time constant form.
2. **Index type.** The index must be a compile-time Integer constant. Any other type is
   `E_INDEX_TYPE`, the code runtime list indexing already uses.
3. **Range.** 0-based. A negative or out-of-range index is `E_CONSTANT_INVALID_VALUE`,
   with no counting from the end. This matches `Args...[I]` (D5).
4. **Exactly one index.** `xs[]` is `E_INDEX_EMPTY` (D1) and `xs[0, 1]` is `E_ARITY`,
   in constant and runtime contexts. Empty indexing is new syntax; the old
   runtime arity check is not an existing-program compatibility exception (D-18).
5. **Result.** The selected element, with the list's element type, checked against
   any expected type as usual. Chained indexing (`m[0][1]`) works.
6. **Dependence.** Report a failure already determined by known operands now,
   classifying hard versus soft by its decisive evidence and boundary. Otherwise,
   when an unknown list or index is needed, retain a pending result and recheck
   after binding (D-17, 1 November 2026). Dependence comes only from the operand
   properties that decide the result; `expression_dependence` visits bracket arguments.
7. **Failure boundary.** The existing rule applies: an index failure caused by a
   substituted argument during immediate substitution rejects that candidate
   (`can_reject`). Otherwise it is a hard error.
8. **Identity.** The result is an ordinary constant, so `F[Limits[0]]` and `F[10]` are
   the same instance. There is no new identity kind.
9. **Runtime agreement.** Compile-time and runtime list indexing must agree on 0-based
   positions and on rejecting negative indexes. Phase 0 confirms the runtime rule in
   the backends. Any disagreement is a blocking finding before Gate A, not something
   to work around.

*Changed existing behavior.* Programs that index a constant list in a constant context
currently fail with `E_CONSTANT_UNSUPPORTED` ("nested application needs binder
resolution") or `E_CONSTANT_RUNTIME`. Under H6 they are accepted. No accepted program
changes meaning. TEMPLATES.md's whitelist paragraph is updated (Phase 8).

## 3. Pack-specific diagnostics

New codes, each positioned at the offending token or element, with notes for the formal
and the element's origin: `E_PACK_POSITION`, `E_PACK_MULTIPLE`,
`E_PACK_PUBLIC`, `E_PACK_UNEXPANDED`, `E_EXPANSION_NOT_PACK`, `E_PACK_NESTED_EXPANSION`,
`E_PACK_EXPANSION_CONTEXT`, `E_PACK_PATTERN`, `E_PACK_LENGTH_MISMATCH`,
`E_PACK_ELEMENT_RUNTIME`, `E_PACK_ELEMENT_UNTYPED`, `E_PACK_INDEX`, and
`E_INDEX_EMPTY` (empty brackets on an indexable value, D1). Misplaced `...` and a spaced
`... [` are parse errors with the existing positioned syntax diagnostics.

Reused unchanged: `E_ARITY`, `E_ARGUMENT_KIND`, `E_CONSTRAINT`, `E_CONSTANT_*`
(including `E_CONSTANT_INVALID_VALUE` for an out-of-range constant index, H6),
`E_INDEX_TYPE` (non-Integer constant index, H6),
`E_FAMILY_SIGNATURE`, `E_NO_SPECIALIZATION` (with retained rejection evidence),
`E_SPECIALIZATION_AMBIGUOUS`, `E_TEMPLATE_REQUIREMENT`, the alias/concept cycle and
budget diagnostics. For existing programs, the Rust resolver produces the same codes and positions as
the Python reference (Rust plan R3).

## 4. Implementation plan

Expected editable components once implementation is authorized:

- `garns/grammar.lark`, the generated `native/parser/table.json`, and the native
  runtime if the lexer needs it;
- `garns/cst.py`;
- the shared `frontend/template_core.py` and `substitution_context.py`;
- the shared constant evaluator `values/evaluator.py` and `frontend/constant_values.py`
  (H6);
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
- (Superseded: depth and cost are handled by the Rust plan's R1, R2 and R4.)
- Confirm the backends' runtime list-indexing rule (0-based, negative rejected) for H6
  rule 9, citing the code. Record any disagreement as a blocking finding.
- Scan the corpus and tests for family formals that declare defaults, and record each
  program whose meaning changes under H2 completion (formal default wins).

**Phase 1 — Grammar and CST.**
- Apply the D1 grammar. Regenerate the table with `tools/generate_native_parser.py`
  and rebuild the native wheel.
- Confirm strict zero conflicts and record the new rule count in LALR-CST-Contract.md.
- Add CST roles `pack_parameter`, `pack_expansion` and `pack_index`, and allow an empty
  `bracket_arguments`.
- Add `ReferenceStep(kind='pack_index')` next to the existing `kind='bracket'` step.
  Update `reference_spine` consumers so neither an expansion nor a pack index is ever
  mistaken for a member or bracket step.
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
- H2: add the shared `satisfies(signature, family)` relation to `template_core`, with
  nested reversal. Use it in `match_family`, `structural`, family-kind pattern
  variables and specialization ordering. Complete family-formal applications against
  the formal's signature before passing them to the supplied family, and let
  `expected_surface` bind from the completed list.
- Deferral through `_dependent_application`, concept clauses with packs, and alias
  forwarding.
- Pack capture, expansion and peeling follow the Rust plan's depth design (R4).

**Phase 5 — Candidate route.**
- `PackValue`/`DependentPack`, `argument_kind`, `check_kind`, `bind`, `deduce`, `match`,
  `subsumes` and `substitute_environment`, all through the shared core.
- H2: replace the kinds-only family check with the shared `satisfies` relation,
  implement family-parameter application (removing the "not yet supported"
  failure), apply completion against the formal's defaults, and support nested
  family constraints.
- The same diagnostics and the same H4 depth mechanism as the promoted route.

**Phase 6 — Indexing and builtins.**
- One shared indexing operation in the shared core (D5).
- `Pattern...[I]` resolves through it in both routes.
- `pack_length` and `pack_element` go into both routes' builtin tables, as thin entry
  points onto the same operation.
- Receiver dispatch for empty brackets (`E_INDEX_EMPTY`) and for `...` inside an index
  bracket (D1/D3).
- H6: in the constant evaluator's extension, dispatch each bracket step on its
  receiver; index constant lists under H6's rules; carry dependence from both operands.
  Both routes reach it through the one evaluator, so neither route owns its own copy.

**Phase 7 — Graph API.**
- Add the `Pack` view. Make `bindings`/`arguments` pack-aware, and update the
  `template_requirements` reconstruction.
- Make analysis output pack-aware.

**Phase 8 — Documentation.**
- TEMPLATES.md "Variadic parameters": syntax, binding, classification, consumption
  and the H1 divergence, expansion, ordering, builtins, limits and graph views.
- Grammar quick reference, CST contract and graph API docs.
- Update the draft's open-decision list to point to the approved rules.
- TEMPLATES.md constant-evaluation whitelist: replace "does not add compile-time
  indexing" with the H6 rule.

## 5. Acceptance evidence

Every case in the draft's "Minimum acceptance examples" and "Amendment-specific
closure cases" lists is required. The cases below are added by this plan's closing
rules. Each must run in **both routes** wherever the route supports the construct,
with matching diagnostics.

### 5.1 Grammar

- Accepted forms:
  - `F[]`;
  - `[...Args]` headers;
  - `Args...`, `... Args`, `Args ...`, `Args...]`;
  - `Args...[0]` in an argument list and in an `evaluate(...)` expression;
  - `Box[Args]...[0]`;
  - `C[N > 0]` inside an expansion pattern, and `A | Args...`.
- Unaffected forms: `M.enabled` next to `Args...`, and `.*` imports.
- `Typed[[]]` and nested list literals `[[1, 2]]` still parse as before.
- Parse errors: `Args... [0]` (spaced), and `...` in a call, list literal or record
  body.
- Parse-time and semantic outcomes: a pack not last and two packs fail exactly as
  D1–D3 state.
- Strict conflict-free grammar; byte-identical Python/native CST.

### 5.2 Expansion

- Direct, elementwise and zipped expansion with empty, one-element and many-element
  packs.
- Concatenation `A..., Integer, B...`.
- Length mismatch: concrete → hard; pending → pending, then rechecked.
- Every error from D3's restriction list.
- Receiver dispatch of a bracket containing `...`:
  - family receiver → accepted;
  - indexable value (`xs[Args...]`) → `E_PACK_EXPANSION_CONTEXT`;
  - pending receiver → pending, then rechecked after binding.
- `F[]`: on a family, a defaulted, a required (`E_ARITY`) and a variadic family; on an
  indexable value, `E_INDEX_EMPTY`; with a pending receiver, pending.
- `F` and `F[]` keep distinct identities.

### 5.3 Ordering

- The seven D4 table rows.
- Nested sequence patterns `F[Box[H, T...]]`.
- Several specialization packs: `specialize[...A, ...B] module F[Tuple[A...], Tuple[B...]]`
  with empty, one-element and many-element bindings for each, independently. Also
  the same pack variable in two sequences (equality), a declared pack that occurs in
  no sequence (unused-capture error), and `F[A..., B...]` / `Tuple[A..., Integer]` in a
  pattern (`E_PACK_PATTERN`).
- Repeated pack-variable equality.
- Duplicate-pattern registration via sequence subsumption.

### 5.4 Indexing and builtins

- `pack_length` in a family guard and a local guard.
- `Args...[I]` and `pack_element[I, Args...]` return the same type, value, family and
  bound-module elements. Cross-form tests compare result identity, diagnostics and
  pending state for every index case.
- `Box[Args]...[0]`, indexing a zipped multi-pack pattern, and length mismatch before
  indexing.
- `pack_element[I, Integer, Rest...]` over a concatenation.
- `Args...[0]...` and `...[0]` on a pattern with no pack: both `E_EXPANSION_NOT_PACK`.
- Non-Integer index and out-of-range index: explicit (hard) and inside an immediate
  substitution (nonviable).
- `Args...[0]` is not an unexpanded use.
- Builtins shadowed by a user declaration, while `...[` keeps working.
- H6 constant list indexing, in both routes and in every constant context: value
  template argument, `requires` clause, guard, concept clause and pack element.
  Each context covers:
  - first, last and chained (`m[0][1]`) index;
  - negative and out-of-range (`E_CONSTANT_INVALID_VALUE`), Text index (`E_INDEX_TYPE`),
    `xs[]` (`E_INDEX_EMPTY`) and `xs[0, 1]` (`E_ARITY`);
  - each error explicit (hard) and inside immediate substitution (nonviable);
  - pending list and pending index stay pending, then resolve;
  - the element type checked against an expected type (`E_CONSTANT_OPERAND_TYPE` on
    mismatch);
  - a runtime list or catalogue receiver in a pack element stays
    `E_PACK_ELEMENT_RUNTIME`; a string receiver is rejected.
- `F[Limits[0]]` and `F[10]` are the same instance.

### 5.5 Representation and graph

- Pending pack never treated as empty; arity hard-versus-pending per D6.
- Identity: empty versus unbound; repeated elements.
- `Pack` views from `bindings`/`arguments`; `template_requirements` on variadic
  specializations.

### 5.6 Consumption

- The H1 family-in-pack-to-module mismatch next to the unchanged scalar auto-apply.
- Every H2 worked row, in both routes.
- H2 completion: `M[Boolean]` through `module M[type T, type U=Text]` gives
  `Pair[Boolean, Text]` for `Pair[type T, type U=Integer]`, and gives `Tuple[Boolean, Text]`
  for `Tuple`; also with a pending expansion `M[Xs...]`, where completion waits for the
  length.
- A body writing beyond the formal's signature (`M[Text, Text]` against
  `module M[type T]`) is `E_ARITY` even when the supplied family would accept it.
- H2 ordering: `specialize[module N[type T]] X[N]` with `specialize[module N[...Xs]] X[N]`.
  `Box` selects the first, `Tuple` selects the second (more specific), and two
  equivalent signatures are `E_SPECIALIZATION_AMBIGUOUS`.
- A family-kind pattern variable whose signature the family does not satisfy is not
  viable (retained rejection evidence).
- A supplied family's failing `requires` clause is still reported at selection.
- `structural` surface checks with family-kinded requirements use `satisfies`.
- D8 intent consumption: success, `E_CONSTRAINT` and an unsupported constraint giving a
  hard `E_CONSTANT_UNSUPPORTED`.
- The D7 `Typed[[]].V` route next to the untyped-empty-list error.

### 5.7 Limits

The depth setting and its general tests belong to the Rust plan (R4). Variadic adds:
- pack-peeling recursion (`Pairs`, `FieldsFrom`) at 2, 40, 1,000 and 65,536 levels,
  meeting the Rust plan's R2 linearity check; 65,537 gives the positioned budget
  diagnostic;
- one budget shared across capture, alias expansion and nested applications, never
  reset per element;
- a 65,536-element flat pack captured and forwarded without per-element recursion.

### 5.8 Elaboration seam

A fixture equivalent to Elaboration-DRAFT.md's `FieldsFrom`, using only variadic
features, without `include` or computed names. A `module First` formal consumes
`Field["id", Integer]` bound-module elements, `First.Name` and `First.Item` resolve,
and recursion ends at `[]`. This shows that variadics supplies everything elaboration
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
| More than one pack in a primary or family-formal header | `E_PACK_MULTIPLE` | Positional binding would be ambiguous. (Specialization headers may declare several; D2.) |
| Two pack tails in one pattern sequence, or a tail that is not last | `E_PACK_PATTERN` | The split point is not deducible. |
| Pack default | Parse error: the grammar has no default for a pack formal (amended 1 November 2026, D-10; `E_PACK_DEFAULT` dropped) | An empty pack is already the "nothing supplied" case. |
| `public ...Args` | `E_PACK_PUBLIC` | Packs are not members; index with `Args...[I]`. |
| Re-expanding a pack inside an already expanded pattern | `E_PACK_NESTED_EXPANSION` | The meaning (Cartesian or nested) is not first-order. |
| Elementwise pattern in a specialization pattern | `E_PACK_PATTERN` | Not deducible by first-order matching. |
| Expansion outside bracket arguments (calls, list literals, bodies, expressions) | Parse error | Packs are compile-time argument sequences only. |
| Expansion inside an index bracket (`xs[Args...]`) | `E_PACK_EXPANSION_CONTEXT` | Only template applications take argument sequences. |
| Whitespace inside `...[` | Parse error | Keeps expansion and indexing conflict-free (D1). |
| Fold expressions | No syntax exists (ordinary parse error) | Covered by recursion and `pack_length`. |
| Runtime variadic functions/predicates; packs in function parameters | No syntax exists | Draft boundary: functions do not gain template headers. |
| Named template arguments, skip markers | No syntax exists | Draft defaults rule. |
| Qualifier / type-ascription syntax | No syntax exists | D7. |
| Proving constraint implication beyond token identity (family signatures) | `E_FAMILY_SIGNATURE` | H2 rule 3: today's conservative proof is kept. |

## 8. Unchanged existing behavior that packs inherit

- Compile-time evaluation scope: no runtime execution, and no arbitrary intent-predicate
  evaluation (D8).
- Failure boundaries: hard explicit-argument errors; causal-context rejection only in
  immediate substitution; selected-body hard barrier; ambiguity, cycles and budgets
  are never mismatches.
- Requirements: candidate-local `requires`, primary-only `requires all`, filtering before
  ordering, no condition-strength ranking.
- Specialization ownership by the family's source package; aliases do not transfer it.
- A supplied family's own `requires` clauses are checked at selection, not when the
  family is bound to a family formal (H2).
- Separate creations stay separate instances; authored ASTs are shared and immutable.
