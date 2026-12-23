# Round 13 closure matrix

Evidence for switchexitaliasclosure.gyld.py. The reviewed candidate was
c38af12. The full Code and State reports are adjacent. Apply one correction
under the same native graph contract and verify each row independently.

| Finding | Disposition | Closure test in AppliedFieldAliases |
|---|---|---|
| Code P2-1 | Retain ordered alias formal bindings against canonical actuals | test_alias_formals_follow_argument_order |
| Code P2-2 | Visit unused record arguments before publication | test_unused_record_actuals |
| State P2-1 | Same correction including list and union contexts | test_unused_record_actuals |
| Code P2-3 | Use the plain alias declaration in its provider | test_plain_alias_declaration |
| State P2-2 | Same correction for grouped names and union alternatives | test_plain_alias_declaration |
| State P2-3 | Require a published type in each union slot before access | test_indirect_argument_cycle_and_dangling_union_arm |

Also reject missing bindings on an applied alias in test_import_rejects_invalid_alias_edges.
Repeat C1–C5, both circular argument controls and A–E. Reviewers decide closure.
