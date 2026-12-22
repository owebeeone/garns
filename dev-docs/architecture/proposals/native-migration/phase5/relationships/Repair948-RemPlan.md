# Repair948 remediation 1

Both axes independently reproduced the same local defect at 657d7c1. Accept Code P2-1 and State P2-1 together. Restrict the constraint importer to the existing grammar for whole digit tokens and quoted strings without outer whitespace. No parser change.

Closure for both findings is ApplicationRepairs.test_key. Reject leading zeroes and padded strings including equal-width substitutions with E_GRAPH_FORMAT. Round-trip zero, eleven, empty and nonempty strings as well as Boolean and absent values. Rerun the suite and both reviews.
