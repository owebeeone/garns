# Rust resolver causal contract

Status: **ACCEPTED at Checkpoint 1, 1 November 2026, 05:21 AEDT** (operator decision in RustResolver-DecisionRequests.md): the enumerated table and its frozen count of 186 rows, the decision-record schema (section 6) and the Stage 3 slice list (section 7). The cells land as a dated amendment; a cell that conflicts with an approved rule becomes a decision request. Drafted under Stage 1.3 of [the continuation instructions, revision 2](RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md) by the session that drafted revision 2; the Stage 2-4 code is written by separate implementer agents.

## 1. Principle

Only an actual-argument-dependent failure in an allowed immediate context may reject a candidate (P0-1 rule 1, RustResolver-Phase0-Log.md 161-167; VariadicTemplates-ImplementationPlan-DRAFT.md 847-849). Independent errors, reached selected-body errors, ambiguity, cycles, resource failures and unsupported semantic services keep their hard behavior. Mandatory independent-sibling validation still applies after a dependent failure (VariadicTemplates-DRAFT.md 329-331). Definition-time impossibility from declared kinds, arity or deducibility is an error where written (P0-1 rules 1 and 4). A closed-false guard is an ordinary candidate filter (D-20, operator decision 1 November 2026); selected-body duplicate rule 3 remains selection-time (D-26).

The open question this contract answers is not the principle but the procedure: which operation, which property of an input and which nesting of probes decide hard versus soft, construct by construct (second review P1-1).

## 2. Vocabulary

| Term | Meaning |
|---|---|
| Immediate context | An interface opened for one candidate's substitution (`Substitution::interface`, `uses.rs:633-638`); its token marks causes that may reject that candidate |
| Body barrier | A selected definition body (`Substitution::body`, `uses.rs:639-643`); it hides the caller's token, so failures inside are hard unless a new probe opens its own context |
| Use evidence | The tokens an argument's property depends on, kept per use, never in semantic identity (`uses.rs:42-59`) |
| Facet | Which property of an input a decision read: value, kind, type, validity, shape or member. An implementation vocabulary, not a language axiom |
| Decisive failure | The one failure that justifies a candidate's rejection; earlier successful or unused operands are not part of it |
| Rejection stage | Pattern, admission, non-deduced replay, guard, or the primary requirement |

## 3. Enumerated table

Enumerated on 1 November 2026 at 03:50 AEDT, before any cell is filled. **186 rows**: 133 Gate A ledger rows that involve candidate rejection, pending behavior or a failure boundary (selected by closing stage 3 or 5, a non-empty pending field, or those terms in the item or expected outcome), 20 fail-closed seams, and 33 diagnostic-code decisions at 32 distinct sites (`source_binding.rs:278` both matches a message and rewrites a code). The row count freezes at Checkpoint 1 and changes only by a dated operator decision.

Each row's cells are the columns revision 2 names: the operation and property inspected; the semantic outcome; the permitted source of dependence and a contrasting closed case; the boundary and diagnostic origin; the effect of repeated calls, caller changes and pending-to-concrete binding; the controlling rule and test; and the reference observation from the Stage 1.2 capture. The cells of all 186 rows are in [RustResolver-CausalContract-Cells.md](RustResolver-CausalContract-Cells.md), a dated amendment assembled on 1 November 2026 at about 05:35 AEDT after Checkpoint 1; the 90 conflicts its agents raised are listed there and were filed as grouped requests D-14 through D-27, now decided by the qualified G6AU amendment. The G6AU amendment below applies the operator's D-12 through D-27 decisions; it supersedes conflicting historical cell text. T-S21 is now one added row, with cells in the dated amendment to the cells document.

### 3.1 Ledger rows

