# SwitchExit coverage evidence and replay map

The decision source is switchexitcoverage.gyld.py. Review 5 counterexamples are recorded in SwitchExit-ReviewCode-5.md and SwitchExit-ReviewState-5.md. Reference snapshot 9c2d665 has the same compiler as 50b4bee.

| Probe family | Cases | Previous round trips | Candidate round trips | Rejections |
|---|---:|---:|---:|---:|
| Record field | 9 | 4 | 8 | 1 |
| Record use | 9 | 4 | 8 | 1 |
| Trait field and guarded and plain trait members | 19 | 6 | 18 | 1 |
| Resource use | 9 | 4 | 8 | 1 |
| Requirements | 9 | 3 | 7 | 2 |
| Identity arguments | 8 | 3 | 5 | 3 |
| Assignment call inputs | 4 | 1 | 3 | 1 |
| Generic record applications | 9 | 3 | 7 | 2 |
| Total | 76 | 28 | 64 | 12 |

The table counts exact graph reimports. A rejection can be the required outcome. The controls are missing assignments in four roles, a missing or non-Boolean predicate, missing, wrong-type and unsupported division identity operands, a missing callback input and incorrect arity or missing generic type. Recheck both compiler reports and public graph routes. The table does not cover all permutations.

| Finding | Replay and invariant |
|---|---|
| Code 1 | Resolve assignment and default names inside relationship blocks on rows and resources. |
| Code 2, 6 and State 4 | Check sibling reads and compound policies in their declaration scope. Type-check both conditional branches and every set element. |
| Code 3 and State 3 | Check trait guards, relationships, derived fields and rules with their original owners. |
| Code 4 | Preserve ordered arguments of user records, open and applied, through repeated references, multiple providers, nested fields and union arms. Keep genuine pending cases blocked. |
| Code 5 and State 1, 2, 5 | Use expression grammar for computed arguments and comparisons. Reject altered operators, broken delimiters and invalid path names. |

Reproduction and additional malformed-input controls are in native/resolver/tests/trait_use_and_open_fields.rs, tests/test_switch_fields.py and tests/test_runtime_repairs.py. The matrix uses the same synthetic world, record, resource and build structure as the review examples.
