# LALR/native parser integration checkpoint

Status: implementation checkpoint, not final acceptance. Concepts remains
accepted through Gate B; Gate C is pending the resolver migration and full tests.

The operator authorized a shared LALR(1) grammar, a new CST without legacy tree
reconstruction, an optional Rust runtime with Python/Lark fallback, and then
completion of concepts Gate C. All work remains on main; nothing is pushed.

## Present at this checkpoint

- One canonical `garns/grammar.lark`, with strict conflict-free LALR tables.
- Native CST v2 and direct read-only syntax views in `garns/cst.py`.
- Optional PyO3 extension, generated tables, exporter, and native availability API.
- Parser document dispatch: auto/native/python; only native unavailability may
  fall back, never a native syntax or internal parsing error.
- Shared Boolean/value evaluation, static operand checking and condition modes
  consume native CST directly. Candidate collection and binding migration begun.
- Persistent Python parsing-table cache with atomic file replacement.

The separate prototype measured about 19 ms for Rust parsing, and about 49 ms
from a warm Python call to a complete ordinary Python document. Equivalent
Python/Lark document production measured about 361 ms on the same host. These
are prototype measurements, not accepted production or cross-platform claims.
The installed component matches the complete document for OSF and 35 additional
controls, including Unicode, CRLF, documentation and contextual keyword cases.

Immediately before this checkpoint: 47 focused native/parser-expression tests
and four direct native CST tests pass. Native wheel build/install and six native
boundary tests were verified during component integration. The full existing
suite is not expected to pass until source fixtures and all semantic consumers
are migrated; no full-suite or end-to-end acceptance is claimed.

## Outstanding

1. Migrate the main resolver, type/application resolution, specialization,
   dependency tracking and graph adapters to the native reference/body forms.
2. Complete candidate route verification and migrate authored fixtures to the
   explicit application marker, with source changes audited separately.
3. Verify Python/native diagnostics and full-corpus parity, concepts failure and
   identity contracts, and GARNS-to-PostgreSQL goldens.
4. Run complete regressions, then settled Gate C review and bounded remediation.
5. Validate packaging/platform support before release. The local installed wheel
   establishes neither broad wheel availability nor distribution readiness.

The old Earley grammar is available through Git history for comparison only.
It is not a supported fallback and no old-AST compatibility normalizer is added.

## Resolver integration checkpoint

The main resolver, candidate route, graph and PostgreSQL probe now consume CST
v2 directly. Flat Boolean chains avoid artificial depth growth; genuinely deep
trees return a shared explicit budget diagnostic rather than stack overflow.
The user subsequently requested removal of the CLI file-size cap; both the cap
and its option are removed. The normal worker timeout is unchanged.

Verification before this checkpoint: the full unit run passed 751 tests with
one existing Windows symbolic-link privilege skip. The subsequent nested-optional
type correction has three focused positive regressions. Parser tests pass,
including input above the former file-size limit. Native generation/safety
tests pass, and Python/native full-document equality holds across all 201
corpus schemas. The actual corpus inventory/syntax test passes all 201 files.

Corpus compiler/selected-world checks are still being finalized. TenantMind's
previously reproduced runtime-to-constant error and TacticalRMM evidence-script
hash discrepancies remain separately documented baseline findings; these are
not hidden by updated schema artifact hashes. The corpus syntax-only migration
and its narrowly scoped hash changes are documented in
`LALR-Corpus-Migration-Audit.md` and its exact plan.

This is the operator-requested commit/push checkpoint before the final Gate C
review, not a GO verdict. A later settled run and dual review remain required.
