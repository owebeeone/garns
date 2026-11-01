# Rust resolver Gate 0 remediation, round 1

## 1. Status and scope

Status: **in effect.** Drafted before the operator's answers; the operator then decided
D-7 **(a)** and D-8 (1) and (2) at 04:03 AEDT on 1 November 2026 (DR 48-57). D-8 (3) is
ruled only after the corrected handoff measurement (section 3). Every row applies under
(a); the "Applies" column still marks what D-7 (b) would have covered, for traceability.

**Object.** Gate 0 round 1 reviewed garns `ad0cc73..6f7fa8e` and
RustResolver-Gate0-Checkpoint.md at `8042c21`. Both reviewers returned NO-GO:
RustResolver-Gate0-ReviewConsistency.md (1 P2, 7 P3) and RustResolver-Gate0-ReviewSafety.md
(7 P2, 6 P3). RustResolver-Gate0-Verdict.md merges them into roots G0-1 to G0-7.
Citations: C n and S n are lines of those two reports, V n of the verdict, DR n of
RustResolver-DecisionRequests.md, "gate n" of the gate document (unchanged since
`8042c21`), and "HEAD n" of a file at garns `521a8b0`, the base when this was written.
Process: review-loop Step 5 and plan section 7.

**Scope (D-7 (a), DR 54).** Deliverable: one merged garns revision carrying every
correction below, and the evidence for the re-verdict. It may change: in `native/`,
`resolver/src/prototype.rs`, `stack.rs`, `packs.rs`, `examples/gate0.rs`,
`tests/prototype.rs`, `syntax/src/lib.rs` (`Stats`), `syntax/tests/linear.rs` and the
Cargo manifests (`rust-version` only); the prototype's PyO3 binding
`native/parser/src/prototype.rs` and `native/parser/README.md`; in the Python reference,
only the `templates.canonical` and `representations.domain` chain guards and a
fail-closed D1 check in `garns/frontend`; `tools/report_harness.py`;
`tools/probes/gate0_handoff.py`; the tests and fixture named below; the plan, the Phase 0
log and the gate document. Reference-only: `garns/cst.py`, `garns/resolved_graph`, the
backends, the report schema, `grammar.lark` and `table.json`, the Phase 2-4 modules
(`declarations/`, `templates/`, `native/values`), the other parity tools, and the
Windows lane with its `.venv`.

## 2. Dispositions

"Applies (a), (b)": the row changes only Rust under `native/`, the probe or documents,
which D-7 (b) would also have authorized. "(a)": it needs the Python reference, the
harness or Python tests. "Verifies": the axis that raised the finding re-runs its
original counterexample on the corrected tree; the implementer closes nothing.

