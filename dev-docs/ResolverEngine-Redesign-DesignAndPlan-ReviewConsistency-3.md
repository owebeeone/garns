# ResolverEngine-Redesign-DesignAndPlan — CONSISTENCY-AXIS RE-VERDICT, ROUND 3

**Review object:** `/Volumes/projects/limbo/garns-wz/garns/dev-docs/ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`, sha256 `de7d459eeaa56942ff9f95f20aed1a901b49c892f286335b700014bb356786f6`, revision 3, 1,035 lines, dated 15 November 2026. I checked every hash in the revised tuple at the start and at the end, and none changed:
- `RemPlan-2.md`: `3217300320f5…`
- `evidence/DRAFT-revision-2.md`: `97da2678bd70…`
- `ReviewSafety-2.md`: `bce54de7ff3e…`
- `ReviewConsistency-2.md`: `dda732de4635…`
- the five evidence files

**Baseline:** garns `c9255ad5e2ee0a01e610a49c9dee29b932d5c471`. I read code only through `git -C …/garns-wz-resolver-unification/garns show c9255ad:<path>` and `git grep … c9255ad`, and documents through `git show c9255ad:dev-docs/<file>`.

**Date:** 15 November 2026

**Axis:** Consistency. I checked the document against its controlling graph: the code at `c9255ad`, the contract, the decision records, its own sections and the merged remediation plan. The review is independent, adversarial and read-only. It is the same reviewer as round 2, with that context intact. The other axis's round-2 report was read as context only. The lane owner files this report verbatim.

**Verdict: NO-GO.** 0 P0, 0 P1, 1 P2 (P2-8), 1 P3 (P3-18). All of my round-2 findings are closed except two partial closures, and each of those has its remaining part re-filed here.

P2-8 is a regression introduced by the P2-7 remedy. The owned sets were narrowed to "the classifying candidate" and inherited bindings were made "not owned at any boundary". That leaves no owned set for a `supports` probe inside a primary requirement or a concept body. Pinned D-9 row 13, which is in the Phase 3 slice set, then changes from `E_TEMPLATE_REQUIREMENT` to `E_MEMBER`.

Neither finding is architectural. Both have bounded text remedies. I pre-commit to GO on a revision that resolves P2-8 as specified.

---

## 1. Prior-finding closure table

| ID | Disposition claimed | Re-run on revision 3 | Status |
|---|---|---|---|
| P2-6 | The shared-versus-projected split is now decided by edge labels. Applications in guards, requirements and concept bodies are requested under their phase label. There is a derivation table. | Under §2.8 as written, every edge between members of the four test SCCs carries a selection-phase label, so every one is projected. The results below match the pins, except one query: `:580-625` with the literal candidate first, query `Zero` (P3-18). | Closed for the root cause (the family predicate). The remaining part is P3-18. |
| P2-7 | Owned sets hold only the candidate's own inputs. No producer-frame boundary. Member probes are transparent. DR-12 defaults to "not owned". | `Closed[Good].Result`: hard `E_MEMBER`. `scheduler_aliases.rs:144-182`: `Outer` is hard `E_CONSTANT_RUNTIME`, `Use` gives `Text`, `Good` gives `Integer`. `scheduler_variadics.rs:621-633`: `good`, `missing`, `independent` and `absent` all as pinned. `Holder[Missing].Result` is hard, but with the wrong code. The remedy also removed the owned set that requirement-level probes rely on. | Partly closed. The remaining part is P2-8. |
| P3-3 | Edits for lint residue. | `model.rs` 200, 248-249, 295, 300, 374, 911-913; `binding.rs:482`; `matching.rs:1090`; `execution/tests.rs:736` are all listed in §2.10. Lines 442 and 444 lie inside `Counters` (383-504), which is removed. No other carried file has banned words, unlisted `unreachable!`, pointer keys or code comparisons. Only `match_at` and `fixture` exceed 120 lines, and both are handled. | Closed |
| P3-11 | Mandatory operands are defined, R15 is amended, the case is authoritative, and §6 is corrected. | §2.5 defines the operands and states the change. §2.7 derives hard `E_MEMBER` against `c9255ad`'s `Text`. §6 now lists the intended changes. One residual note: the design still calls the fact sheet's R1–R21 "normative" without saying that its own R15, R14 ownership and member-node R2b supersede them. This is folded into P2-8's correction. | Closed |
| P3-12 | Pending rules are stated, and the `Holder` half is derived. | The §2.5 Pending bullets cover formation (`SU/application.rs:933-935`), Boolean operators, selection (`completion.rs:341-344`) and D-20 (2a). The §2.7 row for `outer = Holder` gives `E_MEMBER` for the hard variants and `Text` for `Items.AlsoMissing...`, as pinned. | Closed |
| P3-13 | Step 5.2 includes every compile-level test edit and builds every target before commit. | `support/mod.rs`, `scheduler_variadics.rs`, `resolved_graph.rs:61` and `verify_deferred_composition` are named. Step 5.4's targets compile on the 5.2 candidate. Note: the named list is narrower than the "every test edit" rule. For `cargo test -p garns_resolver` to build, step 5.2 also needs the four `template_*parity.rs` files (`replay_plain`) and the counter reads in about 33 other files, which overlaps step 5.3a. | Closed |
| P3-14 | The failed formal slot is added. | Listed as the third closed result in §2.6, citing `retained_candidate.rs:494-502`. | Closed |
| P3-15 | Free memo hits; `Run` if any condition is a limit; derivations; the `failure_at_callsite` role corrected. | §2.3 change 3 and §2.8 (citing `support_task.rs:90-103` and `source_task.rs:339-348`) make memo hits free. The `Run` rule in §2.4 covers any condition with `Limit`. `Shallow` then `Deeper = Loop[112, true]` succeeds. `:220-240` and the concept countdown (88 levels needed against 64) hold. | Closed |
| P3-16 | `effects` added to the `Creation` key. | The §2.9 keys for `Creation`, `AliasBody`, `Member` and `Reference` all carry `effects`. §2.8 cites `scheduler_components.rs:130-141` and `:227-256`. | Closed |
| P3-17 | DR-2 and DR-8 marked changed, and re-confirmed in step 1.1. | Both rows of §2.11 say "Re-confirm in step 1.1", and step 1.1 says it obtains that re-confirmation. | Closed |

