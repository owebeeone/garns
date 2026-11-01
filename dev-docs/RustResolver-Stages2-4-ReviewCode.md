# Rust resolver Stages 2 and 4 — CODE-AXIS REVIEW

**Review object:** The Stage 2 changes (F1 containment, one facet projection, one owner for the rule lists) and the Stage 4 change (indexed binding-prefix lookup) of the Rust resolver continuation. They were captured at 04:26 AEDT on 1 November 2026 as 19 changed or new files, with SHA-256 values in `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/verify/combined-s2s4/overlay-sha256.txt`. The files sit over a `c46fa30` export at `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/verify/combined-s2s4/tree`. The garns member HEAD is `521a8b0`; its `native/` and `tools/` are equal to `c46fa30`.
**Baseline:** member commit `c46fa30`.
**Date:** 1 November 2026.
**Axis:** Code. This covers interface contracts against their call sites, call graphs, error paths, compatibility, and whether the diff does what revision 2 Stages 2 and 4 ask and nothing it forbids.

This review is independent, adversarial and read-only. The other axis runs in parallel; nothing here relies on it. The lane owner files it verbatim.

**Verdict: NO-GO.** Findings: P0 0, P1 0, P2 1, P3 4. I pre-commit to GO on a revision that resolves P2-1 as specified.

## 0. Evidence base

### Tuple check

I verified the tuple at 04:26:57 AEDT and again at 05:00:55 AEDT:
- All 19 recorded SHA-256 values match the object tree, compared by path below `native/` or `tools/`.
- HEAD is `521a8b0`.
- `git diff --stat c46fa30 521a8b0 -- native tools` is empty.
- The object tree holds the 124 `c46fa30` files of `native/` and `tools/`, 15 of them changed, plus 4 new files. Every other file is byte-equal to `git show c46fa30:PATH`.

The tree also contains `tools/__pycache__/report_harness.cpython-311.pyc`. The lane owner's verification run created it at 04:27:33, the same timestamp as `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/combined-run.log`. It is not one of the 19 files, and its mtime was unchanged at the end of this review.

### Documents read

- Revision 2, lines 1-300: scope and operating rules 45-73, effort control 74-101, Stage 2 190-207 and Stage 4 245-257.
- `RustResolver-DecisionRequests.md`: A-1 to A-3 and D-1 to D-10.
- `RustResolver-CausalContract.md`: sections 1, 2, 4 and 5, and tables 3.2 and 3.3.
- `RustResolver-Phase3-Acceptance.md`: rows P3-001 to P3-014 and P3-030.
- `RustResolver-ConvergenceReview-2026-11-01.md`, lines 40-172.
- `RustResolver-ImplementationPlan-DRAFT.md` R2, lines 74-85.
- Both implementer reports.
- The Stage 2 implementer brief. I read it for context only; it is not authority.

I diffed every overlay file against `git show c46fa30:PATH`, with carriage returns stripped.

### Independent extraction of the rule lists from `c46fa30`

I grepped the quoted codes in each cited line range and compared them as sets and in order:

| `c46fa30` source | Codes | Object constant | Result |
|---|---|---|---|
| `uses.rs:676-695` | 17 | `rules::REJECTION_PERMISSION_CODES` | Same set |
| `guard_uses.rs:111-130` | 17 | `rules::REJECTION_PERMISSION_CODES` | Same set; swaps `E_PACK_INDEX` and `E_PACK_LENGTH_MISMATCH`, which does not matter for a membership test |
| `specializations.rs:791-800` | 5 | `CAPTURED_ADMISSION_REJECTION_CODES` | Equal in order |
| `reference_uses.rs:558-565` | 5 | `ALWAYS_HARD_CODES` | Equal in order |

### Builds and runs, in private copies only

- **Object copy.** `cp -c -R` of the object tree into my scratchpad.
- **`c46fa30` copy.** I overwrote the 15 changed files with `git show c46fa30:PATH` (I used `git cat-file -e` to tell changed files from new ones) and deleted the 4 new files. I then checked the copy byte-equal to `c46fa30`.
- **Target directories.** Private ones only. I built nothing in the object tree or in the garns working tree.