| Table row | Ledger row | Closing stage | Subject |
|---|---|---|---|
| T-L001 | P3-001 | 3 | F1: a provably inapplicable candidate must not soften an independent E_MEMBER |
| T-L002 | P3-003 | 2 | F3: a fixed family-signature decision is type evidence, not value evidence |
| T-L003 | P3-004 | 3 | No candidates, one rejection, several rejections, one viable, several viable with a unique winner, ambiguity, no implementation |
| T-L004 | P3-005 | 3 | Decisive supplied input versus decisive closed input with an unused supplied sibling; fixed declared type or signature versus varying value |
| T-L005 | P3-006 | 3 | Adding, removing or reordering an inapplicable candidate, or replacing an unused argument, changes no unrelated hard or soft classification |
| T-L006 | P3-007 | 3 | Written scalar or default versus formed captured element; empty, one and many-element packs; shared tails; nested constructor captures |
| T-L007 | P3-008 | 3 | Non-deduced success, mismatch, pending and hard body failure; deferred applications, expansions, family completion and indexing rechecked when concrete |
| T-L008 | P3-009 | 3 | Same semantic instance through distinct callers, soft then hard and hard then soft, warm and cold, distinct capture sites, nested contexts |
| T-L009 | P3-010 | 3 | Selected-body errors, ambiguity, cycles, budget exhaustion and unsupported services stay hard; failed work never becomes a cached success |
| T-L010 | P3-011 | 2 | F1 containment: the two-candidate F1 variant and its permutation no longer resolve silently |
| T-L011 | P3-013 | 2 | One definition owns the rejection-code lists, hard codes, code-to-facet selections and the untyped-empty-list condition |
| T-L012 | P3-014 | 5 | Contextual replay of the record parts accepted at Checkpoint 1 matches the reference |
| T-L013 | P3-020 | 6 | Ambiguity checking is pairwise among matching candidates only: documented exception bounded by their number |
| T-L014 | P3-034 | 6 | Cycle detection uses instance identity: a request already in progress is a cycle |
| T-L015 | P3-039 | 6 | A / Args... expands the union pattern A / Args once per element |
| T-L016 | P3-041 | 6 | Direct expansion Args... with empty, one-element and many-element packs |
| T-L017 | P3-042 | 6 | Elementwise expansion Box[Args]... with empty, one-element and many-element packs |
| T-L018 | P3-043 | 6 | Zipped expansion Pair[Ks, Vs]... with empty, one-element and many-element packs |
| T-L019 | P3-044 | 6 | Concatenation A..., Integer, B... of several expansions in one argument list |
| T-L020 | P3-045 | 6 | A concrete pack length mismatch in a zip is a hard error |
| T-L021 | P3-046 | 6 | A pending pack length keeps the expansion pending, then it is rechecked after binding |
| T-L022 | P3-052 | 6 | Receiver dispatch: an indexable value xs[Args...] gives E_PACK_EXPANSION_CONTEXT |
| T-L023 | P3-053 | 6 | Receiver dispatch: a pending receiver stays pending, then is rechecked after binding |
| T-L024 | P3-058 | 6 | F[] with a pending receiver stays pending |
| T-L025 | P3-060 | 6 | D4 row 1: [T, Rest...] vs [T, U] on [A, B] selects [T, U] |
| T-L026 | P3-061 | 6 | D4 row 2: [T, Rest...] vs [Integer, Rest...] on [Integer, B] selects [Integer, Rest...] |
| T-L027 | P3-062 | 6 | D4 row 3: [Integer, Rest...] vs [T, U] on [Integer, Text] is ambiguous |
| T-L028 | P3-064 | 6 | D4 row 5: [T, Label, Rest...] vs [T, Rest...] on [A, "x"] selects the longer prefix |
| T-L029 | P3-065 | 6 | D4 row 6: [Tuple[A...], Tuple[B...]] vs [Tuple[A...], Tuple[Integer, B...]] selects the second |
| T-L030 | P3-066 | 6 | D4 row 7: [Tuple[Integer, A...], Tuple[B...]] vs [Tuple[A...], Tuple[Integer, B...]] is ambiguous |
| T-L031 | P3-067 | 6 | Nested sequence patterns F[Box[H, T...]] |
| T-L032 | P3-068 | 6 | Several specialization packs with independent empty, one and many bindings each |
| T-L033 | P3-069 | 6 | Same pack variable in two sequences binds only equal sequences |
| T-L034 | P3-072 | 6 | Repeated pack-variable equality: same length and pairwise-equal identity |
| T-L035 | P3-074 | 6 | Seam for 734: pack_length is an exact IntegerValue usable in value positions |
| T-L036 | P3-075 | 6 | Args...[I] and pack_element[I, Args...] return the same type, value, family and bound-module elements |
| T-L037 | P3-076 | 6 | Cross-form tests compare result identity, diagnostics and pending state for every index case |
| T-L038 | P3-077 | 6 | Box[Args]...[0] indexes the elementwise expansion |
| T-L039 | P3-078 | 6 | Indexing a zipped multi-pack pattern |
| T-L040 | P3-079 | 6 | Length mismatch is reported before indexing a zipped pattern |
| T-L041 | P3-080 | 6 | pack_element[I, Integer, Rest...] over a concatenation |
| T-L042 | P3-082 | 6 | Non-Integer and out-of-range index at an explicit site are hard E_PACK_INDEX |
| T-L043 | P3-083 | 3 | Index failure inside an immediate substitution makes the candidate nonviable (Phase 3 seam) |
| T-L044 | P3-086 | 6 | H6 value template argument: first, last and chained index, including pattern value positions |
| T-L045 | P3-087 | 6 | H6 value template argument: index errors at an explicit site are hard |
| T-L046 | P3-088 | 3 | H6 value template argument: dependent index error during immediate substitution is nonviable |
| T-L047 | P3-089 | 6 | H6 value template argument: pending list and pending index stay pending, then resolve |
| T-L048 | P3-091 | 6 | H6 value template argument: a string receiver is rejected |
| T-L049 | P3-092 | 6 | H6 pack element: first, last and chained index, including pattern positions |
| T-L050 | P3-093 | 6 | H6 pack element: index errors at an explicit site are hard |
| T-L051 | P3-094 | 3 | H6 pack element: dependent index error during immediate substitution is nonviable |
| T-L052 | P3-095 | 6 | H6 pack element: pending list and index stay pending, then resolve |
| T-L053 | P3-097 | 6 | H6 pack element: runtime list or catalogue receiver gives E_PACK_ELEMENT_RUNTIME; string receiver rejected |
| T-L054 | P3-099 | 6 | Pending pack never treated as empty: an unknown-length pack keeps every consumer pending. |
| T-L055 | P3-100 | 6 | Unknown-length expansion arity: excess explicit fixed actuals are hard E_ARITY at declaration; otherwise pending. |
| T-L056 | P3-101 | 6 | Identity: an empty pack ('pack', ()) differs from an omitted or unbound pack formal. |
| T-L057 | P3-103 | 6 | Scalar Uses[Store] auto-applies; Store forwarded in a pack is hard E_ARGUMENT_KIND; Store[] forwards. |
| T-L058 | P3-104 | 6 | Hard H1 mismatch message names the family, suggests Store[], and notes the element's capture site. |
| T-L059 | P3-105 | 3 | Deduction: module M candidate nonviable for captured Store; family-formal candidate selected. |
| T-L060 | P3-109 | 6 | H2 worked row: module M[type T] with Pair is E_FAMILY_SIGNATURE (extra parameter has no default). |
| T-L061 | P3-112 | 6 | H2 worked row: module M[...Xs] with Head is E_FAMILY_SIGNATURE (Head rejects M[]). |
| T-L062 | P3-114 | 6 | H2 worked row: module M[...Xs] with Box is E_FAMILY_SIGNATURE (no pack). |
| T-L063 | P3-115 | 6 | H2 worked row: module M[target T] with Box is E_FAMILY_SIGNATURE (kind). |
| T-L064 | P3-116 | 6 | H2 worked row: M[module G[type T]] with W[module G[type T, type U]] is E_FAMILY_SIGNATURE (nested, reversed). |
| T-L065 | P3-117 | 6 | H2 worked row: M[module G[type T, type U]] with W[module G[type T]] is E_FAMILY_SIGNATURE (nested, reversed). |
| T-L066 | P3-121 | 6 | Completion with pending M[Xs...] waits for the length, then completes and checks arity. |
| T-L067 | P3-122 | 6 | Body M[Text, Text] against module M[type T] is E_ARITY even when the supplied family accepts it. |
| T-L068 | P3-123 | 6 | H2 ordering: Box selects specialize[module N[type T]]; Tuple selects the more specific N[...Xs] candidate. |
| T-L069 | P3-124 | 6 | H2 ordering: two equivalent family-pattern signatures tie with E_SPECIALIZATION_AMBIGUOUS. |
| T-L070 | P3-125 | 3 | Family pattern variable whose signature the family does not satisfy is nonviable, with retained rejection evidence. |
| T-L071 | P3-127 | 6 | structural surface checks with family-kinded requirements use the satisfies relation. |
| T-L072 | P3-129 | 6 | D8 intent consumption: a non-satisfying pack element gives E_CONSTRAINT exactly as the scalar. |
| T-L073 | P3-130 | 6 | D8 fail-closed: unsupported constraint on a consumed element is hard E_CONSTANT_UNSUPPORTED, never the base scalar type. |
| T-L074 | P3-131 | 6 | Untyped empty list as a pack element is E_PACK_ELEMENT_UNTYPED. |
| T-L075 | P3-139 | 6 | E_PACK_MULTIPLE: a second pack in a primary or family-formal header, with a note for the first |
| T-L076 | P3-145 | 6 | E_PACK_EXPANSION_CONTEXT: expansion inside a bracket whose receiver is an indexable value |
| T-L077 | P3-147 | 6 | E_PACK_LENGTH_MISMATCH: packs zipped in one pattern have different concrete lengths |
| T-L078 | P3-148 | 6 | E_PACK_ELEMENT_RUNTIME: pack element needing runtime (call step, runtime list or catalogue, non-constant index) |
| T-L079 | P3-150 | 6 | E_PACK_INDEX: non-Integer, negative or out-of-range index in ...[I] or pack_element |
| T-L080 | P3-151 | 6 | E_INDEX_EMPTY: empty brackets on an indexable value |
| T-L081 | P3-152 | 3 | E_NO_SPECIALIZATION is reused with retained rejection evidence |
| T-L082 | P3-160 | 6 | Expansion inside an index bracket (xs[Args...]) gives E_PACK_EXPANSION_CONTEXT |
| T-L083 | P3-162 | 6 | Compile-time scope: template arguments and pack elements never run runtime code |
| T-L084 | P3-163 | 6 | No arbitrary intent-predicate evaluation: unsupported constraints on pack consumption fail closed like scalars |
| T-L085 | P3-164 | 3 | Errors in explicitly written arguments stay hard, never candidate rejection |
| T-L086 | P3-165 | 3 | Only argument-dependent failures in immediate substitution reject a candidate |
| T-L087 | P3-166 | 3 | Selected-body errors are a hard barrier; no fallback to the primary or another candidate |
| T-L088 | P3-167 | 3 | Ambiguity, cycles and budget exhaustion inside candidate substitution stay hard, never mismatches |
| T-L089 | P3-168 | 3 | Seam: the selection record keeps guard rejections before ranking and ranks by pattern only |
| T-L090 | P3-175 | 6 | Typed unpacking: type, Integer, Boolean, Text and module patterns each consume only their kind |
| T-L091 | P3-178 | 6 | Dependent value elements stay pending, then become concrete values when bound |
| T-L092 | P3-180 | 6 | Forwarding nonempty and empty packs through alias-mediated applications |
| T-L093 | P3-182 | 6 | Pairs odd-length and wrong-kind inputs have no viable specialization |
| T-L094 | P3-183 | 6 | Alternative accepting patterns take inputs another Pairs pattern rejects |
| T-L095 | P3-184 | 6 | Selected-body failure controls: errors inside a selected Pairs body are hard |
| T-L096 | P3-187 | 6 | Repeated pack captures must bind equal sequences |
| T-L097 | P3-188 | 6 | Overlapping patterns order by sequence subsumption; equivalent viable patterns are ambiguous |
| T-L098 | P3-191 | 3 | Seam: ordering ranks only guard-filtered candidates, by pattern subsumption alone |
| T-L099 | P3-192 | 6 | Dependent mismatch before or after an independent invalid explicit element stays hard |
| T-L100 | P3-193 | 3 | Dependent mismatch before or after an independent invalid default stays hard |
| T-L101 | P3-194 | 3 | No leaked captures, applied definitions or references after candidate rejection |
| T-L102 | P3-197 | 6 | Shared authored-AST immutability across instantiation, matching and rejection |
| T-L103 | P3-199 | 6 | Positioned E_ARITY with packs: excess, missing fixed prefix, forwarded excess |
| T-L104 | P3-203 | 6 | Near-scope value shadows outer type, no outer-type fallback; duplicate declarations and inherited/import ambiguities stay positioned errors |
| T-L105 | P3-204 | 6 | Transparent aliases preserve type/value/module/family/component categories; Foo[X] yields its selected category, not AST shape |
| T-L106 | P3-205 | 6 | Unapplied family and its explicit empty application captured together keep distinct bindings, identity, admissible consuming formals |
| T-L107 | P3-206 | 3 | Failing concrete nested application in explicit pack is hard despite outer fallback; dependent one pends, rechecks; barriers, budgets preserved |
| T-L108 | P3-207 | 6 | Untyped versus already-typed empty list: no later candidate retroactively assigns a different canonical element identity |
| T-L109 | P3-208 | 6 | Defaults: all three FixedPrefix applications plus the wrong-kind second actual |
| T-L110 | P3-210 | 3 | Same Text element: pattern rejection versus selected-body forwarding rejection outcomes; unsupported intent admission hard, never base scalar |
| T-L111 | P3-211 | 6 | Audit the complete scalar-versus-captured admission matrix across every admission check. |
| T-L112 | P3-212 | 6 | H1 kind-mismatch diagnostic names the actual family, suggests its empty application, notes the capture site. |
| T-L113 | P3-213 | 6 | Binding errors certain from declared kinds or arity are reported at the declaration, without any use. |
| T-L114 | P3-214 | 6 | Form union and optional type expressions as type entities in template-argument positions. |
| T-L115 | P3-215 | 6 | Runtime call, runtime list and catalogue indexing in a pack element give defined positioned diagnostics. |
| T-L116 | P3-216 | 6 | Filed per-templatable-kind matrix instead of assuming the category mapping proves H5. |
| T-L117 | P3-217 | 6 | General pending-to-concrete rechecking of applications, expansions and indices. |
| T-L118 | P3-218 | 6 | Partial binding and recovery when another expansion or prefix-dependent operand fails. |
| T-L119 | P3-219 | 6 | Explicit coverage of every required pending receiver and default combination. |
| T-L120 | P3-220 | 6 | Complete declaration-time P0-1 rules, including errors in programs with no create or use. |
| T-L121 | P3-221 | 6 | Audit the seven D4 worked ordering rows, each as a test. |
| T-L122 | P3-223 | 3 | Complete template-only speculative-state invariants for rejected candidates. |
| T-L123 | P3-225 | 6 | H2 completion with a pending expansion waits for the length, then completes against the formal. |
| T-L124 | P3-226 | 3 | Close the causal admission and result-contract seams needed by Phase 3 selection consumers. |
| T-L125 | P3-228 | 6 | Complete the D5 cross-form result, diagnostic and pending matrix. |
| T-L126 | P3-229 | 6 | All Phase 3 D5 pending rechecks and immediate-substitution cases. |
| T-L127 | P3-230 | 3 | Pending use-pack recipes for causal expansions, family completion, indices and builtins (Phase 3 seam). |
| T-L128 | P3-232 | 6 | Type and constraint admission coverage for consumed elements, including intent rules and E_CONSTRAINT. |
| T-L129 | P3-234 | 6 | D8 fail-closed: an unsupported receiving constraint gives a positioned hard E_CONSTANT_UNSUPPORTED. |
| T-L130 | P3-238 | 6 | Replay emits the reference's dependent identity for 23 open dependent member results. |
| T-L131 | P3-239 | 6 | Query 6431: identity projection emits only the selected body's identity bindings. |
| T-L132 | P3-240 | 6 | Triage the 35 separately retained setup-diagnostic programs against the reference. |
| T-L133 | P3-242 | 3 | Selection record carries guard decisions for guarded candidates (Phase 3 seam). |

