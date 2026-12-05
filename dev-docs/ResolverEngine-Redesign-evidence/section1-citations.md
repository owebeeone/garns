# Exact c9255ad citations and counts for section 1 (1.1 W1-W3, 1.2 S1-S14, 1.3, 1.4) of ResolverEngine-Redesign-DesignAndPlan-DRAFT.md

## 0. Basis and conventions

- **Source read:** the plain-file export `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/review/snap-c9255ad/`. I hash-checked 371 files (`native/{resolver,parser,values,syntax}`, `tests/`) against `git rev-parse c9255ad:<path>`; 0 differ. Design documents were read with `git show c9255ad:dev-docs/<file>`.
- **Engine** = `native/resolver/src/templates/**` (84 files, 30,455 lines) + `packs.rs` 1,030 + `intern.rs` 50 + `stack.rs` 113 = **31,648 lines, 87 files** (`find … | xargs wc -l`). Matches the draft.
- **Paths** below are relative to `native/resolver/src/templates/` unless they start with `native/` or `dev-docs/`. `RS/` abbreviates `retained_selection/`, `SU/` abbreviates `retained_selection/source_uses/`.
- **Nothing was built or run.** Outcomes quoted for the probes come from the recorded log `…/scratchpad/review/gap-oracle/defects-c9255ad.log` and from `dev-docs/codebase-review-2026-11-14/evidence/NOTES.txt`.
- **One disclosure:** I wrote one helper script to the session scratchpad only (`/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/728c6db8-914c-45c9-9c39-a749f9501bf8/scratchpad/factfind/rsparse.py`). It blanks comments and strings, then finds `fn` extents by brace matching. Function counts in S10 and S14 and the test-region filter in S13 use it.

### 0.1 Path precision that affects every row

The draft's header says paths are relative to `templates/`, but many citations omit the subdirectory. Three basenames are ambiguous in the tree, so the full path matters.

| As cited in the draft | Actual file at c9255ad |
|---|---|
| `source_task.rs`, `tasks.rs`, `completion.rs`, `source_creation.rs`, `source_signature.rs`, `scalar_task.rs`, `source_uses.rs` | `retained_selection/<name>` |
| `source_uses/application.rs`, `recovery.rs`, `scalar.rs`, `description.rs` | `retained_selection/source_uses/<name>` |
| `application.rs` (ambiguous) | Three files exist: `native/resolver/src/application.rs`, `native/resolver/src/resolved_graph/build/application.rs`, `templates/retained_selection/source_uses/application.rs` |
| `parity.rs`, `model.rs`, `packs.rs` (ambiguous) | Each exists under both `templates/` (or `src/`) and `declarations/` |

---

## 1.1 Wrong answers

Header line "26 tests, 10 pass, 16 fail at c9255ad and 079e9a1": confirmed from records. `evidence/gap_probable_defects.rs` has 26 `#[test]` (7 `bm4_`, 10 `f5_`, 9 `aa_`). `defects-c9255ad.log:719` reads "10 passed; 16 failed"; `defects-079e9a1.log:697` the same; `defects-e6f7502.log:580` reads "20 passed; 4 failed" (24 tests, no graph entry). Failing by group at c9255ad: 6 of 7 `bm4`, 4 of 10 `f5`, 6 of 9 `aa` (log lines 702-717).

### W1

| Item | Fact at c9255ad |
|---|---|
| Claim as written | "two readers that advance differently. `source_binding.rs:227-246` (`next`) and the stub at `:711-713`; the test at `:737` can never be true for a written argument" |
| `next()` | `source_binding.rs:227-247`. Written input: `segment += 1` (231). Captured input: yields `element(pack, offset)` and `offset += 1` (235-239). Only when the pack is exhausted, on the following call, does it do `segment += 1; offset = 0` (241-242). |
| What `:711-713` is | Not a stub. It is the early return in the fixed-formal branch of `source_binding_request` (function 679-733, branch 710-730): `let Input::Written(node) = *state.inputs.get(state.segment)? else { return None; };`. There is no loop to step past a captured pack. |
| The stub | `form`, `source_binding.rs:261-276`. Line 269 discards every parameter; 270-275 always return `E_INTERNAL` "binder operand was not scheduled" (text at 272). |
| The never-true test | `source_binding.rs:714-720`: `if state.offset != 0 || state.preformed.contains_key(..) { return None; }`. The disjunct `state.offset != 0` (line 714) cannot be true here: line 711 has just established that `inputs[segment]` is `Written`, and `offset` is only incremented for a captured input (238) and reset to 0 on leaving one (242, and 159 in `causal_rest`). `:737` at c9255ad is the parameter line `state: &mut SourceBindingState<'a>,` of `source_binding_supply_written`. |
| Path to the error | Binder: `binder.rs:98-99` calls `host.supplied`. `supplied` is `source_binding.rs:290-314`: `next()` at 291; a written node missing from `preformed` (300-309) goes to `slot` (310) then `form` (311). |
| Other readers of the same cursor | Pack-slot branch of the request, 688-709, with its own `pack_cursor` (field 80-82, loop 693-707) that does skip captured inputs. `source_binding_admission` 525-575 has a correct local skip loop (542-561) and returns `None` at 549 for an unformed written node. So there are four readers, not two. |
| Driver order | `SU/application.rs` `drive` 966-1150: slot 981-998, request 999, admission 1103, step 1143. |
| Dangling reference | The comment at `source_binding.rs:691-692` names `source_binding_decline`. No such function exists (`grep -rn source_binding_decline`: that comment only). |
| Program shapes (evidence file lines) | `Pair[Xs..., Integer]` with `F[Text]` (157-165); `Pair[Xs..., Integer, Text]` with `F[]` (168-176); `Triple[Boolean, Xs..., Integer]` with `F[Text]` (179-187); value formals `Pair[Xs..., 7]` with `F[3]` (190-198); `Lead[type A, ...Rest]` with `Lead[Xs..., Integer, Text]`, `F[]` (201-209); graph entry (237-254). |
| Recorded outcome | `defects-c9255ad.log:440`: `one = error E_INTERNAL (binder operand was not scheduled)`; `:396-403` the same for `F[]`. |
| "After e6f7502" | Supported by `defects-e6f7502.log:580` (only the 4 F5 tests fail there) and NOTES.txt. Not re-run. |

**Imprecise wording.** "Same for `F[]`" uses a different alias body (`Pair[Xs..., Integer, Text]`, two written arguments), not the body shown in the row.

**Two-sentence mechanism.** For a fixed formal, `source_binding_request` asks the scheduler to form a written argument only when `inputs[segment]` is itself a written input (`source_binding.rs:711-713`), and it has no loop to step past a captured pack. `next()` (227-247), which the binder step uses, leaves `segment` on a captured pack until the call after its last element (241-242), so when an expansion precedes a written argument no request is issued, nothing is stored in `preformed`, and `supplied` (290-314) falls through to `form` (261-276), which always returns `E_INTERNAL`.

### W2

| Item | Fact at c9255ad |
|---|---|
| Claim as written | "`compatible()` answers from the Session map `compatibility` and fails … when the entry is missing and the check is structural (`admission.rs:35-52`). Only the direct-spelling path asks the scheduler to fill that map." |
| Synchronous leaf | `admission.rs:35-54`. Map read at 42; plan at 45; `Structural` gives `E_INTERNAL` "structural compatibility must be requested from the scheduler" at 47-52. The cited range is correct (function closes at 54). |
| Map field | `resolve.rs:49` `compatibility: Map<(TermId, TermId), bool>`; initialised 206. |
| Only writer | `RS/source_contract.rs:45-66` (scheduler `compatible`): read at 54, insert at 60-64. |
| Who asks the scheduler | The driver asks for **every** fixed argument, alias or not: `SU/application.rs:1103-1121`. The pair comes from `admission_pair` (`RS/source_contract.rs:11-43`, returns `(actual, *expected)` unchanged at 35) with `actual = s.uses.get(argument).term` (`SU/application.rs:1107`), which is not unaliased. |
| Who reads | The binder unaliases first: `binder.rs:108` `host.store().unalias(value)`, then `host.admit` (109), then `admit_source` (`source_binding.rs:372`, body 1094-1183), then `self.compatible(actual, *expected, …)` at 1122 (and 1153). |
| Alias terms exist | An authored alias reference is interned as `Term::Alias` at `RS/source_task.rs:867`. |
| Recorded outcome | `defects-c9255ad.log:183-184`: alone, `through = error E_INTERNAL (structural compatibility must be requested from the scheduler)`. Lines 173-178: in reversed order the alias query is `E_INTERNAL` cold, then answers once the direct spelling has run. |

