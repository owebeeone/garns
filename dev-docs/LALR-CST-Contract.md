# Deterministic CST v2 contract

The shared canonical grammar is `garns/grammar.lark`. Python Lark and the native
parser consume the same grammar/table definition and publish `garns.cst.v2`.
The current shared grammar compiles 1,397 rules with strict zero conflicts.
Consumers read its native CST directly through `garns/cst.py`; no former Earley
AST is reconstructed. Prior grammar is available in Git, not as a runtime fallback.

## Authored syntax changes

- Applications use `Name::<Args>`; declaration/formal headers retain `<...>`.
  Nested applications also carry the marker: `F::<list::<Integer>>`.
- Parenthesize angle comparisons in application actuals/defaults, for example
  `C::<(N > 0)>`. A formal header followed by assignment must separate the tokens:
  `concept C<value N:Integer=1> = evaluate(N>0)`; adjacent `>=` is a comparator.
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
member, `type_arguments`, call arguments, index, or `without` fields. Non-reference
receivers use `postfix(receiver, postfix_part*)`; explicit grouping stays visible.
`reference_spine` preserves these distinct steps. `static_names` returns only a
plain dotted member path; it never flattens applications or calls into names.

`boolean_sequence` and `argument_boolean` hold flat alternating operands and Boolean operator nodes.
A single operand denotes the original scalar, including a type/name reference.
`boolean_chain` exposes operand and operator views without evaluation; consumers
implement AND above OR above right-associative IMPLIES. An `exists_expr` or
`argument_exists` owns its wide WHERE body and is opaque to the outer chain.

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
parsed in roughly 0.3â€“0.44 seconds in Python Lark, compared with about 35 seconds
for the prior Earley grammar. These are isolated prototype measurements, not a
claim that current full corpus validation has finished.
