# Baseline at `c9255ad`: the numbers to beat

Re-measurement of every count in plan section 1.2 (S1 to S14), with the related counts of
sections 1.3 and 1.4, taken from the tree at `c9255ad`. The plan is not edited; where a
measured count differs from the plan, the row says so.

## How to re-run

The frozen oracle (`native/oracle`) is not the baseline tree: it carries the capture edits of
steps 0.2b and 0.3 (90 engine files and 32,619 lines against 87 and 31,648). Measure an
export of the commit instead.

```
cd garns
rm -rf /tmp/base && mkdir /tmp/base          # any empty directory
git archive c9255ad native/resolver | tar -x -C /tmp/base
python3 -I dev-docs/ResolverEngine-Redesign-Phase0/baseline_measure.py \
    /tmp/base/native/resolver /tmp/base/native/resolver/tests
```

`baseline_measure.py` (403 lines, Python standard library only) prints one row per measure:
`id | measure | value`. It blanks comments and string literals, then matches code patterns; it
builds no syntax tree. A later phase re-runs it on a directory that contains `src/` and
compares the rows. The engine is `src/templates/**` plus `src/packs.rs`, `src/intern.rs` and
`src/stack.rs`; against the new engine the file lists in the script are the only thing to
update (the new crates have different paths, and several measures name old types).

Output of the run on `c9255ad` (identical to the table below): 48 rows.

## Counts

"Plan" is the figure in section 1.2. "Match" is yes when the measured value equals it.

| Id | Measure | Plan | Measured | Match | Method |
|---|---|---|---|---|---|
| engine | files and physical lines | 87 files, 31,648 lines (section 1.1 header and 1.2 basis) | 87 / 31,648 | yes | script row `engine`; same as `find templates packs.rs intern.rs stack.rs -name '*.rs' \| xargs wc -l` |
| S1 | `host.borrow` sites | 497 | 497 | yes | `grep -rno 'host\.borrow' src/templates src/packs.rs src/intern.rs src/stack.rs \| wc -l` (210 `borrow()` + 287 `borrow_mut()`) |
| S2 | maps evicted on re-entry | 7 | 7 | yes | distinct maps with `.remove(` in `retained_selection.rs` (`retained_concepts`, `retained_concept_inputs`, `retained_selections`, `retained_failure_proofs`, `retained_interface_proofs`, `selection_decisions`, `selected`) |
| S2 | `Runtime::new` per root query | line cite only | 3 sites | n/a | script row; the query entry is `retained_selection.rs:435` |
| S3 | `Operation` / `Source` / `Output` variants | 14 / 12 / 11 | 14 / 12 / 11 | yes | script counts top-level variants of each enum body |
| S3 | `let Output::` destructurings; ending in `unreachable!()` | 30; 28 | 30; 28 | yes | regex `let\s+Output::` and `let Output::.. else { unreachable!() }` |
| S3 | `unreachable!(` in the engine | 85 | 85 | yes | `grep -rno 'unreachable!(' ...` over the engine file set |
| S4 | `FailureCause::Ordinary(<closed>)` constructions | 56 | 56 | yes | `grep -rn 'FailureCause::Ordinary(' src/templates \| grep -c closed` (line-based) |
| S4 | classifier functions in `rules.rs`; external call sites | 13; 29 | 13; 29 | yes | the 13 names listed in `section1-citations.md` S4; calls counted outside `rules.rs`. Only 12 take a `code` parameter, and `always_hard` and `primary_requirement_failure` have no external caller |
| S4 | direct code-string comparisons outside `rules.rs` | 13 (plus 2 in the parity harness) | 13 and 2 | yes | the three-code `matches!`, the two-code cycle `matches!`, `code == "E_..."` and `code.contains("UNSUPPORTED")` patterns, outside `rules.rs` and `parity*` |
| S4 | message-text comparisons | 1 | 1 | yes | `(code, message) == UNTYPED_EMPTY_LIST` at `rules.rs:199-201` |
| S5 | hand-assembled classification sites | 15 | 15 (cited list) | by list | Not countable by pattern. The 15 sites are the table in `ResolverEngine-Redesign-evidence/section1-citations.md` S5. The script prints a proxy only: 8 calls of `failure_evidence(_at)` outside `zip_failures.rs` |
| S6 | copies of the cause sum type | 3 | 3 | yes | `enum FailureCause`, `enum CheckCause`, `enum CachedCause` each defined once |
| S7 | rebasing lines | 955 | 955 | yes | `wc -l` of `guard_projection.rs` (423), `guard_pack_projection.rs` (260), `retained_projection.rs` (272) |
| S7 | `ProjectionSeed` fields | 7 (cited) | 7 | yes | struct field count |
| S8 | files naming both `Answer<TermId>` and a `Use*` type; lines | 4; 3,605 | 4; 3,605 | yes | file-level pattern intersection |
| S8 | files naming both `EvidenceId` and `RecipeId`; lines | 11; 5,628 | 11; 5,628 | yes | file-level pattern intersection |
| S9 | `source_binding_*` functions; `source_binding.rs` lines | 17; 1,184 | 17 (16 `pub(super)`, 1 private); 1,184 | yes | regex `fn source_binding_\w+` |
| S9 | `E_INTERNAL` protocol errors | 8 | 8 | yes | the eight message strings of `section1-citations.md` S9 are all present |
| S10 | query-layer functions taking `depth` | 47 of 63 | 47 of 63 (7,873 lines; 62 take `key: Key`) | yes | functions whose signature names `TaskContext`, whole engine. Within `retained_selection*` only, the count is 62 of 63 |
| S10 | whole-engine function bodies with a depth parameter | cited only | 108 of 807 | n/a | script row |
| S10 | `reusable`, `execution_complete`, `contextual_failure`, `failure_at_callsite` | 95, 79, 38, 45 | 95, 79, 38, 45 | yes | substring counts in raw text (`grep -rno WORD ... \| wc -l`); `reusable` as a whole word is 77 |
| S11 | pointer-cast keys | 57 | **58** | **no** | `grep -rnoE 'as \*const [A-Za-z0-9_:<>]+ as usize'`. 58 includes `stack.rs:35`, a stack-address probe and not a key, so 57 excluding `stack.rs` |
| S12 | `Session` fields; `impl Session` blocks | 50; 37 | 50; 37 (36 files) | yes | field and regex counts |
| S12 | files with `use super::*;` | 73 | 73 | yes | `^use super::\*;` at line start |
| S12 | `GuardProofs` fields; accesses; files | 23; 257; 25 | 23; 257; 25 | yes | `guard_proofs[ \t]*\.` on one line |
| S13 | parity harness lines | 1,796 | 1,796 (7 files) | yes | `templates/parity.rs` and `templates/parity/**` |
| S13 | `RouteAudit` field writes | `.root` and `.in_task` never written; `.scheduler`, `.helpers` written | 0 / 0 / 1 / 1 | yes | writes through `route_audit.<field>.entry(` or `.insert(` |
| S13 | counter fields; production reads that decide or output | 102; 0 | 102; 0 | yes | struct field count. Of 161 `counters.` sites in production code, 5 are not an update, and all 5 are the right-hand side of `x = x.max(..)` (the self-reads listed in `section1-citations.md` S13; the script prints the 161 and the 5) |
| S13 | unreachable lines | 890 | 890 | yes | the fixed ranges of `section1-citations.md` S13 summed with `scalar_task.rs` (320). Reachability itself is a static reading, not a coverage run |
| S13 | identifiers containing "retained" | 188 | 188 | yes | distinct matches of `[A-Za-z_][A-Za-z0-9_]*` containing "retained", comments and strings included (184 with them blanked) |
| S14 | files over 1,000 lines | 7 | 7 | yes | physical lines of the engine files; the 7 are listed in `section1-citations.md` S14 (`packs.rs` is in the engine set; `prototype.rs`, 826 lines, is not over) |
| S14 | non-test functions over 120 lines; lines; share | 45; 8,550; 27.0% | 45; 8,550; 27.0% | yes | fn extent by brace matching after blanking; `#[test]`, `#[cfg(test)]` items and every `tests.rs` file excluded |
| S14 | longest function | 436 (`tasks.rs::task`) | 436 | yes | same scan |