### 3.2 Fail-closed seams

| Table row | Site | Missing service | Owning ledger row |
|---|---|---|---|
| T-S01 | `capture_uses.rs:36` | multiple selected candidates need selection-use recipes | to assign |
| T-S02 | `capture_uses.rs:87` | selected admission decisions need complete use recipes | to assign |
| T-S03 | `capture_uses.rs:172` | failed selected admission needs complete use recipes | to assign |
| T-S04 | `capture_uses.rs:211` | selected structural constraints need admission-use recipes | to assign |
| T-S05 | `capture_uses.rs:276` | selected successful support guards need exact interface proofs | to assign |
| T-S06 | `capture_uses.rs:302` | pending selected conditions need symbolic use selection | to assign |
| T-S07 | `capture_uses.rs:316` | selected admission decisions need complete use recipes | to assign |
| T-S08 | `capture_patterns.rs:136` | non-deduced selected checks need replay-use recipes | to assign |
| T-S09 | `argument_uses.rs:181` | application requires a supported formed family | to assign |
| T-S10 | `argument_uses.rs:241` | pending causal applications need captured argument uses | to assign |
| T-S11 | `expansion_uses.rs:97` | pending causal expansions need symbolic use packs | to assign |
| T-S12 | `family_uses.rs:80` | pending family completion needs symbolic use packs | to assign |
| T-S13 | `pack_index_uses.rs:69` | pending pack indices need symbolic use selection | to assign |
| T-S14 | `pack_builtin_uses.rs:150` | pending pack builtins need symbolic use selection | to assign |
| T-S15 | `reference_uses.rs:303` | expression probes need causal operand uses | to assign |
| T-S16 | `reference_uses.rs:341` | runtime calls require semantic expression resolution | to assign |
| T-S17 | `admission.rs:141` | constraint requires semantic admission (D8 fail-closed) | to assign |
| T-S18 | `admission.rs:241` | structural member contract requires semantic admission (D8 fail-closed) | to assign |
| T-S19 | `admission.rs:256` | member requirement needs the condition evaluator | to assign |
| T-S20 | `binding.rs:215` | constraint requires semantic admission (D8 fail-closed) | to assign |
| T-S21 | `capture_uses.rs:34-39` (`capture_recipe`), reached from `argument_uses.rs` `complete_application_use` | primary fallback among several candidates whose receiver or supplied arguments carry evidence: the Stage 2 containment fails closed until slice 1 records the rejection decisions (added at Checkpoint 1 at the request of both Stages 2-4 reviewers, Code P3-1 and State P3-1; D-12 approved 1 November 2026 in G6AU; one added row outside the frozen 186) | P3-011, P3-001 |