### P2-6 derivations from §2.8 as written

| Test | Derivation | Matches pin |
|---|---|---|
| `:46-86`, self | `Loop[1]` is re-entered by its own Concept edge on line 1, giving `E_CONCEPT_CYCLE` on line 1. | Yes |
| `:46-86`, mutual | `Loop` is re-entered by `Other`'s body edge on line 2, so `Bad` is line 2. `Other` is re-entered by `Loop`'s body edge on line 1, so `Peer` is line 1. | Yes |
| `:91-150`, part 1 | `C[1]` is re-entered by `M[1]`'s Candidate(0) edge at 3:60, giving `E_CONCEPT_CYCLE` 3:60. `M[1]` is re-entered by `C[1]`'s Concept edge at 1:40, giving `E_ALIAS_CYCLE` 1:40. | Yes |
| `:91-150`, part 2 | `M` keeps Candidate(0) over Candidate(1), so `M → Q` (5:60). With `Q → C` (3:40) and `C → M` (1:40), C gets 3:40, M gets 1:40 and Q gets 5:60. P is on a path into the cycle and inherits C's 3:40. | Yes |
| `:156-195` | `Root` is outside the SCC. Its first hard candidate in registration order wins: concept first gives 3:60, otherwise 1:40. | Yes |
| `:580-625`, generic first | `Zero` and `One` are re-entered at 1:40 (`E_ALIAS_CYCLE`). The `Concept*` queries are re-entered at 3:60. | Yes |
| `:580-625`, literal first | `One` is 1:40. The `Concept*` queries are 4:60. `Zero` is not derivable (P3-18). | Partly |

## 2. Changed-range analysis (revision 2 to revision 3)

The diff is about 125 KB and touches §0, §1.1, §1.3, §§2.1–2.11, §§3.1–3.11, §4, §6 and the header.

**Changes that match the dispositions:**
- `EdgeLabel` added to `Cx::get` and `Cx::all`; free memo hits; the §2.4 `Run` rule.
- The §2.5 mandatory-operand and Pending blocks, and the amended R15.
- The §2.6 owned-set restatement, member probes and barrier rows.
- The §2.7 authoritative cases.
- The §2.8 labels, cycle predicate, derivations, limits and effects.
- The §2.9 `Apply` family and `instance_count`.
- The §2.10 lint edits and the 5,710/163 split.
- §2.11: DR-2 and DR-8 marked for re-confirmation, and DR-12 and DR-13.

**Safety-axis items, checked for consistency only:**
- the oracle as its own workspace with six permitted edits;
- the `Step`, comparison, capture contract and case scope;
- growth generators and lint rules;
- steps 0.1a–b, 0.7, 1.2a–c, 4.20, 5.2 and 5.4.

DR-13's citations exist: `VariadicTemplates-ImplementationPlan-DRAFT.md` D2 is at line 115 and D3 at line 134, and contract row T-L105 is at line 136.