Related counts of sections 1.3 and 1.4:

| Section | Measure | Plan | Measured | Match |
|---|---|---|---|---|
| 1.3 | `"E_SCHEDULER_UNSUPPORTED"` literals in the engine; in `src/application.rs` | 15; 2 | 15; 2 | yes |
| 1.4 | `counters.` occurrences; files, in `native/resolver/tests` | 349 in 34 | 349 in 34 | yes |
| 1.4 | `route_audit` occurrences; files, in `native/resolver/tests` | 172 in 20 | 172 in 20 | yes |

## Differences from section 1.2

- **S11, pointer-cast keys:** the plan says 57; the grep gives 58. The extra match is `stack.rs:35`, a stack-address probe. Excluding it gives 57. `section1-citations.md` S11 already reports 58 for the same reason. For a later phase, "no pointer keys" is checked by the structure lint (step 0.5), not by this count.
- Every other S1 to S14 count equals the plan.

## Counts that are not mechanical

These carry a figure that a pattern cannot reproduce. They are listed so nobody takes the script output for more than it is.

- **S5, 15 hand-assembled sites:** a list in `section1-citations.md`, read by hand. The target is one classifier, so the new engine's figure is 0 sites outside `Classifier`; the structure lint (§3.10) checks it.
- **S8, "three scalar walkers, one unreachable":** structural statement; the unreachable one is `scalar_task.rs` (320 lines, counted in the 890 of S13).
- **S13, 890 unreachable lines and 0 counter reads that decide anything:** reached by static reading; the script sums the fixed ranges and counts the update and non-update sites, and cannot prove reachability.
- **S10, S3 and others that name old types:** after the rewrite these measures have no object; the equivalent for the new engine is whatever the structure lint and the size report check.

## What the new engine must beat

The structure lint (step 0.5) already enforces the rules marked "lint"; the other rows are read from the size report and from this sheet.

| Measure | Baseline | Target |
|---|---|---|
| engine size | 31,648 lines, 87 files | crate budgets of the plan (`garns_decl`, `garns_kernel`, `garns_engine`) |
| `unreachable!(` | 85 | none in kernel and engine (lint) |
| functions over 120 lines | 45 (8,550 lines) | none (lint) |
| files over 1,000 lines | 7 | none over 800 (lint) |
| code-string comparisons outside the classifier | 13 plus 1 message text | none (lint) |
| pointer-cast keys | 57 | none (lint) |
| identifiers containing "retained" | 188 | none (lint, banned word) |
| `use super::*;` files, `host.borrow` sites | 73, 497 | no figure in the lint; compare on re-run |
| parity harness, unreachable lines, counter fields | 1,796; 890; 102 | absent |