### 3.3 Diagnostic-code decisions

| Table row | Site | Decision | Owning ledger row |
|---|---|---|---|
| T-C01 | `uses.rs:676-695` | rejection-permission code set, 17 codes (Substitution::can_reject) | P3-013 |
| T-C02 | `guard_uses.rs:111-130` | copy of the 17-code set (is_primary_guard_failure) | P3-013 |
| T-C03 | `guard_uses.rs:103` | call-site E_TEMPLATE_REQUIREMENT counts as a primary guard failure | P3-013 |
| T-C04 | `specializations.rs:791-800` | 5 admission codes reject a captured candidate; a default's failure stays hard | P3-013 |
| T-C05 | `matching.rs:203` | E_FAMILY_SIGNATURE is a deduction non-match | P3-013 |
| T-C06 | `capture_patterns.rs:93` | E_FAMILY_SIGNATURE is a capture-proof non-match (type facet) | P3-013 |
| T-C07 | `admission.rs:181` | E_MEMBER is a soft structural non-match | P3-013 |
| T-C08 | `admission.rs:192` | E_CONSTRAINT is a soft structural non-match | P3-013 |
| T-C09 | `reference_uses.rs:558-565` | 5 always-hard codes take closed evidence | P3-013 |
| T-C10 | `source_binding.rs:251-257` | code selects kind, type or value evidence for a binding failure | P3-013 |
| T-C11 | `source_binding.rs:532-541` | code selects kind, type or value evidence for an admission failure | P3-013 |
| T-C12 | `index_uses.rs:107-118` | code selects index-type, receiver-type or shape evidence | P3-013 |
| T-C13 | `pack_builtin_uses.rs:90-91` | E_ARITY selects shape evidence | P3-013 |
| T-C14 | `source_binding.rs:418-423` | E_ARITY selects length evidence | P3-013 |
| T-C15 | `source_binding.rs:278-279` | message match 'empty list requires expected element type' | P3-013 |
| T-C16 | `failed_uses.rs:31-32` | message match 'empty list requires expected element type' | P3-013 |
| T-C17 | `failed_uses.rs:143-145` | message match 'empty list requires expected element type' | P3-013 |
| T-C18 | `failed_uses.rs:161-163` | message match 'empty list requires expected element type' | P3-013 |
| T-C19 | `specializations.rs:313-314` | message match defers a dependent empty list | P3-013 |
| T-C20 | `resolve.rs:523-524` | message match defers a dependent empty list | P3-013 |
| T-C21 | `specializations.rs:323` | E_ARGUMENT_KIND is rewritten to E_SPECIALIZATION_KIND | P3-013 |
| T-C22 | `source_binding.rs:278` | E_CONSTANT_INVALID_VALUE is rewritten to E_PACK_ELEMENT_UNTYPED (same site as the message match) | P3-013 |
| T-C23 | `guard_proofs.rs:156` | a cached guard failure must match the diagnostic's code and source | to assign |
| T-C24 | `conditions.rs:128` | evaluator Dependent makes a condition pending | to assign |
| T-C25 | `constants.rs:102` | evaluator Dependent defers a constant | to assign |
| T-C26 | `guard_uses.rs:228` | evaluator Dependent makes a guard pending | to assign |
| T-C27 | `reference_uses.rs:96` | E_CONSTANT_UNSUPPORTED maps to evaluator Unsupported | to assign |
| T-C28 | `reference_uses.rs:883` | evaluator Dependent keeps the failure's proof | to assign |
| T-C29 | `reference_uses.rs:891` | evaluator Unsupported versus token-dependent failure | to assign |
| T-C30 | `value_uses.rs:357-358` | Dependent, or a token-dependent non-Unsupported failure, triggers validity checking | to assign |
| T-C31 | `value_uses.rs:371-372` | Unsupported or an independent failure stays the result | to assign |
| T-C32 | `value_uses.rs:378` | same-code check merges the validity proof | to assign |
| T-C33 | `value_uses.rs:408` | evaluator Dependent defers a value use | to assign |