**Corrected wording (by code reading, consistent with the log; not instrumented).** Both spellings ask the scheduler. The scheduler files its answer under the argument's written term (`SU/application.rs:1107`, `RS/source_contract.rs:35`, `:60-64`); the binder's synchronous check looks it up under the unaliased term (`binder.rs:108`, `source_binding.rs:1122`, `admission.rs:42`). For an alias argument the two keys differ, the lookup misses and the structural plan returns `E_INTERNAL`. The direct spelling writes the key the alias lookup needs, which is why the answer changes within a session.

### W3

| Item | Fact at c9255ad |
|---|---|
| Claim as written | "`zip_failures/required.rs:11-18` retains nothing when both failures are ordinary; the callers then keep only the first cause (`source_uses/application.rs:1066-1070`, `recovery.rs:102-106`, `source_binding.rs:1071-1082`, `scalar.rs:604-609`)" |
| Early return | `zip_failures/required.rs:11-18` is correct: `if first.cause == later.cause || matches!((first.cause, later.cause), (FailureCause::Ordinary(_), FailureCause::Ordinary(_))) { return; }`. Function `retain_required_failure` is 6-26; the pair is recorded only at 19-25. |
| What the wrong citations show | `SU/application.rs:1066-1070` is the argument list of an `auto_apply` call. `source_binding.rs:1071-1082` is the constraint-kind match in `admission_context`. `SU/scalar.rs:604-609` is inside the in-file test (module from 561). `SU/recovery.rs:102-106` is correct. |

Real callers of `retain_required_failure` (`grep -rn retain_required_failure`): 7 production, 2 test.

| # | Call line | Enclosing function | Soft test, then the call |
|---|---|---|---|
| 1 | `SU/application.rs:960` | `check_expansion_siblings` 899-964 | 956-961 |
| 2 | `source_binding.rs:1059` | `check_independent_arguments` 957-1063 | 1048-1060 |
| 3 | `SU/scalar.rs:530` | `combine_known` 376-559 | 524-534 |
| 4 | `SU/description.rs:350` | `combine` 280-373 | 343-354 |
| 5 | `SU/recovery.rs:106` | `later` 6-145 | 102-106 |
| 6 | `index_uses.rs:67` | `index_failed_use` 14-71 | 58-67 |
| 7 | `retained_value_eval.rs:490` | `retained_value_operator` 309-520 | 472-497 |
| test | `zip_failures/tests.rs:296`, `:340` | | |

In each, the later failure is first tested for softness against the local caller token. A hard one is returned at once; a soft one is passed to `retain_required_failure`, which drops it when both causes are `Ordinary`.

Sites that drop a later soft sibling without calling it at all (found while reading; not executed):
- `SU/builtin.rs:75-82`: `if deferred_failure.is_none() { deferred_failure = Some(error); }` keeps only the first soft failure.
- `SU/recovery.rs:99-101` (`continue` on an untyped empty list) and `:133-139` (`Ok(true) => {}` for a soft index failure).

Recorded outcome: `defects-c9255ad.log:626` `A = Text <-- WRONG, rule requires: error E_MEMBER`; `:670-671` for the two-caller case (A is `Text`, B is `E_MEMBER`). "Present at e6f7502": `defects-e6f7502.log:580`.

---

## 1.2 Structural failures

### S1

| Claim | c9255ad |
|---|---|
| Jobs keyed by application only | `retained_selection.rs:185` `type Jobs<'a> = Rc<RefCell<Map<TermId, Rc<Job<'a>>>>>`; `Job` 177-184. |
| First creator fixes `at`, `scope`, `depth` (`:385-403`) | Correct. `Plan` literal 385-403 (`depth` 389, `environment` 397, `at` 398, `scope` 399); struct 67-83; `retained_job` 322-417. Creator sites: `RS/source_binding_task.rs:68-77`, `RS/member_task.rs:233-247` and `:516-523`, `RS/call_task.rs:170`, `RS/support_task.rs:152-165`. |
| `Formal` returns `Stage(Ok(()))`; result is a mutation of `frames[index]` (`tasks.rs:299-377`) | `RS/tasks.rs:299-378`. Early `Output::Stage(Ok(()))` at 312; mutation at 367-377 through `retained_candidate_formal_formed`. |
| `job.evaluations[owner]`, inserted by the requester (`tasks.rs:489`) | Insert `RS/tasks.rs:489`. Readers `RS/call_task.rs:26`, `RS/value_task.rs:18`. |
| 497 `host.borrow` sites | **497** (`grep -rno 'host\.borrow' templates packs.rs intern.rs stack.rs \| wc -l`): 210 `host.borrow()` + 287 `host.borrow_mut()`. |

### S2

| Claim | c9255ad |
|---|---|
| `Runtime::new` per root query (`:435`) | `retained_selection.rs:435`, inside `run_graph` 419-635. Its two callers: `RS/source_task.rs:120` and `:163`. |
| Tasks check and write Session maps (`source_task.rs:110`, `:342`, `:493`; `completion.rs:12-51`) | `RS/source_task.rs:110-112` (read), `:342-348` (read), `:489-498` (insert at 492-493). `RS/completion.rs:12-51` correct. |
| "about ten Session maps" | Result-holding maps written by tasks (`resolve.rs` field, writer): `selected` (41; `retained_selection.rs:744`), `selection_decisions` (54; `:742`), `retained_selections` (57; `:263`, `:685`, `:765`), `candidate_environments` (56; `:654`), `retained_failure_proofs` (45; `retained_projection.rs:159`), `retained_interface_proofs` (44; `retained_support.rs:381`), `retained_concepts` (50; `RS/completion.rs:307`), `retained_concept_inputs` (51; `RS/completion.rs:323`), `retained_members` (73; `RS/member_task.rs:181`), `source_results` (93; `RS/source_task.rs:492`), `source_aliases` (94; `RS/source_alias.rs:125`), `compatibility` (49; `RS/source_contract.rs:62`), `signatures` (35; `RS/source_signature.rs:127`), `application_environments` (36; `SU/application.rs:397`, `retained_support.rs:183`), `component_definitions` (42; `RS/source_creation.rs:179`). That is **15**. |
| "Selection publishes into seven maps" | The clearest single place: `retained_selection.rs:336-354` evicts exactly seven maps on re-entry (`retained_concepts`, `retained_concept_inputs`, `retained_selections`, `retained_failure_proofs`, `retained_interface_proofs`, `selection_decisions`, `selected`). Publication writes: `:654`, `:683-685`, `:742`, `:744`, and `RS/completion.rs:307`, `:323`. |

### S3

| Claim | c9255ad |
|---|---|
| `Operation` 14 variants | `retained_selection.rs:84-104`. 14. |
| One wrapping a 12-variant `Source` | `RS/source_task.rs:9-24`. 12. |
| `Output` 11 variants | `retained_selection.rs:113-127`. 11. |
| 30 `let Output::X = .. else`, 28 ending in `unreachable!()` | 30 lines contain `let Output::`; 28 are `let … else { unreachable!() }`. The two others: `retained_selection.rs:213` (`else { return; }`) and `RS/call_task.rs:211` (`else if let`). |
| 85 `unreachable!(` | **85** in the engine (79 in `templates/`, 6 in `packs.rs`/`intern.rs`/`stack.rs`). |