| Finding | Root | Disposition | Correction | Closure test | Component | Applies | Verifies |
|---|---|---|---|---|---|---|---|
| Consistency P2-1 | G0-1 (both axes) | Fix: re-measure (C 105); a miss stops G0-1 for D-8 (3) | Option (a) of C 105, not (b) of C 106, because D-8 (3) defers any ruling until a corrected measurement exists. `tools/probes/gate0_handoff.py`: free the previous depth's `copied` and `handled` outside the timed window (`del`, then `gc.collect()`; C 100 places the free inside it today), warm up each mode once before timing it, divide by resolution time alone (Consistency P3-1), and add Safety P2-7's realistic sizes and fixed-cost timings. Gate go/no-go table (gate 83-94): every shape and probe depth with parse, resolution, copy and handle times, both percentages and the denominator stated; the result cell carries no qualifier the plan lacks (plan HEAD 237-241). | From the filed probe output, "met" can be recomputed for all eight shape and depth points; the result cell says "met" with no qualifier, or the lane stopped and the gate cites the D-8 (3) ruling (C 108-112). | probe; gate document | (a), (b) | C |
| Consistency P3-1 | G0-1 | Fix | First option of C 132, the two times reported separately, chosen because subtracting a second parse made peeling `resolve_ms` at 1,024 range 0.3 to 5.4 ms between runs (S 505). `prototype::resolve` (native/resolver/src/prototype.rs HEAD 713-721) returns its parse and resolution durations; the binding's result carries `parse_ms` and `resolve_ms`; `examples/gate0.rs` (HEAD 41-48) uses the same pair. Resolution time means thread start, run and join, the basis of the gate's time row, and the gate says so. | The probe prints `parse_ms`, `resolve_ms` and the handoff percentage for each row, and the gate's peeling figures are recomputed from that output (C 134). | Rust prototype; PyO3 binding; probe; gate document | (a), (b) | C |
| Consistency P3-2 | non-blocking (D1 tests, V 29) | Fix | `tests/test_pack_syntax.py`: one ACCEPTED or REJECTED entry per variadic 5.1 grammar bullet, adding the seven cases of C 148-156 and the `.*` import case (S 471), with expected roles for accepted forms; `...` in a record body is rejected; `...A, type T` and `...A, ...B` in a primary header parse (their semantic outcome is G0-5's). With the existing `GARNS_PARSER_ENGINE=native` set (parser.py HEAD 108-123) the `skipUnless` at line 85 becomes a failure, chosen because it reuses the engine switch instead of adding one. Gate: list variadic section 5 among the controlling documents (C 158) and claim only the tested forms (gate 43-45). | One entry per 5.1 grammar bullet, checked by the existing `test_accepted_forms_produce_their_roles` and `test_rejected_forms_are_parse_errors`; with `GARNS_PARSER_ENGINE=native`, `test_native_parser_matches_python_on_every_form` runs unskipped, every subtest passes, and the output is filed (C 166). | tests; gate document | (a) | C |
| Consistency P3-3 | non-blocking (inventory, V 30) | Fix | Phase 0 log section 5 (HEAD 102-188): list every test method that imports or runs a candidate-route module of plan decision 3 (HEAD 21-24), including `test_module_structures` (13 methods), `test_instantiation_context` (7) and the other 5 methods of `test_module_freezing` (C 179-183); add the class "candidate-route internals: retire"; reconcile with 202 methods in 15 files (plan HEAD 213) or explain each difference. The import-based part is listed statically from the test sources, so it can be repeated without the reference. | A file, method and class listing covering every such method, with totals that reconcile to the plan's figures (C 189). | Phase 0 log | (a), (b) | C |
| Consistency P3-4 | non-blocking (amendments, V 27; both axes) | Operator ruling D-8 (1): ratified (DR 55) | One edit set with Safety P3-3. Plan: mark R4's `E_INHERITANCE_LIMIT` (HEAD 108-109), the Phase 0 canonicalization (HEAD 198-208) and section 9 item 6 (HEAD 328-330) as "lane amendment, `46c327e`, 31 October 2026; ratified by the operator 1 November 2026 (D-8 (1))", each with its evidence: runaway inheritance hangs (log sections 2 and 8); tests read log order (log section 3); for the three added logs, the evidence C 79 found missing, or a note that the ratification was given without it. Restate section 8 (HEAD 311-314) by reference to the Phase 0 rule, so the canonicalization is stated once, with G0-4's exception. Gate line 22: `46c327e` also amended the plan. | The plan states the canonicalization once, and the status block lists the post-approval amendments with their provenance (C 225). | plan; gate document | (a), (b) | C |
| Consistency P3-5 | G0-2 (related, V 16) | Fix | Tests rather than "record why unaffected" (C 249), because G0-2 changes both guards again. New `test_representations.py: test_domain_follows_instances_not_declarations`: `domain` over an instance-recursive declared numeric type accepts depth 2 and more, and a true repeat still gives `E_REPRESENTATION_DOMAIN`. New `test_specialization.py: test_declared_field_type_follows_instances`: a field typed `C[N-1].Row` resolves at depth 2 and more (C 245-247). | Both tests fail at `ad0cc73` (scratch clone on zt-magenta) or the log records why they cannot, and both pass at the revision (C 251). | tests | (a) | C |
| Consistency P3-6 | G0-5; freeze topic (V 28; both axes) | Fix | Log section 7 (HEAD 211-214) and the gate name the plan's Phase 1 grammar and CST-role exception to the freeze (plan HEAD 224-229) and the Python frontend's interim behavior on pack syntax, which after G0-5 is `E_UNSUPPORTED_REFERENCE_CONTEXT` at every D1 node until Phase 7. Plan section 9 item 4 (HEAD 324-325) refers to both. The separate authorization C 275 asks for is D-7 (a); under (b) the record would state the current silent behavior instead. | Log section 7 and the gate name the exception and the interim behavior, and open decision 4 refers to them (C 277). | Phase 0 log; plan; gate document | (a), (b) | C |
| Consistency P3-7 | non-blocking (linearity guard, V 33) | Fix | `native/syntax/src/lib.rs`: a `children_visited` counter in `Stats` (HEAD 70-73), counted in `reduce` (HEAD 236). `native/syntax/tests/linear.rs`: the counter may grow at most 4.5x and the wall clock at most 6x for 4x the length (plan R2, HEAD 79-82), replacing `ratio < 8.0` (line 31). Implemented rather than recorded as a deviation (C 292), because R2 is operator-approved text. | `flat_argument_lists_parse_in_linear_time`: with the old rescan restored in a scratch export, the counter assertion fails deterministically; at the revision it passes (C 294). | Rust (`native/syntax`) | (a), (b) | C |
| Safety P2-1 | G0-2 | Fix | S 123 rather than S 124: D-7 (a) authorizes changing these guards, and D-8 has no ruling that would list the cap. In `templates.canonical` (HEAD 351-366) and `representations.domain` (HEAD 71-80), keep the instance-identity `seen` set and stop on an identity repeat; replace `len(seen) >= r.alias_expansion.limit` with a count of steps whose declaration uid already occurred on this chain, stopping when that count reaches the limit. Chains of distinct declarations are then bounded as before `6dd92bc`. Correct log section 1 (HEAD 16-19; also C 337). | New `test_specialization.py: test_distinct_declared_type_chains_are_not_capped` and `test_representations.py: test_distinct_numeric_chains_are_not_capped`: the 40-step chain of S 102-107 is accepted, and a 40-step distinct chain of declared numeric types raises no `E_REPRESENTATION_DOMAIN` in `domain`; at 32 and 33 steps, for both guards, distinct chains resolve, and a chain repeating one declaration resolves at the limit and stops one step past it with the existing outcome; the existing depth-2 tests pass (S 128-131). | Python reference; tests; Phase 0 log | (a) | S |
| Safety P2-2 | G0-3 (both axes) | Fix | S 153 rather than S 154: a content identity is equal across runs and resolvers exactly when the referenced instance is equal, while a numbered label carries no meaning across reports, so an entry bound to another existing instantiation can keep its label (S 146). `tools/report_harness.py`: `_order_free` (HEAD 164-168) receives the report's `relation_references`; each 64-hex ID that is a key becomes the SHA-256 of the identity fields `selected` hashes (collection_types.py HEAD 20-30), with paths normalized by `_stable_text` and nested IDs replaced recursively (memoized; the existing `recursive` marker ends cycles); an ID that is not a key is a harness error naming the field, never renumbered per entry. Correct log section 4 (HEAD 88-89; C 338). | New `tests/test_report_harness.py`: two synthetic entries differing only in a 64-hex ID stay two set elements; deleting one changes the field digest; a deliberate edit to a promoted order-free field gives a difference (S 158-161); rebinding an entry to another instantiation in the same report gives a difference (S 146). | report harness; tests; Phase 0 log | (a) | S |
| Safety P2-3 | G0-4 | Fix | The second half of S 185: remove `dependent_obligations` from `ORDER_FREE_REPORT_FIELDS` (HEAD 157-161) and compare the exact list in report order. The CLI emits one `E_INCOMPLETE` per entry in report order, and the reference already deduplicates at insertion (S 166-168, 182), so the exact list is the contract; a first-occurrence sequence would miss the duplicate S 191 requires the harness to catch; an R6 amendment (S 186) needs a ruling D-8 does not contain. This narrows the eight-log rule ratified under D-8 (1) to seven, and the plan's canonicalization text and section 8 say so. Correct log section 3 (HEAD 67-68). | New `test_report_harness.py: test_obligation_order_and_count_are_compared`: swapping two obligations or duplicating one in a recorded report gives a harness difference. New `test_diagnostic_output.py: test_incomplete_obligations_keep_report_order` (`check --require-complete --diagnostic-format=jsonl` and `analyze`, at least two obligations) passes at `2382018`, overlaid in a scratch clone, and at the revision (S 190-192). | report harness; tests; plan; Phase 0 log | (a) | S |
| Safety P2-4 | G0-5 (both axes) | Fix | One helper in `garns/frontend`, called right after the link loop in `Resolver.run` (resolver.py HEAD 817-819) and in `analyze_resolved` (analysis.py HEAD 95-101), the two paths `check`, `analyze`, `from_documents` and `resolve_garns` take. It reports `E_UNSUPPORTED_REFERENCE_CONTEXT` once per `pack_parameter`, `pack_expansion` and `pack_index` node, at that node, naming the role; after linking, so the state `tools/core_parity.py` dumps is unchanged. The step loop in `semantics.py` (S 198) gets a final `else` ending in `r.error('E_UNSUPPORTED_REFERENCE_CONTEXT', ...)` at the step, as semantics.py HEAD 532 does. The code is the reviewer's example (S 226): it exists and means "not implemented", so R6's codes are unchanged. `cst.py`, the graph adapter and `substitution_context.py` stay as they are. | New `test_pack_syntax.py: test_python_frontend_rejects_every_pack_role`: for every ACCEPTED form containing one of the three roles, and the four programs of S 209-215, `check`, `analyze` and `resolve_garns` report that code at the role's line and column. Code and position are asserted, because the sources' undefined names would otherwise satisfy "a positioned error" through `E_NAME`. Narrowed from S 232 with evidence: `Typed[[]]` parsed before D1 (variadic 5.1 line 698) and `F[]` is not one of the roles S 226 names, so neither is rejected. The harness shows only listed differences (S 233). | Python reference; tests | (a) | S |
| Safety P2-5 | G0-6 | Fix | S 258 rather than S 259: counting applications and evaluations would change what `--max-template-depth` counts, so a program with nested applications would reach the limit at another template depth than the reference's limit-pinning tests (plan R3, HEAD 89-91), and the diagnostic would name a depth the program never reached; the rule changes only evidence and a constant (S 261). Plan R4 (HEAD 111-115) and gate decision 3: the reservation is at least the limit times the worst-case stack per counted level, plus margin; the worst case includes the deepest source-shaped nesting between counted entries (bounded by `MAX_CST_DEPTH` = 128) and is measured in debug and release. `examples/gate0.rs` and `tests/prototype.rs`: a chain whose alias body nests `Box[...]` as deeply as the parser accepts (about 30, S 247). `STACK_BYTES_PER_LEVEL` (`stack.rs` HEAD 11) rises if that measurement needs it; a per-profile value uses a braced `if cfg!(debug_assertions) { ... } else { ... }`, never `#[cfg]` on the constant (repository rule). | New `tests/prototype.rs: maximal_nesting_chain_reaches_the_limit_without_overflow` and the same shape in gate0, in debug and in release: at the default limit the chain completes, one level past it gives the budget diagnostic, and nothing aborts (S 263). | Rust prototype (shared `stack.rs`); plan; gate document | (a), (b) | S |
| Safety P2-6 | G0-7 | Fix | Plan section 4, Python boundary (HEAD 183-188), and gate decision 1: every recursive traversal of resolver results (rendering, copying, adapter accessors) runs inside the sized, panic-catching boundary; "bounded by the depth limit" is not taken, because the caller's thread is not sized from the limit (S 293). `prototype::resolve` renders each creation, and records its term, on the sized thread; `summary` (native/parser/src/prototype.rs HEAD 32-59) only reads the strings, which also removes the term scan at line 41 (C 345, S 326). `stack::run` (HEAD 25-36) keeps the panic payload as `E_INTERNAL: <payload>`; a helper beside it gives caller-thread code the same conversion; `prototype_resolve` and every `ResolvedPrototype` method go through it, and an `E_INTERNAL` error raises `RuntimeError` (an `Exception`, which the validator reports as `E_INTERNAL`, S 295; `ValueError` stays for bad input), never `PanicException`. `native/parser/README.md` line 54 states that the extension also runs the prototype resolver and, at the revision, `core_dump`. The panic is injected in a Rust test of the helper; no test-only hook ships in the wheel, whose surface S 84 already flags. | The Box program of S 285-291 at 60,000 levels returns normally through `prototype_resolve` (zt-magenta, scratch-path extension) and, in new `tests/prototype.rs: deep_results_render_on_the_sized_thread`, through `prototype::resolve` on a default Rust test thread with the rendering present; new `stack.rs` test `guard_turns_a_panic_into_e_internal_with_its_payload`; Safety confirms by reading that every prototype entry point uses the helper (S 308-310). | Rust prototype; PyO3 binding; plan; gate document | (a), (b) | S |
| Safety P2-7 | G0-1 (both axes) | Fix: re-measure; operator ruling D-8 (3) only on a miss | The corrections of Consistency P2-1, plus S 334-337. Record the 1,024 rows. Realistic sizes: the prototype cannot resolve the public applications (its shapes are at gate 63-67), so the probe adds depths 1, 16 and 256 for both shapes, down to the single-instance programs most unit tests produce (S 327). Time the parts of the fixed per-call cost at depth 1 (Python call, thread start with the probe's 65,544-level reservation, summary, copy or handle, Python reads) and explain it. Gate decision 1 (gate 98-100) cites only corrected numbers. If every row meets, the gate cites D-8 (3)'s record that no ruling is then needed (DR 57); Safety decides at the re-verdict whether that closes the ruling element of S 339. | The revised gate shows the 1,024 rows, the realistic-size rows and the fixed-cost breakdown, and says "met" only if every row meets with the lazy handle; otherwise the lane stopped and the go/no-go row cites the D-8 (3) ruling (S 339). | probe; PyO3 binding; gate document | (a), (b) | S |
| Safety P3-1 | non-blocking (baseline, V 31) | Fix | The baseline must be re-recorded anyway: recordings hold only digests (report_harness.py HEAD 171-192), and G0-3 and G0-4 change them. Log section 6 (HEAD 190-209) records per recording the SHA-256 of the file and of the sorted (test, index, route, hash) list, calls per route, the parser engine and the wheel's grammar fingerprint (S 355), and the procedure: scratch clone at `2382018`, `tools/report_harness.py` from the revision, `_garns_native` built from `2382018` into a scratch directory on `PYTHONPATH`, `GARNS_PARSER_ENGINE=native`. Chosen over pinning the Python engine (S 356): the original ran on the native wheel (log HEAD 192-193), `native` turns a missing or mismatched wheel into an error instead of a silent Lark fallback (parser.py HEAD 121-123), and revision 2 forbids installing a wheel (its line 66). | Two re-records by the documented procedure give the logged digests (S 358). | Phase 0 log (harness used, not changed) | (a), (b) | S |
| Safety P3-2 | non-blocking (freeze, V 28; both axes) | Fix | Log section 7 defines the freeze as the paths FRONTEND_STRUCTURE.md assigns to the supported frontend (its lines 3 and 105, C 262), with the allowed change classes: R8 fixes, the listed canonicalization, D1 grammar and CST roles with fail-closed handling, operator-decided reference fixes (P0-1 rule 5, `239197f`) and Gate 0 corrections; it lists every post-freeze change to those paths with its class (S 372). A checklist item with an exact command rather than a unit test, because the check reads git history, which the unit suite does not assume. | `git log --oneline e3a3472..<revision> -- <frozen paths>` lists no commit missing from log section 7 (S 374). | Phase 0 log; gate document | (a), (b) | S |
| Safety P3-3 | non-blocking (amendments, V 27; both axes) | Operator ruling D-8 (1): ratified (DR 55) | The edit set of Consistency P3-4, with every post-approval change dated and given a status (S 390): the three `46c327e` amendments ratified (D-8 (1)); the `garns_values` crate in section 4 (amended 31 October 2026 in `dd0e87a`; no approval recorded, and D-1 approved only its dependency) marked "pending ratification"; section 9 item 6 also citing the operator's P0-1 decisions (log section 5); this revision's requirement edits citing D-7 (a) (G0-4, G0-6, G0-7, Safety P3-5) or D-8 (2) (R3). | Every requirement-level change after the approval line carries an approval reference or an explicit pending status (S 390-392); the `garns_values` entry closes fully only if the operator confirms it. | plan | (a), (b) | S |
| Safety P3-4 | non-blocking (R3 category, V 32) | Operator ruling D-8 (2): add the category (DR 56) | Plan R3 (HEAD 87-97) gains "decided P0-1 differences, listed like R8", listing rules 2, 3 and 5 (log section 5); the R3 bullet of section 6 names it too. Rule 5 differs from the `2382018` baseline for both resolvers, because `239197f` changed the Python reference (`garns/frontend/semantics.py`, `templates.py`); rules 2 and 3 differ from the reference (fixture `rust_expected_codes`). `tests/fixtures/candidate_carryover.json`: a `decision` for the 10 of 15 `routes_disagree` cases that lack one at HEAD (wording from log HEAD 134-139). The test requires it unconditionally, because Phase 3 has started (S 410). | New `test_candidate_carryover.py: test_disagreeing_cases_record_a_decision` fails for any routes-disagree case without a decision, and R3 lists the category (S 412). | plan; tests | (a); the R3 text also (b) | S |
| Safety P3-5 | non-blocking (spawn failure, V 34) | Fix | R4 and gate decision 3: if the sized thread cannot start, resolution returns `E_INTERNAL` with a message naming the reservation in bytes, the limit and `--max-template-depth`, with no panic and no abort. Platform assumption: a 64-bit address space with lazily committed thread stacks; an address-space limit below the reservation, strict overcommit or a 32-bit target yields that diagnostic (S 430). `stack::run` (HEAD 25-36) builds the message. Choices: an existing code, because a new one needs a ruling as `E_INHERITANCE_LIMIT` did; no cap on the option, because a cap changes R4's user-facing option; `rust-version = "1.96"` in the manifests rather than a `rust-toolchain.toml`, which would make rustup install a toolchain where it is missing (revision 2 line 66 forbids installing tools); the closure test pins the behavior on whichever toolchain runs it. | New `stack.rs` test `spawn_failure_names_the_reservation_and_the_option`: `stack::run` with an unreservable level count returns that message, with no panic and no abort, in debug and release (S 432). | Rust (`stack.rs`); plan; gate document | (a), (b) | S |
| Safety P3-6 | non-blocking (pack hashing, V 35) | Fix | `native/resolver/src/packs.rs`: keep the 2^64 polynomial hash (HEAD 15, 66-79) and add a second one modulo the prime 2^61 - 1 with a fixed base; the interning key becomes the length and both hashes. The reviewer's first remedy (S 453) keeps R1 without an exception and R5 without randomness; an exception would leave a constructible slowdown the depth limit does not bound (S 451). The API is unchanged; the Phase 2-4 resolver shares this file. | New `packs.rs` test `thue_morse_collisions_stay_linear`: interning many colliding packs derived from `t_10` and its complement over two term IDs (length 1,024, with block substitutions, S 444-446) keeps `comparisons` linear in the total length and zero for distinct packs; `peeling_a_long_pack_never_compares_elements` still passes (S 455). | Rust (`packs.rs`) | (a), (b) | S |

Totals: 21 rows; 18 fix (the two G0-1 rows stop for D-8 (3) on a miss), 3 operator rulings
(D-8 (1) twice, D-8 (2) once), no disputes, no deferrals. Three closure tests are adjusted
with evidence and need the raising reviewer's acceptance at the re-verdict: Safety P2-4
(narrowed to the three roles), Safety P2-6 (panic injected at the shared helper) and Safety
P2-7 (ruling only on a miss).

## 3. Order of work and stop rule

All corrections land in **one** garns commit on the base; no patch series (review-loop
Step 5.2). The implementer edits and runs, and does no git operations. The lane owner
commits and pushes only on the operator's instruction, through gwz (revision 2 line 66).

1. **G0-1 measurement first.** Bring the binding to its corrected shape for timing: the
   parse and resolution split (Consistency P3-1) and rendering on the sized thread (Safety
   P2-6), which moves work out of the handoff window; a measurement without it would time
   a binding that will not ship, and the gate states that rendering now counts as
   resolution. Correct the probe (Consistency P2-1, Safety P2-7). Build `_garns_native`
   from that working state into a scratch directory on zt-magenta, load it from there
   (never installed), and run `python -B tools/probes/gate0_handoff.py` three times. Keep
   every run and judge each point by the median, since runs differ widely (S 41: 7.56
   against 1.42 µs per level). Getting the code to zt-magenta needs a route the operator
   approves: A-3 (DR 13) names a fresh clone of a pushed commit. This state is evidence
   only, never a reviewed object.
2. **Stop rule (D-8 (3), DR 57).** If the lazy handle adds more than 20% to resolution
   time at 1,024 levels for either shape, remediation stops on G0-1: no tuning and no
   further steps. File the measurement record and a D-8 (3) request for a size-qualified
   target or a re-plan of the handoff. A miss at any other measured point, the realistic
   sizes included, is filed the same way, because a missed target means stopping to
   re-plan, not lowering it quietly (plan HEAD 241). Work resumes on the ruling.
3. **Python reference and tests** (edited on the Mac, run on zt-magenta): G0-2 with
   Consistency P3-5; G0-5 with Consistency P3-2; the fixture and test of Safety P3-4.
4. **Harness and baseline:** G0-3 and G0-4 with their self-tests and the CLI order test;
   then re-record the baseline at `2382018` by the Safety P3-1 procedure (twice, digests
   logged); then record the revision twice and compare. Expected: only listed
   differences, at the time of writing the two cyclic-type programs of P0-1 rule 5
   (`239197f`). Any other difference is a finding to report, not a difference to list.
5. **Rust** (Mac): G0-6, the rest of G0-7 (payload, entry points, README), Safety P3-5,
   Safety P3-6 and Consistency P3-7. `stack.rs` and `packs.rs` are shared with the Phase
   2-4 resolver that other agents are editing: keep their APIs unchanged and tell the
   coordinator before touching them.
6. **Documents:** the plan (the D-8 (1) and (2) edits; R3, R4, section 4, section 6,
   section 8, the status block), the Phase 0 log (sections 1, 3, 4, 5, 6 and 7) and the
   gate document (object table, controlling documents, Phase 1 claims, go/no-go table,
   decisions 1 to 3, closure table).
7. **Final measurement** on the committed revision: the probe (three runs) and gate0 in
   both profiles. The gate's figures come from this run, and the stop rule applies again.
8. **Focused gates** (section 4), then the re-verdict.

Steps 3 to 5 may run in parallel once step 2 has passed. Coordination: the G0-5 tests put
D1 programs into the unit suite, so `tools/core_parity.py capture` and
`tools/template_parity.py capture` will record them. The reference does not implement D1
and now rejects these programs by design, so the Phase 2-4 comparisons must exclude or
list them; changing those tools is not part of this revision, and the coordinator tells
their implementers.

## 4. Focused gates and re-verdict evidence

**Rust, on this Mac**, in a scratch export of the committed revision with its own target
directory, as the Gate 0 prompts did (PromptConsistency 127-132, PromptSafety 128-133). `$S` is a scratch directory
outside the repository.

```
git -C /Volumes/projects/limbo/garns-wz/garns rev-parse <rev>        # at start and at end
mkdir -p $S/tree && git -C /Volumes/projects/limbo/garns-wz/garns archive <rev> | tar -x -C $S/tree
cd $S/tree/native && export CARGO_TARGET_DIR=$S/target
cargo check --locked --workspace --all-targets
cargo test --locked -p garns_resolver -p garns_values -p garns_syntax
cargo test --locked --release -p garns_resolver -p garns_syntax
cargo run --locked -p garns_resolver --example gate0
cargo run --release --locked -p garns_resolver --example gate0
git -C /Volumes/projects/limbo/garns-wz/garns log --oneline e3a3472..<rev> -- <frozen paths of log section 7>
```

The check and the three-crate test are revision 2's inventory commands (its line 123), a
superset of the prompts' two-crate test; the release test and the debug gate0 run are
G0-6's two profiles; gate0 in release is the gate's own command (gate 80). For Consistency
P3-7, a second export with the old rescan restored must fail
`cargo test --locked -p garns_syntax --test linear`.

**Python, harness and probe, on zt-magenta**, because this Mac has no environment that can
import the reference (revision 2 line 47) and revision 2 forbids installing one or a
replacement wheel (line 66): a scratch clone of the committed revision per A-3, the lane's
`.venv` python, and `_garns_native` built from the revision into a scratch directory placed
first on `PYTHONPATH`, never installed.

```
python tools/run_tests.py unit
python tools/run_tests.py unit --pattern=test_pack_syntax.py -v     # with GARNS_PARSER_ENGINE=native
python tools/report_harness.py record OUT.jsonl unit                # twice at 2382018 (Safety P3-1), twice at <rev>
python tools/report_harness.py record-corpus OUT.jsonl              # likewise
python tools/report_harness.py compare BASE.jsonl NEW.jsonl
python -B tools/probes/gate0_handoff.py                             # three runs
```

Sources: README line 19 (unit suite), log HEAD 201-203 (recording), report_harness.py HEAD
15-17 (compare), gate 81 (probe). Pass: the unit suite has 0 failures and its skips are
listed; the pack parity test ran; recordings of one tree compare with 0 differences; the
baseline against the revision shows only listed differences; the probe passes section 3.
The lane runs each Python-side counterexample there (Safety P2-1 to P2-4, the Python half
of P2-6, Consistency P3-5) and files command and output. The reviewers cannot run Python on
this Mac (PromptConsistency 133-136, PromptSafety 134-137): each re-runs its counterexamples on zt-magenta if the lane
owner grants it that host, and otherwise verifies from the filed output and the code,
saying which.

**Re-verdict package**, filed before the reviewers are continued:
- **Revised tuple:** the garns revision and its parent; the workspace root commit; the
  reviewed object (`ad0cc73..6f7fa8e`, `8042c21`); the baseline `2382018`; the zt-magenta
  clone's commit; the grammar fingerprints of both extension builds.
- **Closure table**, in the revised gate document: one row per finding of section 2 with
  the correction's paths, the test or command, its result and the evidence digest. Its
  verification column stays empty for the reviewers.
- **Measurement records:** every probe run (each shape, depth and realistic size: parse,
  resolution, copy, handle, percentages, fixed-cost parts); gate0 in both profiles with
  the maximal-nesting shape, the chosen `STACK_BYTES_PER_LEVEL` and the reservation at the
  default limit; per-recording harness digests and every compare output; host, toolchain,
  Python, Lark and wheel versions. Raw outputs stay outside the repository (generated
  output is not committed, ../AGENTS.md) and are cited by SHA-256.
- **The D-8 (3) request**, if the stop rule fired.

Re-verdict: continue the same two reviewers with their context (review-loop Step 5.4;
V 41), giving them this plan and the revised tuple. File their reports verbatim as
`RustResolver-Gate0-ReviewConsistency-1.md` and `RustResolver-Gate0-ReviewSafety-1.md`,
each with a prior-finding closure table. If the lane owner judges that moving rendering
onto the resolver thread changes a previously reviewed call graph (Step 5.5), two fresh
reviewers replace them instead and inherit every open finding on their axis. This is
remediation round 1 of at most two (revision 2 line 100).

## 5. Out of scope

Not part of this revision:
- **The AI co-author trailer** on the seven Gate 0 commits (C 357; S 521-525; V 37),
  finding X-4 in RustResolver-Continuation-Findings.md. No history is rewritten and no
  environment setting is changed here. The remediation commit itself carries no AI
  attribution trailer, per the operator's standing rule.
- **Reviewer notes without finding IDs.** They are not rows and do not block. The revised
  gate must not repeat the factual slips C lists: "suffix hashes" (C 316), rounded
  counters (C 318), the "fixed-key hasher" claim (C 321) and the unsourced "1.3 KB"
  (C 322). The code-level notes are follow-ups: `RandomState` in
  `native/resolver/src/cst.rs` against R5's wording (C 321); the binding crate's name
  against plan section 4 (C 312); unreported `VIEW_LIMIT` truncation (C 353, S 492);
  `resolutions` counting (file, name) pairs (C 355, S 495); `relation_references` compared
  in insertion order (S 489); the untested 128/129 CST depth boundary (S 482); the cost of
  `Ref.identity()` in `canonical` and late graph walks (S 517-519).
- **`core_dump`** in the same binding file (Phase 2): only the payload change in
  `stack::run` reaches it; wrapping its other code is Phase 6 work.
- **A lane observation, not a reviewer finding:** `templates.declared_type_cycle`
  (`239197f`, HEAD 381-384) also stops a non-generic chain after 32 declarations, so a
  longer cycle goes unreported. It is outside the reviewed object and unchanged here.
- **Finding X-1** can be answered from `git show --stat 239197f`, which changed
  `garns/frontend/semantics.py` and `templates.py`; updating the findings file is outside
  this plan.
- **A size-qualified target or a handoff redesign:** only through D-8 (3).
- **The Phase 2-4 resolver's own stack re-measurement**, which gate decision 3 schedules
  before Gate A, and any change to the parity tools for the new D1 test programs.

## 6. Lane-owner amendments, 1 November 2026, 04:32 AEDT

1. **Parallel start.** Steps 3 and 4 (Python reference and harness) and the parts of step 5 that touch neither the binding nor `stack.rs` (Safety P3-6 in `packs.rs`, Consistency P3-7 in `native/syntax`) start at once, in parallel with step 1. They do not depend on the handoff measurement. If the step 2 stop rule fires, only the handoff and binding work stops (Consistency P2-1, P3-1, Safety P2-6, P2-7 and the binding part of G0-7); the other corrections finish, are reported and wait, unmerged, for the D-8 (3) ruling. Reason: the stop rule exists to prevent tuning a missed target, which independent corrections cannot do; the operator asked at 04:09 not to slow down.
2. **Route to zt-magenta.** Code reaches the Windows host as files copied over SSH into scratch clones of `521a8b0` (`D:\projects\limbo\garns-g0rem-*`, each a local clone of a clone of a pushed commit, as A-3 describes), never by a commit or push. The revision's Windows tree is the base clone plus the exact patch, and its git tree hash must equal the Mac revision's tree hash; that equality is part of the re-verdict tuple. The lane, its `.venv` and `garns-ref-capture` are not modified.
3. **Commit.** The single remediation commit, its push and any tag remain the operator's instruction (revision 2 line 66). Until then the reviewed object is the base `521a8b0` plus the integrated patch, identified by its SHA-256.
4. **D-11** is filed for the `garns_values` crate amendment named in Safety P3-3's row.

## 7. G6AU integration clarification, 1 November 2026

The operator approved D-13 (a) with the other D-12–D-27 recommendations and asked
development to continue in G6AU. The scope above remains bounded by D-7 (a). Recovery
uses the unfinished round-1 patches based on `521a8b0`; integration uses G6AU member
base `8c7585f36ea4dded412a16325a3f238f43dcb2cb`, preserving the later Stage 2 and Stage 4
implementations. The updated checkpoint identifies the exact source manifest and patch;
there is no new commit or push authorization. Source files copied to isolated Windows
scratch are checked byte-for-byte against that manifest. The reference lane, its
installed tools, grammar, dependencies and unrelated production resolver modules remain
unchanged by this remediation.

D-13 excludes only the syntax-tree release cost that is identical without the handoff.
It does not exclude work merely because that work moved to the resolver thread. The
old binding's `summary` rendered creation terms on the Python thread. Moving that
rendering to the sized thread fixes Safety P2-6, but its cost still belongs in the
incremental handoff measurement. Therefore `render_ms` is reported explicitly and the
decisive percentage is:

```
handoff_ms = call_ms + read_ms - parse_ms - release_ms - resolve_ms
incremental_handoff_pct = 100 * (handoff_ms + render_ms) / (resolve_ms - render_ms)
```

`resolve_ms` includes thread start, resolution, rendering and join. Rendering is added
to the numerator once and excluded from that denominator. The historical percentage
`100 * handoff_ms / resolve_ms`, the release-inclusive historical reading
`100 * (handoff_ms + release_ms) / resolve_ms`, all raw timings and the depth-1 fixed-cost
breakdown remain in the evidence. This supersedes section 3 step 1's statement that
rendering simply counts as resolution for the target. An arithmetic invariance test
pins the result when rendering moves between timing regions. The unchanged 20% target
applies at every measured shape/depth; the independent reviewers decide its acceptance.

The previous dual NO-GO remains in force until the independent re-verdict. Recovering
unfinished patches and passing component tests does not close Gate 0, and any
unapproved baseline differences remain findings rather than new allowlist entries.