## 4. One owner for rule lists

The code currently decides rejection permission, hardness and evidence selection in 33 places by matching diagnostic codes, and in six of them by matching the message text "empty list requires expected element type" (inventory in the Stage 0 checkpoint). Two of the lists are copies of one another (`uses.rs:676-695`, `guard_uses.rs:111-130`). A single definition owns all of them:

- the rejection-permission code set (today 17 codes in two copies);
- the admission codes that may reject a captured candidate (today 5, `specializations.rs:791-800`);
- the codes that are always hard (today 5, `reference_uses.rs:558-565`);
- the code-to-facet mapping used when a decision selects evidence by code (`source_binding.rs:251-257`, `532-541`; `index_uses.rs:107-118`; `pack_builtin_uses.rs:90-91`; `source_binding.rs:418-423`);
- the untyped-empty-list condition, which becomes a structured outcome instead of a message match. If that needs a structured error kind from `garns_values`, it is a narrowly required values adapter under R2's scope rules, done only after a concrete failing case.

In Stage 2 the definition reproduces the current lists exactly, with a test that pins each list's contents. Changing any list's contents is a decision recorded against this contract after Checkpoint 1.

## 5. Facets

Keep a distinction when a language rule, a P0-1 decision or a reproduced case requires it, as F3 does for type versus value. Distinguish type from payload, length from element value, and successful validity from failure where a row requires it. A facet that no row ties to an approved rule, and that the Stage 1.2 capture never exercises on existing-language constructs, is filed as a decision request to remove it rather than kept or removed by default.