| Check | Result |
|---|---|
| `cargo test --locked --no-fail-fast -p garns_resolver -p garns_values -p garns_syntax` on the object | **155 passed, 0 failed, 2 ignored**: lib 13, containment 2, declarations 8, environments 7 + 1 ignored, packs 7, probe_sources 20, prototype 6, reproductions 2 + 1 ignored, substitution 5, template_goldens 1, template_parity 2, template_sources 52, templates 17, syntax 1, values 6 + 6 |
| `--test reproductions -- --ignored` on the object | P3-001 fails with `("E_CONSTANT_UNSUPPORTED", "multiple selected candidates need selection-use recipes", 7, 31)`; it requires `("E_MEMBER", "Selected has no member Key", 6, 43)` |
| `cargo check --locked --workspace --all-targets`, including the PyO3 crate | Clean, with no warning in `garns_resolver` |
| `cargo clippy -p garns_resolver --all-targets` | Only lint classes that existed before (large `Err` variant, argument count); none introduced by the diff |
| Object's `containment.rs` and `reproductions.rs` run on the `c46fa30` copy (negative control) | `p3_011_two_inapplicable_candidates_never_turn_f1_into_a_success` fails (F1 resolves). `p3_011_a_dependent_fallback_is_unsupported_never_a_wrong_hard_error` **passes**. F1, F2 and F3 fail; F2 grows 1,048,576 / 65,536 = 16.0x |
| Context-free replay: release `template_parity` example, then `python3 -I compare-plain` | 1,701 compared, 1,662 match, 39 differ (unavailable 32, diagnostics 6, identity or outcome 1). Output is byte-identical to the recorded `plain-rust.jsonl` (`39235afc…`); the difference rows equal `plain-differences.jsonl` apart from CRLF |
| `E_CONSTANT_UNSUPPORTED` in `templates/*.rs` | Literal occurrences 22, then 24 (the list entry moved to `rules.rs`, plus 2 test literals). Constructions 20 and 20 |

**F2 counters** (object, release build, n formals per group, n = 64, 128, 256, 512, 1,024):

| Counter | Values | Ratio per fourfold increase |
|---|---|---|
| Semantic lookup, direct application | 957 / 1,917 / 3,837 / 7,677 / 15,357 | 3.97x-4.01x |
| Causal lookup, in a probe | 640 / 1,280 / 2,560 / 5,120 / 10,240 | 4.0x |
| Retained state, in a probe | 519 / 1,031 / 2,055 / 4,103 / 8,199 | 3.97x-4.01x |
| `Core::lookup` | 4,166 / 16,518 / 65,798 / 262,662 / 1,049,606 | 15.9x-16.0x (deferred) |

**F2 whole-program clock:** debug build, best of 3, load average 6-13, so noisy. From 128 to 512 formals per group (256 to 1,024 total formals), time grew 2.33x-2.39x for defaults, constraints and nested signatures, both applied directly and inside a probe.

### Scratch probes

These were added only to my copies; they are not part of the object.

Program runner, `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/zz_review_probes.rs`:
- It parses each program as `/p/main.garns` through the object's `tests/support::program`, which requires empty core diagnostics.
- It resolves each named `Test` alias twice, cold and then warm.
- It prints each outcome as `Ok(Integer|Text|TermId)` or `Err(code "message" line:column)`.
- A second test function in the same file builds multi-document programs with `Core::new`.

Program files (the program text cited in each finding is quoted in that finding):
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/set1.txt`
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/set2.txt`
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/set3.txt`
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/set4.txt`
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/set5.txt`
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/files1.txt`
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/files2.txt`

API-level probes, whose relevant source is quoted in P3-4:
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/zz_review_index.rs`
- `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/zz_review_repeat.rs`

The P2-1 experiment is the object with the patch quoted in P2-1, at `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/fix-tree/native/resolver/src/templates/argument_uses.rs`.

## Problem, requirement provenance, and scope

### Requested outcome and observed problems

Revision 2 Stage 2 asks for three things:
- **F1 containment (P3-011).** P3-001 stays open for Stage 3.
- **One exhaustive facet projection (P3-012).** This closes F3, row P3-003.
- **One owner for the rule lists (P3-013),** with their contents unchanged.

Revision 2 Stage 4 asks for indexed first lookup of binding prefixes in `Store` and `Uses` (P3-002), with semantic lookup accounting (P3-030).

The observed problems are the reproduced defects F1, F2 and F3 (targeted review 52-172). The authority is the operator's adoption of revision 2 for Stages 0, 1, 2 and 4 at 02:58 AEDT, with A-2 assigning the implementation to separate agents.

### Does the remedy address the problem?

| Defect | Status in the object |
|---|---|
| F1 | Contained. No two- or three-candidate F1 program I could build still resolves (section 2). |
| F3 | Fixed; its test passes in the normal suite. |
| Rule lists | The listed lists are owned in one place, unchanged. |
| F2 | Linear: semantic, causal and retained-state counters grow 3.97x-4.01x per fourfold increase. |

### Component authorization