**What goes beyond its disposition.** The RemPlan describes P2-7's remedy as "owned sets hold only the classifying candidate's own actual inputs" and DR-12 as "not owned for either condition kind". The revision applies both at every boundary ("Not owned at any boundary"). It also drops the supports row that previously covered probes outside candidates. My round-2 remedy text ("not owned for either kind") was scoped to a candidate's probe, but it did not say so. That over-reach causes P2-8.

**Architectural classification.** The query-contract change (`EdgeLabel`) was inside P2-6's specified remedy. P2-8 is a regression in one table of §2.6 and one DR row. The classification function, the condition algebra and the runtime are unchanged, and the fix is text. P3-18 is a missing sentence in the cycle policy.

**NEW-ARCHITECTURAL root causes: none.**

## 3. New findings

### [P2-8] A `supports` probe that is not a candidate's own has no owned set, and DR-12's "not owned at any boundary" flips pinned D-9 row 13 (NEW-NON-ARCHITECTURAL)

**Location.**
- §2.6: the lead sentence "An owned set holds only the classifying candidate's own actual inputs"; the boundary table, which has rows only for "A candidate's own checks", "A `supports(...)` probe of a candidate" and `evaluate`; "Not owned at any boundary: Inherited lexical bindings … (DR-12)".
- §2.1 principle 4.
- §2.5 R14 (`supports` is always a classifying boundary) and R18.
- §2.11 DR-12.
- §2.7: D-9 rows 1–20, the second authoritative case, and the trailing program at `probe_sources.rs:312-323`.

**Violated invariant.**
- The pinned outcomes of `probe_sources.rs:216-325`. All 20 D-9 programs are hard `E_TEMPLATE_REQUIREMENT` at line 3. In the trailing program, `A` equals `D` and `B` is `E_TEMPLATE_REQUIREMENT`.
- §0: decided rules and pinned behaviour stay in force.
- §2.7's own derivations, which assume that a `supports` probe inside a primary requirement yields `false`, with that requirement's V as the cause (R18). It does not yield a failure.

At `c9255ad` a primary requirement runs in a frame whose owner is `None`. Every input of that frame carries the frame token, including inherited bindings, and the probe token decorates the whole environment (`dependence-rules-and-d9.md` §1.6 and §3.3, row 13).

**Reproduction.**
- **D-9 row 13** (`probe_sources.rs:267-270`), which is in the Phase 3 slice set. The definition is `module Outer[module X, module Y] {public module Need[module Z] requires supports(Y.Key) {}}`, the call is `Outer[M, Missing].Need[M]`, and the pin is `E_TEMPLATE_REQUIREMENT`.
  - Inside `Need`, the probe `supports(Y.Key)` reads `Y`, which is inherited from `Outer`. Under §2.6, inherited bindings are "not owned at any boundary", so the failure `AnyOf{(Root(Y), M)}` cannot be satisfied and is hard.
  - The hard result of an inner `supports` probe is closed, so `Need[Missing]` fails with `E_MEMBER`, not with a false requirement.
  - At `Choose`'s probe the result is hard `E_MEMBER`, against the pinned `E_TEMPLATE_REQUIREMENT`.
  - §2.7's row 13, "`(Y, M)`, with `Y` inherited (R5) | `Missing`, found in the receiver", contradicts §2.6.
- **D-9 rows 1–12 and 14–20, the trailing program, and `Literal[Present]`.** Each relies on `Need[...] requires supports(X.Key)` being false, with cause `(X, M)` on `Need`'s own formal. No candidate exists at that probe, so §2.6 as written gives it no owned set.
  - Read literally (nothing owned), row 1 becomes `E_MEMBER`, `Forward[Missing].Result` (pinned `Integer`) becomes an error, and `B` becomes `E_MEMBER`.
  - The same gap covers a `supports` probe in a concept body. For example, under §2.6 a concept whose body is `supports(X.Key)` fails instead of being false when its argument lacks the member.
- **The second §2.7 authoritative case**, `Holder[Missing].Result`, has the same inner shape as row 13: `Need[Z] requires supports(Y.Key)` with `Y` inherited.
  - Under row 13's pinned semantics, `Need[Missing]`'s requirement is false with the ambient cause `(Root(Y), M)`. At `Select`'s candidate probe that ambient atom is not owned (DR-12), so the result is hard with `Need`'s `E_TEMPLATE_REQUIREMENT`.
  - §2.7 records hard `E_MEMBER`. That code is my round-2 error, which revision 3 copied, and I correct it here. The hardness was right.