## 6. Decision-record schema

Operator's proposal, 1 November 2026: record the reasoning behind every selection in Phase 3, so failures carry their own diagnosis. This section names the information; it does not prescribe a public API or a particular Rust enum.

Each memoized selection of an application records:

| Field | Content |
|---|---|
| Application | The interned application term and its primary family |
| Outcome | Primary, selected specialization, pending, no implementation, ambiguity (with the undominated candidates) or hard failure (with its diagnostic origin) |
| Bindings | The selected candidate's captures with the input paths that supplied them |
| Rejections | One entry per candidate rejected by pattern, admission, replay or guard, in registration order; a viable dominated candidate is described by the outcome/ranking facts, not a rejection (D-24) |
| Requirement | Whether the primary requirement was evaluated and its outcome, including a false primary after all registered specializations reject (D-19) |

Each rejection entry records the candidate; the rejecting stage; a reason code from a closed set; the position of the decisive input as an input path or source anchor; and the inputs, as input path and facet pairs, that the decision depended on. Proposed reason codes:

| Stage | Reason codes |
|---|---|
| Pattern | kind mismatch; shape or arity mismatch; value or identity mismatch; family-signature mismatch; repeated capture unequal |
| Admission | kind; constraint; family signature; selected component; result surface |
| Non-deduced replay | replayed value or member mismatch; replay failure with its code |
| Guard | requirement false; requirement failure with its code |
| Primary requirement | primary requirement false |