- 18 of the 19 files are under `native/resolver`, which is editable. The 19th is `tools/template_parity.py` (the Stage 1 capture, outside this review); its compare-plain output is unchanged.
- No Cargo file changed and no dependency was added.
- Nothing changed in `declarations/`, `native/values`, `native/syntax` or the parser.
- The new public items are `Uses::{parent_environment, local_bindings, decoration, environment_lookup_state}`, `Store::environment_lookup_state` and `Counters::environment_steps`. They are additive and read-only, and only tests use them. No caller's contract changed, so this is not a revision of public contracts.
- Change size: Stage 2 is 641 changed lines and Stage 4 about 1,310, both over the 500-line target. Both reports state the overrun and its reason, which revision 2 permits.

### Scope-changing constraints not traced to authority

1. **The containment reaches programs that are not F1.** Its trigger is broader than the defect. It changes correct hard errors where the explanation is representable (P2-1). It also changes valid programs, by a choice revision 2 permits but requires to be recorded (P3-1).
2. **The brief narrowed P3-013.** The lane owner's brief left `matching.rs` and `capture_patterns.rs` out of the rule-list owner and did not list `admission.rs`. Revision 2 Stage 1.3 makes the owner cover every code test of Stage 0 step 4, and those include the four sites the brief left out (P3-2).

No unauthorized dependency or infrastructure prerequisite was introduced.

## 1. Findings

### P2-1: F1 containment also captures primary fallbacks with closed inputs, changing correct hard errors

**Location.** `native/resolver/src/templates/argument_uses.rs:274-296`, the trigger `has_candidates` in `complete_application_use`. The failure is raised by `capture_uses.rs:34-39` (`capture_recipe`).

**Root cause.** The trigger sends every primary fallback of a family with two or more registered candidates to `selected_context_use`. That path fails hard with `E_CONSTANT_UNSUPPORTED` "multiple selected candidates need selection-use recipes". The trigger includes fallbacks whose receiver and supplied arguments carry no evidence in any facet. For those fallbacks:
- the `c46fa30` explanation (joined evidence = `closed`) is exact;
- no token can be borrowed, so F1 cannot occur;
- the explanation is representable.

Revision 2 Stage 2 permits the unsupported route only "where those decisions are not representable".

**Violated invariants.**
- Causal contract section 1 and P0-1 rule 1: independent errors keep their hard behavior, which includes their code and authored position.
- R3 parity on existing-language programs.
- Revision 2 Stage 2: use the rejection decisions the code already computes.

**Reproduction.** P14 is an existing-language program with no packs:

```garns
module Sel[type X, type Y] {}
specialize[type Y] module Sel[Integer, Y] {public alias Key = Y}
specialize[type Y] module Sel[Text, Y] {public alias Key = Y}
module Choose[type M] {public alias Result = Integer}
specialize[type M] module Choose[M] requires supports(Sel[Boolean, Integer].Key) {public alias Result = Text}
module Test {
    public alias A = Choose[Integer].Result
    public alias I = Integer
    public alias T = Text
}
```

Variants of the same class:
- **P18b:** guard `supports(Need[Sel[Boolean, Integer]])`, plus the line `module Need[module X] requires supports(X.Key) {}`.
- **P18:** the same with `module Need[type X] …`, which makes it a kind error.
- **P21:** guard `supports(Pair[Sel[Boolean, Integer].Key, M])`, plus the line `module Pair[type X, type Y] {}`.
- **P09** (variadic): the review's F1 program with the guard `supports(Selected[Integer, Text].Key)`.

The experiment column is the object plus the patch below.

| Program | `c46fa30` | Object | Experiment |
|---|---|---|---|
| P14 | `E_MEMBER "Sel has no member Key" 5:76` | `E_CONSTANT_UNSUPPORTED 5:58` | `E_MEMBER 5:76` |
| P14 with one candidate (control) | `E_MEMBER 4:76` | `E_MEMBER 4:76` | not run |
| P18b | `E_TEMPLATE_REQUIREMENT "template requirement is false for Need" 6:59` | `E_CONSTANT_UNSUPPORTED 6:63` | `E_TEMPLATE_REQUIREMENT 6:59` |
| P18 | `E_ARGUMENT_KIND 6:59` | `E_CONSTANT_UNSUPPORTED 6:63` | `E_ARGUMENT_KIND 6:59` |
| P21 | `E_MEMBER 6:81` | `E_CONSTANT_UNSUPPORTED 6:63` | `E_MEMBER 6:81` |
| P09 | `E_MEMBER 7:46` | `E_CONSTANT_UNSUPPORTED 7:31` | `E_MEMBER 7:46` |