**Impact.** A slice-set row fails at the Phase 3 gate. Worse, it could be filed as "oracle wrong under DR-12" and recorded as a defect in the oracle. An owner ruling on DR-12 as now worded ("at any boundary") would approve a change to a pinned, decided outcome. The basic truth semantics of `supports` in requirements and concept bodies is unspecified.

**Required correction.**
1. Add a boundary row to the §2.6 table: a `supports` probe inside a primary's `requires all` or `requires`, a concept body, or another non-candidate producer. Its owned set is every binding of that instance's environment, including inherited bindings and its own defaults. The atoms it does not own are closed text written in the probe and a callee's omitted default. No candidate is rejected there, so contract line 7 does not apply.
2. Restrict "Not owned at any boundary" and DR-12's default to a candidate's own checks and a candidate's `supports` probe, and amend the lead sentence and principle 4 to match.
3. Correct the code in the `Holder[Missing].Result` authoritative case to `E_TEMPLATE_REQUIREMENT`.
4. In §2.5, say which fact-sheet rules this design supersedes: R2b (the member node), R14 (probe-token ownership) and R15 (the validation test).

**Closure test.** From the §2.6 table alone, §2.7 derives:
- D-9 rows 1 and 13 with their pinned code;
- the trailing program (`A = D`, `B` is `E_TEMPLATE_REQUIREMENT`, `C = D`);
- `Holder[Missing].Result` as hard `E_TEMPLATE_REQUIREMENT`;
- `Closed[Good].Result` and `scheduler_aliases.rs:144-182`, unchanged.

### [P3-18] The literal-first `Zero` row of the cycle table contradicts §2.8's projection rule (NEW-NON-ARCHITECTURAL)

**Location.** §2.8, the projected branch: "Each application keeps its least-labelled edge into the SCC … Each application on the cycle takes …". Also the derivation row for `:580-625` with the literal candidate first.

**Evidence.** All candidates are requested together at `c9255ad` (`RS/tasks.rs:90-97`), and every stalled SCC is retired in one pass (`execution.rs:528-545`).

With the literal candidate first, `M[0]`'s candidate 1 (`evaluate(C[0])`) puts `M[0]` in the SCC {`M[0]`, `C[0]`}. `C[1]` lies in a different SCC, {`C[1]`, `M[1]`}.

- As written, §2.8 gives `M[0]` its own projection, re-entered by `C[0]`'s edge at 1:40, so `Zero` is `E_ALIAS_CYCLE` 1:40.
- The pin is `E_CONCEPT_CYCLE` 4:60.
- The table reaches the pin through "`M[0]`'s least edge goes to `C[1]`", which is an edge outside `M[0]`'s SCC.

`c9255ad` gets the pinned result differently. The selection reports its first hard candidate in registration order: candidate 0, whose failure carries `C[1]`'s 4:60. An application's projection replaces only the failures that carry its own SCC's identity token (`cycle_projection.rs:15-28`; test `distinct_cycle_components_do_not_collide_at_the_same_source_location`). The design removed the token and states no replacement for it.

**Consequence.** An implementation of §2.8 as written returns the wrong pinned diagnostic for `Zero`. Positions are contract under DR-8.

**Correction.** State two rules:
1. A selection reports its first hard candidate in registration order.
2. An application's projected diagnostic replaces only the outcomes of its own SCC's cut keys, identified by an SCC id, not by a pointer. A failure that comes from another SCC is kept.

Then fix the reasoning in the table row.

**Closure.** The `:580-625` rows, both orders, derive from the stated rules.

## 4. Invariant analysis and verdict notes

**Held:**
- every P2-6 cycle derivation other than literal-first `Zero`;
- the three pinned roots of `scheduler_variadics.rs:621-633` under transparent member probes;
- the `scheduler_aliases` worked example through R20 and R21;
- `:220-240` and the concept countdown under the `Run` rule;
- the effects keys;
- the lint against the carried files;
- the accounting: 163 + 5,710 + 562 + 15,764 + 9,449 = 31,648, in 2 + 10 + 1 + 41 + 33 = 87 files;
- DR-13's citations.

**Minor notes, not findings:**
- The anchor for shared cycles drops `c9255ad`'s rank (Apply, then Reference, then other) before position. The shared-cycle tests I found pin codes only.
- "Declaration source … an alias body" overlaps the `Member(n, probe)` phase when a member alias body is evaluated under a probe. Step 4.17 should state which label applies.

**Verdict: NO-GO.** P2-8 is open. I pre-commit to GO on a revision that resolves P2-8 as specified. P3-18 should be fixed in the same edit but does not block.