Rendering to the reference's report entries is Phase 6 work, but the record must be able to produce them without recomputation:

| Reference entry | Source in the record |
|---|---|
| `candidate_rejections` kind `pattern`, reason "specialization pattern does not match" (`garns/frontend/specialization.py:284`) | A pattern-stage rejection |
| Kind `substitution`, reason "candidate requirement is false", "substituted candidate requirement does not match" or the failure's message (`specialization.py:290`, `370`, `378`, `389`) | An admission, replay or guard-stage rejection |
| Kind `requirement`, reason "primary requirement is false" (`specialization.py:398`) | The requirement field |
| `selection_trace` family, selected, file, line and arguments (`specialization.py:416-421`) | Application, outcome and site |
| "no matching implementation for F: reasons" (`specialization.py:401-406`) | Rejections, joined in order |

Phase 3 compares candidate, stage and reason category. The exact reference wording is the Phase 6 row in the Phase 4 ledger's Later phases section, unless the operator moves it into Phase 3.

Cost: one record entry per candidate per memoized selection, with no extra matching pass; counted in the work counters. Records never contain a caller's token, `UseId` or positioned caller diagnostic.

## 7. Stage 3 slices

Proposed default, a closed ordered list. The contract author may propose another closed list with the same row coverage; an alternative structure is acceptable if it meets the same invariants.

| Slice | Scope | Closing rows | Growth generator |
|---|---|---|---|
| 1 | Unguarded matching plus primary fallback: one traversal in `Store::match_at` with an optional path recorder (the `InputPath` interner moved or injected from `Session.guard_proofs`); rejection causes taken from that traversal; the decision record for pattern-stage rejections and fallback | P3-001 (F1); closure cases 1-3 | 64 and 256 inapplicable specializations of one family, each rejected; record entries and pattern steps within 4.5x |
| 2 | Conditions: one cache for condition results and condition proofs under their shared key of node, scope and environment (`resolve.rs:48`; `guard_proofs.rs:46-49`), with shared result/proof caching; guard-stage rejection entries are owned by slice 3 (D-20) | Closure case 6 for guards | The existing guard chain at 256 and 1,024 levels (`probe_sources.rs` `nested_support_guard_proofs_reuse_prior_results_with_linear_work`) |
| 3 | Defaults, admission, non-deduced replay and guards, with admission, replay and guard rejection entries, through retained async/contextual-frame execution under D-28; differential checks remain during migration | Closure cases 4, 5 and 7 | 256 and 1,024 defaulted or admitted formals; 256 and 1,024 non-deduced patterns |

Slice 2 is proposed because the hold names the two condition caches as an unproven cache and boundary combination (RustResolver-Phase3-Log.md 343-346); drop it if no row needs it. Slice 3 is a redesign rather than a refactor.

## 8. Decision requests

Requests D-2 to D-6 are filed with recommendations in RustResolver-DecisionRequests.md. Further conflicts between observed reference behavior and the principle, inconsistencies within the reference, and proposed differences from baseline behavior on existing programs are filed there, grouped by construct and rule.


## 9. G6AU operator amendment, 1 November 2026