Cold and warm resolutions agree in every row.

**Impact.**
- Correct, positioned diagnostics on existing-language programs become an implementation-limit error at a different position. This is a parity and diagnosability regression.
- The replay cannot see it: 1 of the 1,701 queries reaches selection.
- No test covers it.
- The implementer report states the whole class in one sentence ("any probe that … falls back to its primary now fails"). It presents the class as unavoidable and illustrates it only with success and soft outcomes. For closed inputs it is avoidable.

**Required correction.** When the receiver and every supplied argument carry no evidence in any facet (their join is `closed`), keep the `c46fa30` explanation. Apply the containment only otherwise.

I validated this in a scratch copy with the patch below, inserted before `let (bound_context, member_evidence) = …`. The `else` branch stays unchanged; its `receiver.member_evidence` is `closed` in this case.

```rust
        let mut inputs = [
            receiver.evidence,
            receiver.kind_evidence,
            receiver.type_evidence,
            receiver.validity_evidence,
            receiver.shape_evidence,
            receiver.member_evidence,
        ]
        .into_iter()
        .fold(closed, |left, right| self.uses.join(left, right));
        for index in 0..self.uses.len(supplied) {
            let element = self.use_element(supplied, index).unwrap();
            let argument = self.uses.get(element);
            for facet in [
                argument.evidence,
                argument.kind_evidence,
                argument.type_evidence,
                argument.validity_evidence,
                argument.shape_evidence,
                argument.member_evidence,
            ] {
                inputs = self.uses.join(inputs, facet);
            }
        }
        let single_registry = self
            .registries
            .get(&symbol)
            .is_some_and(|registry| registry.candidates().len() == 1);
        let has_candidates = single_registry || (has_candidates && inputs != closed);
```

Results with the patch:
- P09, P14, P18, P18b and P21 return to their `c46fa30` code and position.
- Every F1-class probe in section 2 still gives `E_CONSTANT_UNSUPPORTED`: P02-P08, the variadic F1 forms, and P16, the existing-language F1 form.
- All 155 normal tests pass. My probe runner fails without its input variable, as expected.
- The replay is byte-identical.

No code list is widened, no supplied argument is tagged as causal, and no decision representation is added.

**Closure test.** Add normal-suite tests asserting the `c46fa30` code, line and column for P14 and P18b, and for P09 with two candidates in both orders, cold and warm. The existing F1 containment tests must keep passing.

### P3-1: The containment's effect on valid programs is not recorded or measured

**Location.**
- The same trigger, `argument_uses.rs:278-296`.
- Records: causal contract table row T-S01, which has no owner and has no row for the new path.
- The decision requests: none filed for this.

**Root cause.** For fallbacks whose inputs carry evidence, the containment raises the unsupported service as soon as the application is formed, not when an explanation is consulted. That is consistent with revision 2's unsupported route, and with how T-S01 already treated a specialization selected among several candidates. Three things are missing:
- Revision 2 Stage 1.3 requires a decision request for every proposed difference from baseline behavior on an existing program. None was filed.
- The Stage 2 exit requires a table row naming any new fail-closed cell. T-S01 now also covers "primary fallback among several candidates", and no row names it.
- No held-back test records the correct outcomes, so Stage 3 cannot be seen restoring them.

**Reproduction.** D3 is the common default-trait idiom: a primary that declares the member, plus specializations.

```garns
module Sel[type X] {public alias Key = Boolean}
specialize module Sel[Integer] {public alias Key = Integer}
specialize module Sel[Text] {public alias Key = Text}
module Choose[type M] {public alias Result = Integer}
specialize[type M] module Choose[M] requires supports(Sel[M].Key) {public alias Result = Text}
module Test {
    public alias A = Choose[Boolean].Result
    public alias I = Integer
    public alias T = Text
}
```

The other programs in the table use the two-candidate `Sel[type X, type Y]` of P2-1:
- **P12:** guard `supports(Sel[Boolean, M])`, queried as `Choose[Integer]`.
- **P13A:** guard `supports(Sel[M, Integer].Key)`, queried as `Choose[Boolean]`.
- **P17b:** guard `supports(Pair[Sel[Boolean, M], Box.Missing])`, with `module Box {}` and `module Pair[module X, type Y] {}`.

| Program | `c46fa30` | Object |
|---|---|---|
| D3 | `Ok(Text)` | `E_CONSTANT_UNSUPPORTED 5:58` |
| P12 | `Ok(Text)` | `E_CONSTANT_UNSUPPORTED 5:58` |
| P13A | `Ok(Integer)` (correct soft rejection) | `E_CONSTANT_UNSUPPORTED 5:58` |
| P17b | `E_MEMBER "Box has no member Missing" 7:80` | `E_CONSTANT_UNSUPPORTED 7:63` |
| P11 (variadic, `supports(Selected[Integer, M])`) | `Ok(Text)` | `E_CONSTANT_UNSUPPORTED 7:31` |

