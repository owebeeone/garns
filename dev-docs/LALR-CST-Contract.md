# Deterministic CST v3 contract

The shared canonical grammar is `garns/grammar.lark`. Python Lark and the native
parser consume the same grammar/table definition and publish `garns.cst.v3`.
The current shared grammar compiles 1,375 rules (2,936 states) with strict zero
conflicts, including the variadic pack syntax (VariadicTemplates-ImplementationPlan-DRAFT.md, D1).
Consumers read its native CST directly through `garns/cst.py`; no former Earley
AST is reconstructed. Prior grammar is available in Git, not as a runtime fallback.

## Authored syntax changes

- Applications use `Name[Args]`; declaration/formal headers also use square brackets.
  Nested applications use `F[list[Integer]]`. No double-colon marker is accepted.
- Comparison expressions need no additional angle-delimiter grouping:
  `C[N > 0]`. Formal defaults use the same expression grammar.
- Indexing and application have a shared bracket suffix. Receiver resolution,
  not parsing or speculative lookahead, decides which operation is applicable.
- Queue assignments use comma separators. Boolean expressions still use `and`.
- Query clause chains omit optional internal semicolons; statement and selection
  branch separators retain their owning semicolons.

Selector `for`/`by`, named call arguments `name=expr`, brace query maps, host
`requires`, soft names such as `value`/`from`, and `without {fields}` retain their
spellings. Trivia-aware lexical role tokens classify uniquely identifying loop,
keyed-selector and host-requirement prefixes. They consume only the original word.
The table has no shift/reduce or reduce/reduce conflict resolution by rule priority.

## Direct node roles

`path(name, postfix_part*)` owns a neutral reference spine. A postfix part is a
member, `bracket_arguments`, call arguments, or `without` fields; a `pack_index`
child (`Pattern...[I]`, one `...[` terminal with no inner space) is a pack-indexing
step that `reference_spine` reports as `ReferenceStep(kind='pack_index')`. Non-reference
receivers use `postfix(receiver, postfix_part*)`; explicit grouping stays visible.
`reference_spine` preserves these distinct steps. `static_names` returns only a
plain dotted member path; it never flattens applications or calls into names.

`boolean_sequence` holds flat alternating operands and Boolean operator nodes.
A single operand denotes the original scalar, including a type/name reference.
`boolean_chain` exposes operand and operator views without evaluation; consumers
implement AND above OR above right-associative IMPLIES. An `exists_expr`
owns its wide WHERE body and is opaque to the outer chain.

`argument` optionally owns `name` and `=` before its RHS. `scalar(argument)` exposes
the RHS; `call_arguments` retains the label and original argument syntax.
`binding_head(path, EQUAL)` is shared by ordinary bindings and query-map bindings.

Record/resource declarations own explicit extent nodes. `declaration_body` follows
only extent roles to the owning body, excluding conformance field modifiers.
Specializations retain their raw `specialization_decl` CST in semantic models;
model declaration-kind fields identify the selected family without rewriting CST.
Module formals have a direct `module` token; nested `template_parameters` distinguish
module-family formals. Local/family guards remain direct declaration children.

## Migration and evidence

`tools/migrate_square_brackets.py` converts explicit legacy application markers
and formal headers, including Python fixture fragments. It is an offline source
migration tool, not a compiler fallback. Bracket suffixes are represented by
`ReferenceStep(kind='bracket', arguments=...)`; template-versus-index dispatch
belongs to receiver resolution. `optional_generic` owns `bracket_arguments`;
prefix optional remains distinct. A trivia-aware `OPTIONAL_APPLY` lexical role
identifies the existing `optional[...]` spelling without semantic lookup. Both
optional spellings and unions containing optional types remain supported.
Current verification is recorded separately for this switch.

### Historical Earley-to-LALR migration evidence

`tools/migrate_lalr_source.py` is an offline explicit-write tool. It obtains the
immutable control grammar at revision `0692ecfb5fa9e6145a54c1d1b7a392a226b70b31`,
walks packed forest token positions, and inserts markers only at application
openers. Formal headers, comments, strings and comparison operators are preserved.
Positions with both application and comparison roles require manual review.
It does not migrate Python-generated fragments, queue separators, or query
semicolons; those need explicit source edits. It changes no manifests or hashes.

Focused executable evidence: `test_native_cst.py` (six methods),
`test_lalr_source_migration.py` (four methods), and `test_native_candidate.py` (three
methods). These passed on the shared integration tree. Crossroute acceptance
fixtures have application markers updated and all eight acceptance methods pass.
The critical concepts/generic/template/target-naming group passes 161 methods.
Complete unit and corpus regression remains an integration responsibility, not
implied by these focused results.

The preferred prototype compiled 1,393 rules/2,972 states with strict zero conflicts.
The migrated OSF navigation source (94,812 LF bytes, 624 application markers)
parsed in roughly 0.3Ã¢â‚¬â€œ0.44 seconds in Python Lark, compared with about 35 seconds
for the prior Earley grammar. These are isolated prototype measurements, not a
claim that current full corpus validation has finished.

## Variadic pack roles

- `pack_parameter`: `[public] ...Name` inside `template_parameters`. `public` is parsed
  so the resolver can report `E_PACK_PUBLIC` at a position.
- `pack_expansion`: `Pattern...` as a whole element of `bracket_arguments`. The pattern
  is the entire argument, so `A | Args...` expands the union. `...` anywhere else is a
  parse error.
- `pack_index`: `Pattern...[I]` as a postfix step, in argument lists and expressions.
- `bracket_arguments` may be empty (`F[]`), dispatched on the receiver like any bracket
  suffix. `template_parameters` still needs at least one formal, so
  `module C[module Maker[]]` stays a parse error.