### S4

| Claim | c9255ad |
|---|---|
| Evidence sets where "closed" means hard (`zip_failures.rs:204-264`) | Correct. `failure_evidence` 204-210, `failure_evidence_at` 212-264; closed returned as "cannot reject" at 227, 231, 251. |
| `FailureCause::Ordinary(closed)` in 59 places | **56.** There are 90 occurrences of `FailureCause::Ordinary(`: 4 wildcard patterns (`source_binding.rs:809`, `:897`; `zip_failures/required.rs:14` twice), 4 binding patterns (`zip_failures.rs:219`, `zip_failures/required.rs:40`, `retained_value_eval.rs:118`, `RS/source_alias.rs:109`), 82 constructions. Of the 82, 56 pass a closed evidence value (54 outside test code; 2 in test code at `SU/scalar.rs:595` and `zip_failures/tests.rs:338`). One more is conditional (`retained_support.rs:230`: token if dependent, else closed). Command: `grep -rn 'FailureCause::Ordinary(' templates \| grep -c closed` gives 56. |
| Rejection decided by code string (`rules.rs:147-149`) | Correct: `permits_rejection`. List at `rules.rs:12-30`. |
| 13 classifier functions taking a code | **13 functions, 12 with a `code` parameter**: `permits_rejection` 147, `captured_admission_rejects` 151, `always_hard` 155, `admission_failure_facet` 159, `reads_shape` 179, `index_failure_facets` 184, `untyped_empty_list` 199, `pack_element_error_code` 203, `primary_requirement_failure` 211, `family_signature_non_match` 226, `structural_member_non_match` 230, `structural_constraint_non_match` 234. The 13th, `specialization_pattern_failure` 215, takes a `Failure` and tests `failure.code`. |
| 29 call sites | **29** outside `rules.rs`: `permits_rejection` 11; `admission_failure_facet` 5; `reads_shape` 3; `untyped_empty_list` 2; `pack_element_error_code` 2; one each for `captured_admission_rejects`, `index_failure_facets`, `specialization_pattern_failure`, `family_signature_non_match`, `structural_member_non_match`, `structural_constraint_non_match`. `always_hard` and `primary_requirement_failure` have **no** caller outside `rules.rs` (the first only in its tests, the second nowhere). |
| 14 direct comparisons | **13 in non-test engine code, plus 2 in the parity harness.** Listed below. |
| 2 on message text | **One** comparison exists, and it is inside `rules.rs`: `rules.rs:199-201` `(code, message) == UNTYPED_EMPTY_LIST` (constant 112-115). It is reached from 2 direct callers (`RS/source_registration.rs:435`, `SU/recovery.rs:79-82`) and 2 through `pack_element_error_code` (`source_binding.rs:402`, `SU/application.rs:1090-1093`). No message comparison exists outside `rules.rs`. |

`permits_rejection` call sites: `retained_candidate.rs:713`, `zip_failures.rs:226`, `:283`, `retained_value_frames.rs:197`, `retained_value_eval.rs:23`, `:325`, `uses.rs:1007`, `source_binding.rs:821`, `RS/member_task.rs:267`, `RS/value_task.rs:152`, `SU/scalar.rs:28`.

Direct code-string tests outside `rules.rs`:

| # | file:line | Test |
|---|---|---|
| 1 | `retained_candidate.rs:217-220` | `matches!(code, "E_ALIAS_LIMIT" \| "E_CONCEPT_LIMIT" \| "E_INTERNAL")` |
| 2 | `retained_support.rs:402-405` | same three codes |
| 3 | `retained_value_eval.rs:110-113` | same three codes |
| 4 | `RS/source_alias.rs:92-95` | same three codes |
| 5 | `RS/source_task.rs:483-486` | same three codes |
| 6 | `retained_selection.rs:270` | `matches!(code, "E_ALIAS_CYCLE" \| "E_CONCEPT_CYCLE")` |
| 7 | `RS/completion.rs:296` | same two codes |
| 8 | `RS/cycle_projection.rs:17` | same two codes |
| 9 | `RS/argument_task.rs:128` | `== "E_ALIAS_LIMIT"` (then rewritten to `E_CONCEPT_LIMIT` at 131) |
| 10 | `RS/value_task.rs:46` | `== "E_ALIAS_LIMIT"` (rewritten at 49) |
| 11 | `retained_value_eval.rs:326` | `== "E_CONSTANT_UNSUPPORTED"` |
| 12 | `SU/description.rs:295` | `code.contains("UNSUPPORTED")` |
| 13 | `SU/scalar.rs:436` | `code.contains("UNSUPPORTED")` |
| parity | `parity/retained.rs:19`, `parity/retained/concepts.rs:91` | limit and cycle codes |

`retained_value_eval.rs:420` (`original.code == error.code`) compares `garns_values::ErrorCode` enums, not strings.

### S5

| Claim | c9255ad |
|---|---|
| "hand-written at ten sites … (`retained_candidate.rs:707-717`, `retained_support.rs:398-418`, `source_uses.rs:861-883`, `retained_value_eval.rs:96-146`, `source_binding.rs:838-849`, and five more)" | Two of the five named ranges do not show the construct. `RS/source_uses.rs` is 838 lines long. `source_binding.rs:836-855` iterates inputs and classifies nothing. |

Shared primitives:

| Primitive | Location |
|---|---|
| `failure_evidence` / `failure_evidence_at` | `zip_failures.rs:204-264` |
| `failure_can_reject_current` | `zip_failures.rs:266-275` |
| `failure_can_reject` | `zip_failures.rs:277-288` |
| `failure_for_caller` | `zip_failures/required.rs:140-162` |
| `Substitution::can_reject` | `uses.rs:995-1011` |
| `soft` | `SU/scalar.rs:22-33` (repeats the `permits_rejection` test at 28 before calling `failure_can_reject`) |

Hand-assembled sequences (each row opens on the construct):

| # | Lines | Function | Sequence |
|---|---|---|---|
| 1 | `retained_candidate.rs:707-717` | `retained_candidate_failure` 700-726 | `failure_for_caller`, `failure_evidence`, `permits_rejection && uses.contains`, then Rejected or Hard |
| 2 | `retained_candidate.rs:564-591` | `retained_formal_leaf` 483-606 | admission failure, facet projection, `captured && captured_admission_rejects(code)`, else site 1 |
| 3 | `retained_support.rs:396-416` | `retained_support_failure` from 388 | `failure_for_caller` if a token is current; code list 402-405; `failure_evidence` or closed; `Substitution::can_reject` |
| 4 | `retained_value_eval.rs:96-147` | `retained_value_from_use` 68-172 | `failure_for_caller` unless `zip_forwarding`; code list 110-113; `failure_evidence`; `abstract_zip_failure` |
| 5 | `RS/source_uses.rs:661-685` | `probe` 628-708 | `zip_forwarding` pass-through; `failure_for_caller`; `scalar::soft`; `failure_evidence`, or re-wrap with a closed cause |
| 6 | `source_binding.rs:806-833` | `source_binding_recovery_requests` 798-857 | `reads_shape` cause swap; `failure_evidence`; `permits_rejection`; `uses.contains` |
| 7 | `source_binding.rs:890-910` | `source_binding_finish` 869-952 | `reads_shape` cause swap 890-902; `failure_can_reject` 903-910 |
| 8 | `source_binding.rs:1048-1060` | `check_independent_arguments` 957-1063 | `failure_can_reject`; return if hard; else `retain_required_failure` |
| 9 | `index_uses.rs:24-31` and `:54-67` | `index_failed_use` 14-71 | `failure_can_reject_current`, twice |
| 10 | `SU/application.rs:911-913` and `:956-961` | `check_expansion_siblings` 899-964 | `scalar::soft`, twice |
| 11 | `SU/recovery.rs:17-21`, `:79-106`, `:133-139` | `later` 6-145 | `scalar::soft` three times, with the untyped-empty-list special case |
| 12 | `SU/description.rs:290-314` | `combine` 280-373 | `scalar::soft`; code substring test 295; `failure_evidence` |
| 13 | `SU/scalar.rs:428-448` | `combine_known` 376-559 | `soft`; code substring test 436; `failure_evidence` |
| 14 | `SU/scalar.rs:137-141`, `:216-220`, `:252-256`; `SU/description.rs:98-102`; `SU/builtin.rs:75-82` | `evaluate`, `run`, `apply` | `if !soft(..) { return … }` |
| 15 | `retained_value_frames.rs:195-205`; `retained_value_eval.rs:19-24`, `:324-326`; `RS/member_task.rs:266-267`; `RS/value_task.rs:147-153` | several | `permits_rejection(code) && dependent[0]` |