Single-candidate controls are unchanged; for example, P17b with one candidate gives `E_MEMBER 6:80` on both trees.

**Impact.**
- Until Stage 3, every probe that applies a family with several candidates fails with the unsupported error whenever the primary is chosen for an argument that carries evidence. In particular the default-trait idiom fails for every unspecialized type, and an independent hard error reached after such an application changes its code and position.
- The 458-record Gate A population (D-4) consists mainly of the records whose speculation was opened by specialization selection, so it is the likely carrier. The effect is unmeasured.

**Required correction.**
- File the decision request, or obtain the operator's dated acceptance of this temporary footprint.
- Add a T-S01 row for "primary fallback among several candidates", owned by P3-011 and P3-001.
- Add held-back tests behind `#[ignore]`, tagged with the row ID, asserting the correct outcomes: `Ok(Text)` for D3, `Ok(Integer)` for P13A, and `E_MEMBER 7:80` for P17b. Count them in checkpoints.
- Before Stage 2 is accepted, count the Gate A records that hit the new path.

**Closure.** The records exist, the held-back tests are counted in the next checkpoint, and the affected-record count is reported.

### P3-2: P3-013 cannot close on this object

**Location.** Four code tests still decide inline, outside `rules.rs`:

| Site | Test | Contract row |
|---|---|---|
| `matching.rs:203` | `E_FAMILY_SIGNATURE` makes deduction a non-match | T-C05 |
| `capture_patterns.rs:93` | `E_FAMILY_SIGNATURE` makes the capture proof a non-match | T-C06 |
| `admission.rs:181` | `E_MEMBER` is a soft structural non-match | T-C07 |
| `admission.rs:192` | `E_CONSTRAINT` is a soft structural non-match | T-C08 |

**Violated rule.** Revision 2 Stage 0 step 4 names all four sites in its "at least" list. Stage 1.3 says "A single definition owns the code tests from Stage 0 step 4. Stage 2 implements it." The ledger closure for P3-013 is "the Stage 0 inventory sites all use the definition", and the contract assigns T-C05 to T-C08 to P3-013. The brief left these sites out, so this is not the implementer's error.

**Reproduction.** `grep -n 'code == "E_' native/resolver/src/templates/{matching,capture_patterns,admission}.rs` on the object.

**Impact.** `E_FAMILY_SIGNATURE` belongs to both owned lists, yet it is classified a second time at two other sites; `E_MEMBER` and `E_CONSTRAINT` are classified soft at two more. A Checkpoint 1 change to the owned lists would not reach these four sites. Marking P3-013 passed on this object would be a false closure.

These four are not covered by the deferral. The deferral applies to the checks revision 2 did not list: `guard_uses.rs:103`, the code rewrite at `specializations.rs:322`, the `E_PACK_ELEMENT_UNTYPED` rewrite target in `source_binding.rs`, `guard_proofs.rs:171`, `reference_uses.rs:96`, and the evaluator checks T-C24 to T-C33.

**Required correction.** Choose one:
- Route the four sites through `rules.rs` predicates, with pin tests. The sites share the module's `pub(super)` visibility, so this is feasible.
- Record a dated operator decision that narrows P3-013 to contract section 4's five families and reassigns T-C05 to T-C08.

**Closure.** Either a search shows no literal-code decision at the four sites and a `rules.rs` test pins the new predicates, or the row quotes the dated decision.

### P3-3: The R2 clock backstop for the F2 programs at 256 to 1,024 total formals is not in the normal suite

**Location.** `native/resolver/tests/environments.rs:637-673`, the test `f2_programs_keep_name_lookup_and_time_linear`, which is behind `#[ignore]`.

**Root cause.** The held-back test combines two checks:
- the deferred `Core::lookup` work assertion, which already fails at 128 to 512 per group (16,518 to 262,662);
- the in-scope 6x clock check at the same sizes.

So the in-scope clock check never runs. The normal-suite F2 tests (`assert_f2_lookups`) check work counters only. The ignore reason also carries no ledger row ID.

**Violated rules.** Plan R2, lines 82 and 85: wall clock at most 6x, and "These tests run in the normal suite". Revision 2 Stage 4 exit evidence: "6 times time … at 256 to 1,024".

**Evidence.** I measured 2.33x-2.39x for all six shape and probe combinations (debug build, best of 3, load average 6-13). The split test would pass today.

