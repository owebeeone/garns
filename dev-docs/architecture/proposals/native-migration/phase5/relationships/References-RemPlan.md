# Reference metadata corrective round 1

One patch on GARNS 6f955dc under references.gyld.py. Both reviewer examples and the separate identity argument difference failed against the installed release. These are local corrections to existing access metadata. Keep coverage and graph semantics unchanged.

| Finding | Disposition | Closure test |
| --- | --- | --- |
| Code P2-1 | Use the resolved relation prefix for direct field projections. Keep the inverse suffix for inverse navigation. | test_projection_blames_relation_prefix requires 1.121 and 1.157 for bare and qualified multiline cases. |
| State P2-1 | Retain the earliest authored site for duplicate accesses regardless of stack order. | test_first_handler_use_across_consumers requires one edge at 2.13 for two handlers and both consumers. |
| Lane owner | Retain the identity actual on a remove through a directly typed parameter. | test_identity_argument_and_remove_have_separate_sites distinguishes the argument line from the removal operand and requires one merged origin. |

Repeat the installed and regression checks and both peer-blind reviews.