Rows 1, 3, 4, 5, 6, 7, 8, 9, 10, 11 and the `soft` helper are the eleven sites in `codebase-review-2026-11-14/Findings.md:230`, restated at c9255ad lines.

### S6

| Claim | c9255ad |
|---|---|
| OR as token sets | `uses.rs:106-111` `enum Evidence { Closed, Token(Token), Join(EvidenceId, EvidenceId) }`; membership memo `uses.rs:122`. |
| AND-of-OR as zip facts | `zip_failures.rs:20` `ZipUse::Facts`; classified at 243-261. |
| AND as `Required` pairs under the `Zip` variant (`reference_uses.rs:16-19`, `zip_failures.rs:18-26`) | Correct. `FailureCause` `reference_uses.rs:15-19`; `ZipUse` `zip_failures.rs:18-26` (`Required` at 21); created at `zip_failures/required.rs:20-25`, which sets `first.cause = FailureCause::Zip(id)`. |
| Same sum type three times | `FailureCause { Ordinary(EvidenceId), Zip(ZipUseId) }` `reference_uses.rs:15-19`. `CheckCause { Ordinary(RecipeId), Zip(ZipRecipeId) }` `zip_failures.rs:42-46`. `CachedCause { Ordinary(EvidenceId), Zip(ZipRecipeId) }` `RS/source_alias.rs:25-28`. |
| `Evidence`, `Recipe` | `uses.rs:106-111`; `guard_proofs.rs:45-54` (`Closed, Input(u32, Facet), Join, Set(SetId), Composed(u32)`). |
| "a converter and a hybrid join (`guard_proofs.rs:156-186`, `:472-496`)" | Both ranges exist but neither converts between `Evidence` and `Recipe`. `recipe_set` 156-186 converts a join-tree recipe into a set (`recipe_sets.rs`). `join` 472-496 chooses set union (480-489) or a `Join` node (490-495). The `Evidence`/`Recipe` converters are `abstract_guard_proof` `guard_proofs.rs:512-541` and `instantiate_guard_proof` `:543-621`. |
| Zip design sentence | `dev-docs/Resolver-ZipFailure-Design.md:15`, verbatim: **"A sufficient structured constraint record is therefore necessary; a general new Boolean proof algebra is not adopted by this proposal."** The draft's quotation drops "new" and "by this proposal". |

**Corrected wording.** `Recipe` itself has two encodings, a join tree and a persistent set, with a converter (`guard_proofs.rs:156-186`) and a hybrid join (`:472-496`); `Evidence` and `Recipe` are converted by `abstract_guard_proof` (512-541) and `instantiate_guard_proof` (543-621).

### S7

| Claim | c9255ad |
|---|---|
| Causal keys carry the caller's token (`source_uses.rs:54-57`) | `RS/source_uses.rs:53-57` `struct Demand { operation: UseOp, context: UseContext }`; `UseContext { token, environment }` `reference_uses.rs:9-13`; key variant `Source::Causal(Demand)` `RS/source_task.rs:11`. |
| Runtime's own rule (`execution.rs:3-5`) | Correct: "Keys and outcomes … must contain immutable operation/context identities and canonical causes, never caller permission tokens." |
| Mutable flag and overloaded `Option` on a shared seed (`guard_projection.rs:32-44`) | `ProjectionSeed` is `guard_projection.rs:31-43`, 7 fields: `token` 32, `permission_owner: Option<SymbolId>` 36, `zip_forwarding: bool` 37, `site` 38, `markers` 39, `arguments` 40, `origins` 42. Writes: `permission_owner` at `retained_candidate.rs:359`; `zip_forwarding` at `RS/value_task.rs:380` and `RS/source_alias.rs:71`. Reads: `guard_projection.rs:166`; `retained_value_eval.rs:96`, `:154`; `RS/source_uses.rs:666`. |
| About 955 lines in three projection files | `guard_projection.rs` 423 + `guard_pack_projection.rs` 260 + `retained_projection.rs` 272 = **955**. A fourth file, `RS/cycle_projection.rs` (201), is not in the figure. |

### S8

| Claim | c9255ad |
|---|---|
| Plain route returning terms, causal route returning uses, mutually recursive | Plain: `RS/source_task.rs` `request` 180-271 and `term` 273-286 (`Output::Term`). Causal: `RS/source_uses.rs` `request` 59-88 (`Output::Use`), `UseOp` 19-34. Plain calls causal at `RS/source_binding_task.rs:24-33`; causal calls plain at `SU/application.rs:1030-1038`. |
| 14 files (7,407 lines) handle both models | **Not reproducible, and attached to the wrong pair of models.** The source sentence is `Findings.md:2771`: "Token evidence touches 33 files (15,215 lines), recipes 18 files (8,626), and 14 files (7,407) handle both." It is about token evidence versus recipes, not plain versus causal. Results at c9255ad are below. |
| Scalar operators walked by three evaluators | Value walker `SU/scalar.rs` `evaluate` 34-328, `combine` 332-374, `combine_known` 376-559. Validity walker `SU/description.rs` `run` 44-165, `combine` 280-373. Plan walker `RS/scalar_task.rs` `evaluate` 112-285, `merge_comparisons` 287-320. |
| `scalar_task.rs`, 320 lines, unreachable | 320 lines. Unreachable by static reading (see S13, dead code). |

"Both models" by explicit rule (file contains both patterns, anywhere in `templates/`):

| Rule | First | Second | Both |
|---|---|---|---|
| `EvidenceId` and `RecipeId` | 21 files, 10,754 lines | 18 files, 7,891 | **11 files, 5,628 lines** |
| `_evidence\b\|EvidenceId` and `RecipeId` | 33 files, 14,654 | 18 files, 7,891 | 12 files, 6,284 |
| `Answer<TermId>` and `UseAnswer\|UseId\|UseFailure` (plain versus causal) | 13 files, 5,862 | n/a | **4 files, 3,605 lines** (`retained_selection.rs`, `RS/source_alias.rs`, `RS/source_task.rs`, `source_binding.rs`) |

### S9