**Impact.** The in-scope timing evidence is a one-off measurement, so a regression in whole-program time at the plan's sizes would not fail the suite.

**Required correction.**
- Run the 6x clock at 128 to 512 per group for the three shapes in the normal suite.
- Keep only the `Core::lookup` assertion and the 256 to 1,024 per-group clock held back, tagged with the finding's row.

**Closure.** The split test passes in the normal suite.

### P3-4: The cost of indexed lookup depends on environment shape, and repeated lookups regress in one shape

**Location.** `native/resolver/src/templates/model.rs`: `LayerIndex::{promote, evict, find}`, with `EVICTION_LIMIT = 4`. Also the caching policy of `Store::binding` and `Uses::binding`, which store an answer only at the queried layer and at decorated layers.

**Evidence.** I measured three API-level probes, quoted at the end of this finding. Answers stayed exact in a differential run against a parent walk (0-6 layers behind the tip, side chains 0-7 deep, every environment, 9 symbols).

| Shape | Probe | Result per fourfold increase |
|---|---|---|
| Side chain hung off the tip at each step | `run` | Depth up to 5: 4.0x. Depth 6: 12.9x. Depth 8: 12.4x |
| Two-layer side chain hung 2-5 layers behind the tip | `late` | 13.6x-14.0x. One layer behind: 4.0x |
| Repeated lookup of one symbol from each new `Uses` tip, side chain 2 behind | `zz_review_repeat.rs` | Object 15.86x steps and 9.94x time; `c46fa30` 4.00x steps and 3.79x time |

These are Store semantic-lookup work, except the third row, which is Uses. The third row is a regression from `c46fa30`, whose walk cached every traversed layer. The release-build times were taken at load average 7-24. No source program is known to build these shapes; the implementer listed both as unobserved residual risks.

**Violated rule.** R1/R2 ("no re-scanning") holds here only under a precondition: no binding side chain within five layers of the prefix tip after the tip advances, and none deeper than five off the tip. The `LayerIndex` contract does not state this precondition, and the tests cover only shapes where it holds.

**Impact.** Code that builds new environments in Stage 3 (decision records, projections), or a future source construct, could silently bring back quadratic lookups. That includes repeated lookups of one symbol, which `c46fa30` handled in linear time.

**Required correction.** Choose one:
- Restore the `c46fa30` bound for repeated lookups, for example by also caching the answer at each chain-continuation layer that `find` passes, counted as retained state, and state the remaining precondition for distinct lookups.
- State the precondition and add API growth tests for both shapes, so that any construct that violates it is caught.

In either case, add both shapes to the Stage 6 R2 audit row.

**Closure.** A growth test within 4.5x over the repeated-lookup shape, or the stated precondition with tests and the audit row.

Probe source, from `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/zz_review_index.rs`:

```rust
fn run(n: usize, side: usize) -> (u64, u64) {
    let mut store = Store::new(4096).unwrap();
    let term = store.intern(Term::Nominal { symbol: symbol(1_000_000), category: Category::Type });
    let mut prefix = store.extend_environment(store.empty_environment(), vec![(symbol(0), term)]);
    for step in 1..n {
        let mut segment = prefix;
        for depth in 0..side {
            segment = store.extend_environment(segment, vec![(symbol(500_000 + depth), term)]);
        }
        prefix = store.extend_environment(prefix, vec![(symbol(step), term)]);
        assert!(store.binding(prefix, symbol(step / 2)).is_some());
    }
    (store.counters.environment_steps.get(), store.environment_lookup_state())
}
fn late(n: usize, behind: usize) -> (u64, u64) {
    let mut store = Store::new(4096).unwrap();
    let term = store.intern(Term::Nominal { symbol: symbol(1_000_000), category: Category::Type });
    let mut prefixes = vec![store.extend_environment(store.empty_environment(), vec![(symbol(0), term)])];
    for step in 1..n {
        let tip = *prefixes.last().unwrap();
        prefixes.push(store.extend_environment(tip, vec![(symbol(step), term)]));
        if prefixes.len() > behind {
            let old = prefixes[prefixes.len() - 1 - behind];
            let side = store.extend_environment(old, vec![(symbol(600_000 + step), term)]);
            let _ = store.extend_environment(side, vec![(symbol(700_000 + step), term)]);
        }
        let prefix = *prefixes.last().unwrap();
        assert!(store.binding(prefix, symbol(step / 2)).is_some());
    }
    (store.counters.environment_steps.get(), store.environment_lookup_state())
}
```

`run` was measured at n = 256 and 1,024; `late` likewise.