D-12 through D-27 are decided in [the decision record](RustResolver-DecisionRequests.md#operator-decisions-and-continuation-in-g6au-1-november-2026). The historical table and cells retain their source observations; the dated rulings govern expectations. Counts are **186 frozen rows plus 1 added row, T-S21**. The 242 frozen Gate A ledger rows and 458 contextual records are unchanged.

- **Authoritative causes:** only the input property that decided the operation supplies dependence. Arity caused by a receiver signature, expanded length or nested argument is distinguished; a generic code cannot erase that origin (D-16). Signature admission reads Type; structural E_CONSTRAINT reads Member, while other constraints keep their own property (D-14, D-21). Unsupported services and reached body failures remain hard.
- **Pending:** diagnose a failure already established by known operands, then classify it by evidence and boundary (D-17). A still-unresolved guard that can change selection keeps it pending; true/false rebinding must re-evaluate without cached winner or ambiguity leakage (D-20). One internal pending constructor is not required if observable behavior agrees.
- **Registration and selection:** D-15 distinguishes identical patterns/signatures with identical normalized guards from merely equivalent signatures; D-19 distinguishes exhausted registered candidates plus a false primary from the primary-only requirement case. D-24 maps an early kind mismatch to the reference's substitution category for comparison without re-running matching. Independent sibling validation is mandatory even where no captured record exercises it.
- **Boundaries:** member aliases pass evidence through; non-alias body barriers and no retry of a selected inner family remain (D-25). Nominal intent incompatibility is supported E_CONSTRAINT, while a genuinely unsupported check remains E_CONSTANT_UNSUPPORTED (D-22). Phase 4 result-surface proofs stay P4-041 and must separate immediate contract mismatch from an error inside the reached body (D-14).
- **Provenance:** preserve the originating actual, capture and forwarding path, formal and declaration anchors now. Phase 6 L-022 completes the shared scalar/captured diagnostic presentation; temporary Phase 3 bracket positions are limitations, not a permanent semantic split (D-23).
- **Scope:** D-26 moves only the named subcases to P4-047, L-052 and L-054. Other cells of the same Phase 3 rows still block Gate A. Retain every affected record and its service classification; do not change the frozen filters or hide unavailable results.

P3-013 still requires all named code tests and rewrites, including T-C03, T-C21 and T-C22, to route through their owner. Evaluator failure-class mappings describe `garns_values` semantics rather than a second rejection policy. T-C23's guard-failure handling belongs to slice 3, not to an additional slice-2 replay. The later D-28 amendment replaces D-3(b)'s production re-run with retained execution; the old run remains a differential oracle during migration only.

## 10. D-28 retained execution amendment, 1 November 2026

The operator approved retained async/contextual-frame execution for slice 3 in place of D-3(b)'s production seeded re-run. [D-28](RustResolver-DecisionRequests.md#d-28-retained-execution-for-stage-3-slice-3-1-november-2026) is the authority; historical cells describing a seeded re-run retain their evidence but take their active mechanism from this amendment. No semantic cell or acceptance population is removed.

1. **One authoritative execution.** Retain and resume the actual continuation and contextual frame across dependency waits. It emits the canonical outcome and cause recipe together. Do not restart completed prefixes to reconstruct a cause, and do not let a comparison run decide the production outcome. Share semantic identities, capture tails and cause recipes; caller evidence, positions and boundary interpretation stay in the per-use layer.
2. **Scheduling preserves semantics.** LIFO scheduling must preserve ordered defaults and all mandatory known-sibling validation. Matching, admission, replay, guard and ranking decisions retain their rules. Under D-20 an outcome-affecting unresolved guard leaves selection pending without entering a definitive winner's body; true/false rebinding must recheck it. Preserve hard selected-body errors and the alias rules.
3. **Waiting is not semantic pending.** `Poll::Pending` is an unfinished retained computation. Semantic pending is a completed result with a concrete-recheck obligation. Only completed outcomes enter the result memo; no scheduler wait, failure or cancellation can become a cached success. Record semantically significant context in query identity, while keeping the current caller's evidence and diagnostic positioning outside canonical facts.
4. **Lifetime and cycles are observable.** Detect cycles through the actual contextual dependency chain and report its diagnostic before stack or executor exhaustion. Retire completed, failed, cancelled and abandoned work reliably; test cleanup and subsequent queries. Shared fan-in must not duplicate semantic evaluation or restart completed parent prefixes.
5. **Migration and acceptance remain measured.** Keep old/new differential checks on each migrated path and closure cases 4, 5 and 7, with direct tests where the old path violates an approved rule. Re-run the production growth generators and count scheduler, join, cause construction, projection and retained-storage work. The isolated 18-test scheduler probe supports feasibility only; its 65,536-node fixture results are not resolver complexity or slice 3 closure evidence.
