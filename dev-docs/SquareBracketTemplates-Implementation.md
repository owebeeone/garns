# Square-bracket templates — implementation and acceptance checkpoint

Status: accepted after two bounded remediation rounds. See
SquareBracketTemplates-Verdict.md for the exact reviewed tuple, both independent
GO re-verdicts, final 781-test result and public-corpus limitations.

## Operator authority and required outcome

The operator rejected the double-colon template-application spelling, requested
an emergency change in the original/root workspace with lowering paused, and
then selected square brackets after a feasibility probe. The directives include
"Let's switch to square brackets" and "get that done ... pull those changes into
the lanes ... go through the docs", plus verification of generated public GARNS
examples. This document records the implementation, not additional authority.

Deliverables: square-bracket formal headers and applications; a neutral bracket
suffix resolved as application or indexing; retained specialization/concepts;
one conflict-free canonical grammar shared with Rust; migrated fixtures and
current documentation; public-corpus verification; coordinated updates to the
lowering and variadic clones after acceptance. Editable components are the GARNS
parser/CST, its semantic consumers, generated native table and schema string,
tests/examples/evidence, migration tooling, and current syntax documentation.
Other clones' local work is preserved. Migration design/implementation and new
variadic/elaboration features remain separate work.

## Chosen syntax and interpretation

```garns
module Box[type T] {public record Row {item:T}}
specialize[type T] module Box[list[T]] {public record Row {item:T}}
create Box[list[Integer]] as selected

module Enabled[value B:Boolean] {}
create Enabled[3 > 2 and 1 < 4] as enabled
```

The parser emits bracket_arguments within the existing reference spine.
ReferenceStep.kind is bracket, with authored arguments preserved. It does not
classify an ambiguous suffix as a template based on its spelling. Receiver
resolution selects family binding or value indexing. Local values shadowing
family names retain lexical lookup behavior. Invalid index arity/types produce
positioned semantic diagnostics. List literals remain values, not family names.
Index results retain a value category and causal dependency information.
Catalogue keys retain their existing semantics, including Text keys; this
change does not impose list-only Integer indexing on catalogues.

Unbound/dependent semantic references retain the existing obligation and
substitution behavior. This change adds neither speculative whole-expression
parsing nor compile-time indexing to the constant-evaluation whitelist. Full
and partial specialization use the same existing ordering and binding services.

`optional Text`, `optional[Text]`, optional unions, and union arguments remain
supported. The optional bracket form has an explicit lexical role for the
existing keyword, recognizing optional followed by trivia and an opening
bracket. This needs no symbol lookup and works in both generated runtimes.

## CST and native boundary

The changed contract is garns.cst.v3. There is no old-AST reconstruction or
runtime old-spelling translator. The native ABI/error-channel version remains
2; the grammar fingerprint changes and prevents stale generated tables from
being accepted. Unavailable native binaries may fall back to Python; syntax or
internal native failures still do not trigger fallback. Both runtimes use the
single canonical grammar and generated native table.

Strict table generation reports 1,370 rules and 2,927 states, with no
shift/reduce or reduce/reduce conflicts. Scope separators and ordinary
comparison operators remain unchanged; legacy application markers and angle
formal headers are rejected by the new grammar.

## Source and documentation migration

The offline tools/migrate_square_brackets.py converts explicit old application
markers and formal headers, preserving GARNS strings/comments and comparisons.
It handles generated Python fixture fragments without replacing empty strings
with placeholders. It is not loaded by runtime parsing. Historical Earley-to-
LALR migration tests now check the two offline conversions in sequence.

Current top-level docs, active draft examples, and generated public examples
are updated. Superseded identifier-alias text and filed historical review
reports remain historical records. Source evidence hashes are updated only
when matching the previous committed bytes of changed GARNS files; unrelated
pre-existing evidence mismatches are not silently repaired.

## Evidence and limits

- Historical feasibility observations: SquareBracketTemplates-Probe.md and
  SquareBracketTemplates-ProbeResults.json. These are not current acceptance.
- Pre-correction full unit run: 778 tests, green with one existing Windows
  privilege skip. Independent review nevertheless found three localized defects;
  see the two verbatim reports and SquareBracketTemplates-RemPlan.md. The
  correction has 12 focused bracket/migration methods passing; a final full run
  is due on that corrected tuple.
- Targeted bracket methods cover both engines, comparison arguments,
  runtime indexing, index errors, local shadowing, neutral CST steps, rejected
  old spelling, and optional unions. A validity check with division by zero
  verifies indexing does not compute operands during supports.
- Offline migration methods cover preserved comparisons/strings/comments,
  nested applications, dynamic formal headers, and empty fixture fragments.
- All 201 public files have exactly matching Python/native documents including
  every token and source position: SquareBracketTemplates-CorpusParity.json.
- Per-application semantic and inventory/selection reports show 12 of 13
  applications passing. TenantMind's pre-existing runtime-to-constant failure
  remains; TacticalRMM passes the current inventory/selection check. The
  semantic checks are rerun after the receiver corrections.

Reviewers must attack the actual code, not infer correctness from these counts.
The acceptance boundary includes no new live-database behavior. After GO/GO and
final regression evidence, merge the root checkpoint into the two clones while
preserving their local instructions and separately authored plans.