Probe source, from `/private/tmp/claude-501/-Volumes-projects-limbo-garns-wz/21c7da24-f4c0-46fc-a29c-eb0ec52aada9/scratchpad/review-code/probes/zz_review_repeat.rs`. It was compiled against both trees and run at n = 2,048 and 8,192 with `distinct = false`.

```rust
fn run(n: usize, behind: usize, distinct: bool) -> (u64, f64) {
    let start = std::time::Instant::now();
    let mut store = Store::new(4096).unwrap();
    let term = store.intern(Term::Nominal { symbol: symbol(1_000_000), category: Category::Module });
    let mut uses = Uses::default();
    let site = uses.site(Site { file: "/p/r.garns".to_owned(), line: 1, column: 1 });
    let argument = uses.argument(term, site, uses.closed());
    let mut prefixes = vec![uses.extend_environment(uses.empty_environment(), vec![(symbol(0), argument)])];
    for step in 1..n {
        let tip = *prefixes.last().unwrap();
        prefixes.push(uses.extend_environment(tip, vec![(symbol(step), argument)]));
        if behind > 0 && prefixes.len() > behind {
            let old = prefixes[prefixes.len() - 1 - behind];
            let side = uses.extend_environment(old, vec![(symbol(600_000 + step), argument)]);
            let _ = uses.extend_environment(side, vec![(symbol(700_000 + step), argument)]);
        }
        let prefix = *prefixes.last().unwrap();
        let wanted = if distinct { symbol(step / 2) } else { symbol(0) };
        assert!(uses.binding(prefix, wanted).is_some());
    }
    let _ = &mut store;
    (uses.environment_steps, start.elapsed().as_secs_f64())
}
```

## 2. Invariant analysis

Attacks that failed are part of the result.

### Rule lists (P3-013, for the sites revision 2 named for Stage 2)

All 16 listed sites route through `rules.rs` with equivalent predicates:
- **Rejection permission:** `uses.rs` `can_reject` and `guard_uses.rs` `is_primary_guard_failure`.
- **Captured admission:** `specializations.rs`.
- **Always-hard codes:** `reference_uses.rs`.
- **Code-to-facet selectors:**
  - At `source_binding.rs` (admission, twice): `{E_ARGUMENT_KIND, E_FAMILY_ARGUMENT_KIND}` read Kind, `E_CONSTANT_OPERAND_TYPE` reads Type, anything else reads Value. The keys are disjoint, so first-match order cannot matter.
  - At `source_binding.rs` (binding arity) and `pack_builtin_uses.rs`: `E_ARITY` reads shape.
  - At `index_uses.rs`: the negative-index test is evaluated only for `E_CONSTANT_INVALID_VALUE`, before the table lookup, as at `c46fa30`. Joins starting from `closed` produce the same `EvidenceId` as before, because `Uses::join(closed, x)` returns `x` and joins are canonically ordered.
- **Untyped empty list:** all six message sites. The message text now appears only in `rules.rs`.

The pin test in `rules.rs` restates the lists. My independent extraction confirms the restated lists equal `c46fa30`. No test checks that the sites actually use the lists; the implementer disclosed this.

### Facet projection (P3-012)

`Facet::project` is exhaustive and maps Value, Kind, Type, Validity, Shape and Member to `evidence`, `kind_evidence`, `type_evidence`, `validity_evidence`, `shape_evidence` and `member_evidence`. Both consumers use it: `capture_uses.rs:152` and `guard_proofs.rs:260`. The reverse construction in `guard_projection.rs:99-104` pairs the same facets with the same properties. The six-token test would catch any crossed mapping.

F3 (G1) now gives a hard `E_MEMBER`; `c46fa30` gave `Ok(Integer)`. Cases that genuinely depend on the facet are still soft: a family signature decided through a pack (G2: `Ok(Integer)` and `Ok(Text)` on both trees) and a dependent admission through a single candidate (G4: `Ok(Integer)`).

### Attempts to find an F1 leak (programs that still resolve silently)

None succeeded. Every one of these gives `E_CONSTANT_UNSUPPORTED`, cold and warm, where `c46fa30` gave `Ok(Integer)`:
- two candidates in both orders (P02, P03);
- three candidates in both orders (P04, P05);
- nested through `Need[Selected[Integer, M]]` (P06) and through `alias Key[module X] = X.Key` (P07);
- a warm resolution after ordinary resolution of the same application (P08);
- the existing-language form `supports(Sel[Boolean, M].Key)` (P16).

A candidate registered in another file cannot be built: registration rejects it with `E_SPECIALIZATION_OWNER` on both trees (F01, F02). With the family and both candidates in an imported file (F03), the containment holds.