| Claim | c9255ad |
|---|---|
| Three positional/default/admit schedules | (1) `binder.rs:85-119` `bind_step`, with `bind_begin` 53-67 and `bind_finish` 121-128. Two hosts: `FormedBinding` `binder.rs:130-167` (used from `binding.rs:232-267`) and `SourceBinding` `source_binding.rs:279-399`. (2) `RS/source_registration.rs:254-464` `complete`: own arity check 279-298, per-formal loop 301-460, default lookup 386-394, `store.admit` 448, environment extension 455-457. (3) `retained_candidate.rs:483-606` `retained_formal_leaf`: captured-or-default 504-561, environment extension 552-557, `admit_source` 564. It is driven from `RS/tasks.rs:299-378`. The third is per-formal capture-or-default, not positional. `binder.rs:1` itself says "One positional/default schedule". |
| 17-method supply protocol (`source_binding.rs`, 1,184 lines) | 1,184 lines. **17 `source_binding_*` functions on `Session`: 16 `pub(super)` and 1 private.** Listed below. |
| Admission split across four layers joined by a Session cache | L1 `Store::admit` `binding.rs:125-222` (doc "A single admission owner" 123-124; fails closed with `E_CONSTANT_UNSUPPORTED` 211-218). L2 `Session::admit_source` `source_binding.rs:1094-1183` (rebuilds a kind-only slot at 1110-1115 and 1144-1149). L3 `admission_pair` `RS/source_contract.rs:11-43` and scheduler `compatible` 45-66. L4 `Session::compatible` `admission.rs:35-54`. Cache: `resolve.rs:49`. A fifth slot rebuild: `source_binding.rs:1030-1035`. `retained_candidate.rs:566-573` derives the admission context inline with only Value and General; `Session::admission_context` (`source_binding.rs:1065-1092`) also has Structural. |
| Protocol errors surface as `E_INTERNAL` | `source_binding.rs:253-258` "formal slot was not scheduled"; `:270-275` "binder operand was not scheduled"; `:354-359` "pack operand was not scheduled"; `:1006-1013` "recovery operand was not scheduled". `retained_candidate.rs:510` "retained capture lost its use"; `:537` "candidate default was not scheduled". `admission.rs:47-52`. `RS/source_task.rs:144-148`. |

The 17 functions (all in `source_binding.rs`):

| # | Function | Line |
|---|---|---|
| 1 | `source_binding_graph` | 409 |
| 2 | `source_binding_causal_formed` | 459 |
| 3 | `source_binding_prefix_ready` | 495 |
| 4 | `source_binding_preformed` | 503 |
| 5 | `source_binding_slot` | 510 |
| 6 | `source_binding_admission` | 525 |
| 7 | `source_binding_supply_slot` | 577 |
| 8 | `source_binding_state` (private) | 586 |
| 9 | `source_binding_default` | 647 |
| 10 | `source_binding_request` | 679 |
| 11 | `source_binding_supply_written` | 735 |
| 12 | `source_binding_fail` | 748 |
| 13 | `source_binding_supply_default` | 765 |
| 14 | `source_binding_step` | 775 |
| 15 | `source_binding_recovery_requests` | 798 |
| 16 | `source_binding_recovery_failure` | 858 |
| 17 | `source_binding_finish` | 869 |

Callers are `SU/application.rs` (`bind` 865, 880; `drive` 978-1143; `finish` 1161-1207) and `SU/application/pending.rs:43`, `:68`. The two host structs that are moved by hand: `SourceBinding` 38-56, `SourceBindingState` 60-87, `resume`/`suspend` 111-141.

### S10

| Claim | c9255ad |
|---|---|
| First-requester table `source_depths` (`source_task.rs:252-255`) | `RS/source_task.rs:252-255` `.entry((source, environment, effects)).or_insert(depth)`. Field `resolve.rs:101`; read at `RS/source_task.rs:336`; cleared per root run at `:115`, `:158`. |
| 45 functions carry a `depth` parameter | Depends on scope. Query layer, by the adjudication's own definition (signature mentions `TaskContext` or the host cell): **63 functions, 7,873 lines; 61 take `key: Key`; 47 take `depth: usize`.** Whole engine: **108 of 807 function bodies** declare a depth parameter (104 named `depth`, 4 named `_depth`). Text counts: `depth: usize` word-bounded 107 (104 parameters + 3 struct fields at `retained_selection.rs:71`, `RS/source_contract.rs:87`, `source_binding.rs:69`); `depth + 1` 231. |
| `Store::frame(depth)` | Definition `model.rs:1025-1037` (returns `E_ALIAS_LIMIT` when `depth >= max_depth`). **21 `.frame(` call sites in 9 files**: `zip_failures/required.rs` 5, `zip_failures.rs` 4, `matching.rs` 4, `RS/source_alias.rs` 2, `guard_proofs.rs` 2, and one each in `uses.rs`, `resolve.rs`, `guard_projection.rs`, `binding.rs`. Wrapper `Session::budget` `resolve.rs:265-269`, with 8 `.budget(` call sites. |
| `reusable` 95, `execution_complete` 79, `contextual_failure` 38, `failure_at_callsite` 45 | **All four match** with `grep -rno <word> templates packs.rs intern.rs stack.rs \| wc -l` (substring occurrences). As a whole word, `reusable` is 77; the other 18 are inside longer identifiers such as `selection_reusable`. |

### S11

| Claim | c9255ad |
|---|---|
| A closure in the driver (`:442-581`) | `retained_selection.rs:442-581`, the argument of `runtime.run_closed_selective`. Correct. |
| Pointer identity as map keys (`:444`, `:469`) | Correct. `Rc::as_ptr(members) as *const Key as usize` at 444 (map `source_cycles`, 441) and 469 (map `cycle_contexts`, 439). |
| Identity token carried on the diagnostic | `Arc::new(())` at `:472`; `error.cycle_origin = cycle_origin` at `:551`; field `native/resolver/src/declarations/model.rs:297`; compared with `Arc::ptr_eq` at `RS/cycle_projection.rs:22`; copied at `RS/completion.rs:523`. |
| Three routes | (a) source cycles: `RS/source_task.rs:913-963` `cycle_error`, reached at `retained_selection.rs:443-461`; fallback `stalled` `RS/source_task.rs:288-297`, reached at `:463-465`. (b) retained-call cycles: `:466-538` using `RS/cycle_projection.rs` `prepare` and `origin`. (c) retirement fallback `run_closed`, `:582-606`, emitting `E_INTERNAL`. |
| 58 pointer-cast keys | **58** with `grep -rnoE 'as \*const [A-Za-z0-9_:<>]+ as usize' templates packs.rs intern.rs stack.rs \| wc -l`: 54 `*const Value`, 1 `*const garns_syntax::Value`, 2 `*const Key`, 1 `*const u8`. The last is `stack.rs:35`, a stack-address probe and not a key. Largest holder: `source_binding.rs`, 13. Some of the 57 are comparisons against `Diagnostic.source_node` rather than map keys (`retained_selection.rs:271`, `RS/completion.rs:297`, `retained_value_frames.rs:152`, `RS/support_task.rs:230`). |

### S12

| Claim | c9255ad |
|---|---|
| Session has 50 fields | **50**, `resolve.rs:30-105`. |
| 37 `impl Session` blocks | **37**, in 36 files (`RS/source_alias.rs` has two). Regex: `impl(<[^>]*>)? Session\b`. |
| 70 files open with `use super::*` | **73** files have a top-level line `use super::*;` (`^use super::\*;`). **77** have it at any indentation (4 more only inside in-file test modules: `stack.rs`, `retained_value_operator.rs`, `rules.rs`, `uses.rs`). Only **26** have it as their first code line. |
| `GuardProofs` has 23 fields | **23**, `guard_proofs.rs:70-94`. |
| Accessed 260 times from 26 files | **257 occurrences on 256 lines in 25 files** for `guard_proofs\s*\.` on one line. **282 in 27 files** when method chains broken across lines are included. |

### S13

| Claim | c9255ad |
|---|---|
| 1,796 lines of parity harness with no production caller | **1,796** = `parity.rs` 558 + `parity/historical.rs` 367 + `parity/retained.rs` 500 + `parity/retained/{concepts 95, metrics 58, recipes 175, supports 43}`. Compiled unconditionally: `mod.rs:27` `mod parity;`, `mod.rs:55` `pub use parity::replay_plain;`. Sole entry `replay_plain`, `parity.rs:32`. No caller in `native/resolver/src` or `native/parser/src`. Callers are five test files: `g6au_retained_concept_resources.rs`, `template_concept_parity.rs`, `template_historical_parity.rs`, `template_parity.rs`, `template_supports_parity.rs`. `declarations/parity.rs` (172 lines) is a separate file and not in the figure. |
| 826-line prototype | `native/resolver/src/prototype.rs`, 826 lines; `native/resolver/src/lib.rs:10` `pub mod prototype;`. It is outside `templates/` and outside the 31,648 lines. It **has** a non-test caller: `native/parser/src/prototype.rs:13` imports `garns_resolver::prototype::{resolve, Outcome, Term}`, registered for Python at `native/parser/src/lib.rs:185-187`. |
| `RouteAudit` never written | **Imprecise.** Details below. |
| 102 counter fields of which 11 are read by production | **102 fields** (`model.rs:383-504`). "11 read" is not reproducible as reads. Details below. |
| Dead planner and eligibility code (about 900 lines) | **890 lines by static reading.** Details below. |
| 186 identifiers named `retained` | **188** distinct identifiers contain "retained" (case-insensitive, regex `[A-Za-z_][A-Za-z0-9_]*`, comments and strings included; 1,096 occurrences). **184** with comments and strings blanked (1,004 occurrences). 117 are declared items (`fn`, `struct`, `enum`, `mod`, `type`, `const`, `trait`). 48 files have "retained" in their path (17,653 lines). |

**RouteAudit** (`resolve.rs:19-26`; Session field `resolve.rs:62`):

| Field | Written | Read |
|---|---|---|
| `root` | never | gate `native/resolver/src/resolved_graph/build.rs:224`; in-file test asserts (`native/resolver/src/application.rs:404`, `guard_proofs.rs:739`, `retained_requirements.rs:99`, `retained_support_composition/exact.rs:606`, `SU/scalar.rs:607`) |
| `in_task` | never | same gate; asserts on the adjacent lines |
| `scheduler` | `RS/source_task.rs:327-331`, once per source task | tests |
| `helpers` | `resolve.rs:273-275` (`bounded_helper`); only caller `source_binding.rs:1101` (`"admission"`) | tests |

The whole struct is cloned into the graph at `resolved_graph/build.rs:267`, exposed at `resolved_graph/mod.rs:252`, and all four fields are exported to Python at `native/parser/src/resolved_graph.rs:525-533`. A related observation table, `route_selections` (`resolve.rs:60`), is written at `RS/source_binding_task.rs:74` and read at `resolve.rs:279-284`.

Corrected wording: "`RouteAudit.root` and `.in_task` are never written; `.scheduler` and `.helpers` are."

**Counters** (`store.counters`, `model.rs:546`). Scope: `native/resolver/src` and `native/parser/src`, excluding `#[test]`/`#[cfg(test)]` regions, the parity harness, `declarations/` and `prototype.rs` (which have their own `Counters` structs).

| Measure | Result |
|---|---|
| `counters.<field>` sites | 161 |
| `+=` | 140 sites on 80 fields |
| plain `=` | 13 sites on **11 fields** (`guard_proofs.rs:502-509`, eight fields; `retained_selection.rs:628`; `RS/source_task.rs:256`; `RS/call_task.rs:168`, `RS/member_task.rs:231`, `RS/support_task.rs:149`) |
| `Cell` updates | 3 sites on 2 fields (`model.rs:885`, `:906`; `retained_eligibility.rs:24`) |
| self-reads inside `x = x.max(..)` | 5 |
| Reads used for a decision or an output | **0** |
| Fields written | 93 |
| Fields never written | 9: `retained_preflight_requests`, `retained_preflight_headers`, `retained_preflight_edges`, `retained_preflight_propagations`, `retained_member_roots`, `retained_deferred_selections`, `reporting_roots`, `reporting_nodes`, `reporting_path_steps`. The three `reporting_*` are updated only by the parity harness; `retained_member_roots` and `retained_deferred_selections` occur nowhere in `src` besides the definition. |
| Fields read by the parity harness | 61 (`parity/retained/metrics.rs:6-57`, `parity.rs:280`) |

The "11" appears to be the 11 fields with a non-`+=` site. All of those are assignments.

**Dead code by static reading** (not by coverage):

- `run_graph` (`retained_selection.rs:419`) has two callers, `RS/source_task.rs:120` and `:163`, and both set `source_active = true` first (`:119`, `:160`).
- The planner is entered only from inside a task: `RS/tasks.rs:458-462` and its wrapper `retained_expression_plan.rs:482`.
- So the returns at `retained_expression_plan.rs:306-327` and `:337-345` always fire, and `ExpressionKind::Scalar` is never constructed (its only construction is `:353`).

| Unreachable | Lines |
|---|---|
| `retained_expression_plan.rs` 328-332, 346-353, and functions 423-472, 487-501, 507-523, 527-547, 549-565, 578-605, 607-702 | 257 |
| `retained_eligibility.rs` functions 62-67, 70-79, 86-130, 133-138, 140-164, 203-243, 246-263, 267-287, 291-303, 307-329, 331-397 (their only entries are the functions above or each other) | 275 |
| `RS/scalar_task.rs` (dispatch arm `RS/value_task.rs:58-60`) | 320 |
| `constructor_uses.rs:22-41` `retained_plain_constructor` (only caller `retained_expression_plan.rs:601`) | 20 |
| `retained_value_eval.rs:49-66` `retained_value_leaf` (only caller `RS/scalar_task.rs:144`) | 18 |
| **Total** | **890** |

### S14

| Claim | c9255ad |
|---|---|
| 7 files over 1,000 lines | **7**: `SU/application.rs` 1,210; `source_binding.rs` 1,184; `RS/source_task.rs` 1,157; `uses.rs` 1,151; `matching.rs` 1,110; `model.rs` 1,038; `native/resolver/src/packs.rs` 1,030. |
| 45 functions over 120 lines, holding 27% of the engine | **45 non-test functions, 8,550 lines, 27.0%** of 31,648. Including two test functions (`retained_support_composition/exact.rs` `check_exact_element_cache` 375-610, 236 lines; `execution/tests.rs` `fixture` 71-196, 126 lines): 47 functions, 8,912 lines, 28.2%. |
| Method | Length is counted from the line of the `fn` keyword to its closing brace, inclusive. Attributes and doc comments are excluded. Comments and strings are blanked before brace matching. A nested function is counted separately only if it is itself over 120 lines (none is). |
| `tasks.rs::task` is 436 lines | `RS/tasks.rs:4-439`, **436 lines**. It is the longest. |

Ten longest non-test functions: `RS/tasks.rs` `task` 436 (4-439); `RS/call_task.rs` `run` 411 (9-419); `SU/application.rs` `complete` 335 (333-667); `SU/scalar.rs` `evaluate` 295 (34-328); `SU/application.rs` `apply` 287 (11-297); `parity.rs` `replay_plain` 266 (32-297); `RS/completion.rs` `concept_task` 244 (5-248); `RS/source_uses.rs` `symbol_use` 237 (244-480); `RS/member_task.rs` `formal_call` 225 (418-642); `RS/source_contract.rs` `discharge` 221 (68-288).

---

## 1.3 Open gaps

### E_SCHEDULER_UNSUPPORTED

All 15 cited lines are correct for `templates/`. Two more sites exist in `native/resolver/src/application.rs`, outside the engine, so the crate total is 17.