Single-candidate variants are unchanged and hard (S1-S3, P01, P06s). The causal path is always taken for probes: `ConditionHost` calls `probe_expression_use`, which reaches `complete_application_use`. A failure is never cached as a success. Ordinary resolution outside probes is unchanged (P15).

### Containment rules

- The containment adds no decision representation and widens no list.
- The joined argument evidence still sets only the result's value, validity and shape facets, as at `c46fa30`.
- The removed `registries.contains_key` branch cannot be reached: a registry is created only through `entry().or_default().register_normalized()`, which always holds a candidate.
- The test `p3_011_a_dependent_fallback_is_unsupported_never_a_wrong_hard_error` also passes on `c46fa30`. It guards against a wrong hard error; it does not pin the containment, despite its name.

### Stage 4 contracts

- **Callers.** Every caller of `Store::binding` uses only the answer: `resolve.rs:285` and `:1292`, `admission.rs:199`, `guard_projection.rs:83`, `:210` and `:225`, and `reference_uses.rs:394`.
- **Projected fallbacks.** `Uses::binding` keeps the walk for projected trees that have no explicit binding. `cache_binding` runs only after a `None` answer, so a cached fallback can never shadow an explicit binding: projections are inherited, and environments are immutable.
- **Decorated layers.** A decorated layer's cached answer always derives from the same nearest binding.
- **Answer equality.** Differential tests (the implementer's 300 random seeds per side, plus my adversarial shapes) found no mismatch.
- **Panics.** None reachable:
  - `add` asserts interning order. Its only callers are the two roots and `intern_environment`, the sole interning path on each side.
  - Only leaves are promoted, and `find` visits only binding layers.
  - The subtractions in `evict` are positive, and its `expect`s hold because each chain's entries are appended in position order.
- **Borrows and duplicates.** `RefCell` borrows in `Store::binding` do not overlap. Duplicate symbols in one layer cannot occur on reachable paths: `Store` asserts uniqueness, and the `Uses` callers mirror `Store` environments or come from single bindings or maps.
- **The new `Cell` counter.** `Counters` derives `Default`, `Clone` and `Debug`, all of which `Cell<u64>` supports. It needs no `Sync`, and the workspace including the PyO3 crate compiles.
- **Other invariants.** The local-layer meaning of `Store::bindings`, immutable environment IDs and separate use provenance (identical `UseId` creation order) are preserved.
- **Counters.** The F2 counters match the implementer's report.

### Repository rules

- Rust syntax forces braced control-flow bodies.
- The only conditional compilation is `#[cfg(test)] mod tests { … }` blocks in `rules.rs` and `uses.rs`.
- No attribute moved to a different declaration in the `uses.rs`, `model.rs`, `guard_proofs.rs` or `mod.rs` edits.
- CRLF files kept CRLF on every line.

## 3. Risks and next action

### Risks

- **Effect of the containment (P3-1).** The size of the effect on the Gate A contextual records is unknown until it is counted. The default-trait idiom makes a large effect plausible.
- **Clock deferral.** Confirmed as stated: `Core::lookup` grows 15.9x-16.0x per fourfold increase and dominates whole-program time at 512 to 2,048 total formals. This review does not report it as a finding; P3-3 only separates it from the in-scope clock.
- **Observation outside scope** (filed here as a follow-up proposal, not a finding against this object).
  - *What I saw:* in probe D1, a declaration-only family with two candidates and `supports(Sel[M])` queried with `M = Boolean` gives a hard `E_NO_SPECIALIZATION 5:58` on both trees, and probe D2 (one candidate) does the same. `primary_guard_failure_replay` returns closed evidence for it, although `E_NO_SPECIALIZATION` is in the rejection-permission list.
  - *Status:* a hypothesis, not yet checked against the reference.
  - *Impact:* a dependent "no implementation" may be over-hard.
  - *Suggested route:* decide it under P3-004, Stage 3 closure case 1.
  - *Blocking:* it does not block this object.
- **Shape dependence of the index (P3-4).** Stage 3's new environment-building code should be checked against it.

### Next action

1. Apply the P2-1 correction with its closure tests. This is a bounded change in `argument_uses.rs`, validated above.
2. Record P3-1: the decision request or operator acceptance, the T-S01 row, the held-back tests and the affected-record count.
3. Settle P3-013's route (P3-2), split the clock test (P3-3), and document or test the index precondition (P3-4).
4. Re-verify with the normal suite, the context-free replay (must stay 1,662 of 1,701 with the same 39 indices) and the F1 probes listed in section 2.