| # | file:line | Message | What it rejects |
|---|---|---|---|
| 1 | `RS/source_task.rs:205` | "creation is unavailable in read-only source evaluation" | A `Source::Creation` request with `effects == false` (test at 201) |
| 2 | `RS/source_task.rs:693` | "source reference step is not migrated" | Any plain reference step other than the handled ones (catch-all arm, 691) |
| 3 | `RS/source_task.rs:872` | "bare source concept is not migrated" | A plain reference that names a concept without applying it (870) |
| 4 | `RS/source_task.rs:995` | "source member needs a completed selection" | A member read on an application with no entry in `selected` (992) |
| 5 | `RS/source_creation.rs:71` | "pending component construction is not yet published" | `create` whose definition term is still dependent (69) |
| 6 | `RS/source_creation.rs:81` | "creation requires a completed selection" | `create` of an application with no entry in `selected` (78) |
| 7 | `RS/source_creation.rs:99` | "creation has an unbound captured input" | `create` whose selected body fails `closed_inputs` (97) |
| 8 | `SU/application.rs:167` | "causal receiver needs index/builtin support" | A causal application whose receiver is none of the handled term shapes (catch-all, 163) |
| 9 | `SU/application.rs:381` | "pending causal source binding is not migrated" | A causal application whose binding is not `Binding::Bound` (373-377) |
| 10 | `SU/application.rs:454` | "concrete selection during registration is not migrated" | A selection needed while `registered` is false (450) |
| 11 | `RS/source_uses.rs:276` | "direct creation references in canonical or probe evaluation are not yet supported" | A causal reference to an instance when `key.effects` is false (269) |
| 12 | `RS/source_uses.rs:793` | "causal pack index has not migrated" | A causal reference step that is neither a member nor a bracket (catch-all, 789) |
| 13 | `SU/scalar.rs:303` | "causal scalar form {rule} is not migrated" | A scalar rule that is neither a handled operator nor `number`/`string`/`true`/`false` (299) |
| 14 | `SU/description.rs:162` | "source validity form {rule} is not migrated" | A validity description for an unhandled scalar rule (fall-through, 159) |
| 15 | `RS/source_signature.rs:72` | "component default must be an authored reference" | A component formal's default that is not a reference spine (65-69) |
| outside | `native/resolver/src/application.rs:162` | "inherited consumer configuration is not yet selected" | A selected target with a `base_spec` |
| outside | `native/resolver/src/application.rs:313` | "selected consumer clause is not yet checked or published" | Consumer clauses |

### Token-text comparison

| Claim | c9255ad |
|---|---|
| `specializations.rs:225` | Correct. `guard_key` 225-265 turns a specialization's `requires` clauses into a list of `(token.kind, token.text)`, with formal names replaced by `<formal:i>` (246-254). Clauses are gathered at 113-125; the key is built at 138 and extended with formal constraints at 150-153. It is compared by map equality in `Registry::register_normalized` (`matching.rs:76-88`); a duplicate gives `E_DUPLICATE_SPECIALIZATION` (`specializations.rs:154-183`). |
| `admission.rs:138` | **Does not show a comparison of clauses.** `admission.rs:138-159` `structural_requirement_complete` detects a `requires` token by text (149) and fails with `E_CONSTANT_UNSUPPORTED` "member requirement needs the condition evaluator" (151-156). `resolve.rs:301-306` has the same detection, for `transparent`. |
| The second real comparison site | Formal constraints in family-signature compatibility: `binding.rs:330-338` compares `constraint_spelling` ids, inside `satisfies_at` 274-352. `model.rs:991-994` says "H2 uses exact token spelling rather than semantic constraint equality". The spelling is built from descendant tokens at `RS/source_signature.rs:43-49`. |

**Corrected wording.** Specialization requirement clauses are compared by token text for duplicate detection (`specializations.rs:225-265`), and formal constraints by token spelling for family-signature compatibility (`binding.rs:330-338`). A required member that carries a `requires` clause is rejected unevaluated (`admission.rs:138-159`).

### Named-concept boundary and the 20 concept cases

| Item | Recorded at c9255ad |
|---|---|
| Named-concept boundary difference (X-6) | `dev-docs/RustResolver-Continuation-Findings.md`: table row at line 12; section "X-6 named-concept boundary expectations, 1 November 2026" from line 24. |
| The 20 concept cases | `dev-docs/RustResolver-Continuation-Log.md:582` (table row "Concepts (supplementary) \| 84 \| 64 Python matches, 20 Python differences") and `:585`, under "Checkpoint G6AU-D28-I5-C3" (heading at line 558). |

**The two items overlap.** Line 585 reads: "The 20 concept differences are unchanged from I5-C1 and remain without an approved-difference rule. Twelve are `authored-concept-body-error` (finding X-6), four are `ambient-pending-body` (Rust pending under D-20) and four are `truth-versus-validity-causes` (hard current-caller E_MEMBER). They need an operator decision; they are not repaired here." Twelve of the 20 are X-6, so "one difference and 20 cases" counts X-6 twice.

---

## 1.4 Evidence failures

| Claim | c9255ad |
|---|---|
| "Since `6d820a6` the variadic tests compare against graph JSON snapshots that the implementation can rewrite" | `6d820a6` (2 November 2026, "Complete resolver graph golden migration with contexts and failed roots") is an ancestor of c9255ad. It removed the last six `.expected` readers: `git grep '\.expected"' 6d820a6^ -- native/resolver/tests` lists `scheduler_variadics.rs:140`, `:316`, `:324` and `template_goldens.rs:64`, `:69`, `:74`; the same grep at `6d820a6` and at c9255ad returns nothing. The migration began earlier the same day (`b08656d`, `c56ecf3`). At c9255ad, `native/resolver/tests/data/templates/README.md` says the `.expected` files "are retained historical evidence and are no longer read by acceptance tests". |
| The rewrite path | `native/resolver/tests/support/graph_golden.rs:67-71`: the snapshot file is overwritten from the implementation's own output when `GARNS_UPDATE_GRAPH_GOLDENS=1`. The comment at line 67 says "Explicit developer action; ordinary test execution never rewrites evidence." Snapshot users at c9255ad: `scheduler_variadics.rs` and `template_goldens.rs`. |
| "The 140 hand-written rows pass, but only 2 expect an error" | **140** rows in 10 files under `native/resolver/tests/data/templates/`: alias_patterns 7, alias_probes 10, argument_probes 28, defaults 3, expansions 5, family_patterns 10, family_probes 6, index_probes 10, nested_probes 59, peeling 2. **2** error rows: `family_patterns.expected:3` and `:10`, both `error E_NO_SPECIALIZATION`. "Pass" rests on the review's own runner (NOTES.txt; `rows-c9255ad.log:622`), not on a test in the commit. |
| "349 counter reads in 35 test files" | **349 occurrences of `counters.` in 34 files**: 348 in 33 of the 58 top-level test files, plus 1 in `tests/support/mod.rs`. Regex `counters\.` over `native/resolver/tests/*.rs` and `tests/support/*.rs`, excluding the three non-commit files. Two cautions: reads through an alias are not counted (`support/mod.rs:66-202` reads about 100 fields as `c.<field>`), and `declarations.rs`, `packs.rs`, `name_lookup.rs`, `prototype.rs` read other `Counters` structs. With the regex `\bcounters\b`: 428 occurrences in 40 files. |
| "172 route-audit references" | **172 occurrences of `route_audit` in 20 files**: 157 in 18 top-level files, plus `support/graph_golden.rs` 10 and `support/mod.rs` 5. |
| "Of 58 test files, 7 touch no internal at all" | 58 files and 489 `#[test]` confirmed. "7" holds only under definition B below, and three of those seven are themselves tests of internal types or parity observers. |
| "The Python frontend rejects every pack form" | `garns/frontend/resolver.py:16-31` at c9255ad (`PACK_ROLES`, `reject_pack_syntax`, emitting `E_UNSUPPORTED_REFERENCE_CONTEXT`); called at `resolver.py:844` and `garns/frontend/analysis.py:102`. |

Definitions of "touches an internal" and their results:

| Definition | Files touching none |
|---|---|
| A. No `counters`, `route_audit` or `route_selections`, directly or through `support::assert_scheduler_roots`, `support::counters` or `graph_golden::check` (which assert them) | 8: `application_graph.rs`, `containment.rs`, `g6au_admission.rs`, `import_paths.rs`, `reproductions.rs`, `substitution.rs`, `template_historical_parity.rs`, `template_supports_parity.rs` |
| **B.** A, and no access to the Session fields `.store`, `.uses` or `.core` | **7**: A minus `reproductions.rs` (`reproductions.rs:81` reads `s.uses.environment_steps`) |
| C. B, and no engine term types (`Term::`, `TermId`), no parity or link entry point (`replay_plain`, `link_program`) | 2: `application_graph.rs`, `g6au_admission.rs` |

Under B: `substitution.rs` is a unit test of `templates::uses` and `Term` interning; `template_historical_parity.rs` and `template_supports_parity.rs` call `replay_plain`; `import_paths.rs` calls `declarations::link_program`; `containment.rs` uses `TermId` only as an opaque result. Direct-text definition (no `counters`, no `route_audit`, helpers not followed): 11 files.

## Could not establish
- Why the wrong numbers are wrong. I did not read the lane working directory, so I cannot confirm from the tree that the stale citations are working-tree numbers. The shifts are consistent with it: source_binding.rs cites are +23 against c9255ad (838-849 vs 815-826, 926-933 vs 903-910, 1071-1082 vs 1048-1059, 737 vs 714); source_uses/application.rs +110 (1066-1070 vs 956-960); source_uses/scalar.rs +78 (604-609 vs 526-531); source_uses.rs +200 (861-883 vs 661-683).
- S8 '14 files (7,407 lines) handle both models'. No rule I tried reproduces it at c9255ad. The source sentence (codebase-review-2026-11-14/Findings.md:2771) is about token evidence versus recipes, and its other two figures (33 files / 15,215 lines; 18 files / 8,626 lines) also do not match c9255ad line totals (18 files containing RecipeId hold 7,891 lines), so the figures may come from another tree. Closest results: EvidenceId and RecipeId in one file, 11 files / 5,628 lines; plain and causal signatures in one file, 4 files / 3,605 lines.
- S13 '11 counters read by production'. Not reproducible as reads. In non-test, non-parity code no counter is read for a decision or an output. The only match for 11 is the number of fields that have a plain '=' assignment site.
- S4 '14 direct comparisons'. I find 13 in non-test engine code (11 equality or set tests and 2 substring tests) plus 2 in the parity harness. I cannot tell which 14 were meant.
- S4 '59 places'. I find 56 constructions with a closed argument (54 outside test code), plus one conditional. I cannot reproduce 59.
- S12 '70 files' and '260 accesses from 26 files', and S13 '186 identifiers'. Nearest reproducible values are 73 (or 77, or 26 by a stricter reading), 257 in 25 (or 282 in 27), and 188 (or 184).
- 1.4 '7 files touch no internal'. The draft's definition of 'internal' is not stated and I did not find the figure in the 14 November review. It is reproducible only under definition B in the facts.
- W2 and W3 mechanisms are derived by reading the code and are consistent with the recorded probe log (gap-oracle/defects-c9255ad.log). I did not run or instrument anything. In particular I did not observe the two map keys in W2 at run time.
- W3: I did not trace which of the seven call sites the probe programs actually pass through. By reading, the expansion shape goes through check_expansion_siblings (SU/application.rs:899-964, called from :843-856) and the result is cached by RS/source_alias.rs:105-118.
- The dead-code total (890 lines) and 'scalar_task.rs is unreachable' are by static reading of callers and of the source_active flag, not by a coverage run.
- 'First seen after e6f7502' (W1, W2) and 'present at e6f7502' (W3) rest on the recorded logs defects-e6f7502.log and NOTES.txt. I did not inspect e6f7502 code.
- 'The 140 hand-written rows pass' rests on the review's own runner (handwritten_rows.rs, not part of the commit) and its log rows-c9255ad.log:622. No test in c9255ad reads the .expected files.
- Whether the three additional drop sites I list under W3 (SU/builtin.rs:75-82, SU/recovery.rs:99-101 and 133-139) produce a wrong answer for any program. They are read from code only.

## Corrections to reviews
- Consistency P3-1, W1 ('the test is at :714-720'): correct as a range. More exactly, the conditional is source_binding.rs:714-720 and the disjunct that can never be true is `state.offset != 0` on line 714; the other disjunct (`preformed.contains_key`, 715-717) is live. Line 737 at c9255ad is a parameter line of source_binding_supply_written, as the review says.
- Consistency P3-1, W1: the review does not say that `:711-713` is itself a valid c9255ad location. It is: the let-else early return of the fixed-formal branch of source_binding_request. The draft's error there is the label 'stub'; the stub is `form`, source_binding.rs:261-276.
- Consistency P3-1, W3: all seven callers it lists are confirmed (retain_required_failure at SU/application.rs:960, source_binding.rs:1059, SU/scalar.rs:530, SU/description.rs:350, SU/recovery.rs:106, index_uses.rs:67, retained_value_eval.rs:490). Four of them are under retained_selection/source_uses/, which the review's short names do not show; `application.rs` alone is ambiguous with native/resolver/src/application.rs.
- Consistency P3-1, S10 ('45 depth parameters is the adjudication's count for the 61 query-layer functions'): by the adjudication's own definition (signature takes a TaskContext or the host cell) c9255ad has 63 functions, 61 with `key: Key` and 47 with `depth: usize`. These are the adjudication skeptic's figures (Findings.md:2920), not 61/45. The review's '107 occurrences of depth: usize' is right as a word-bounded count: 104 function parameters plus 3 struct fields. Counting functions, 108 of 807 declare a depth parameter (104 `depth`, 4 `_depth`). '231 depth + 1 sites' is right.
- Consistency P3-1, S10 ('Store::frame(depth) is also charged in synchronous recursion'): correct. There are 21 `.frame(` call sites in 9 files and 8 `.budget(` call sites; definition at model.rs:1025-1037.
- Consistency 'Counts re-run that matched', E_SCHEDULER_UNSUPPORTED '15, at exactly the 15 cited lines': correct for templates/. Two further sites exist at native/resolver/src/application.rs:162 and :313, so the crate has 17.
- Consistency tolerance note ('use super::* 73; GuardProofs 257 in 25; retained 188'): all three reproduce exactly with single-line regexes. Two refinements: 77 files have `use super::*;` at any indentation; guard_proofs accesses are 282 in 27 files when chains broken across lines are counted.
- Consistency P3-1, S5 ('source_binding.rs:838-849 iterates inputs and classifies nothing'): confirmed (836-855 at c9255ad). The classification the draft meant is at source_binding.rs:806-833.
- Consistency P3-1, S6: confirmed. dev-docs/Resolver-ZipFailure-Design.md:15 reads 'a general new Boolean proof algebra is not adopted by this proposal'.
- Consistency P3-3: 'matching.rs::match_at is about 209 lines' and 'execution/tests.rs::fixture is about 126' are exact (304-512 and 71-196).
- Safety review line 80 (RouteAudit): confirmed, with path precision. `scheduler` is written at retained_selection/source_task.rs:327-331 and `helpers` at resolve.rs:273-275 (the increment is line 274); `root` and `in_task` are never written. `helpers` has a single caller, source_binding.rs:1101.
- Safety review line 313 ('The 40 test files read counters 392 times'): 392 is the number of occurrences of the word `counters` in the 40 support-driven test files, 32 of which contain it. It includes calls to `support::counters(` and local names. Field reads written as `counters.` number 326 in 27 of those files, and 349 in 34 files across all of tests/ including support.
- Neither review notes that the draft's 1.3 line 'One named-concept boundary difference and 20 concept cases' double-counts: dev-docs/RustResolver-Continuation-Log.md:585 at c9255ad states that twelve of the 20 concept differences are finding X-6.
- Neither review notes that S8's '14 files (7,407 lines)' is taken from a sentence about token evidence versus recipes (Findings.md:2771), not about the plain and causal routes the row describes.
- Neither review notes that the 826-line prototype in S13 has a non-test caller in a reference-only crate: native/parser/src/prototype.rs:13, registered at native/parser/src/lib.rs:185-187.
