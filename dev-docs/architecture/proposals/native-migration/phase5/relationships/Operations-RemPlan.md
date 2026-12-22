# Operations review round one

Both axes independently rejected GARNS c5a2bbd / GWZ cea5b4d. Both local P2s identify one root cause. The receiver is separate from the operation parameter reference in the published projection.

* Code P2-1 accepted. Publish the checked identity type on the existing parameter expression. Require the same receiver during import. Exercise a single redirected field update with an otherwise identical row resource in `test_operation_receiver`.
* State P2-1 accepted. Within one operation require a consistent receiver for every use of a given parameter. Exercise a redirected repeated use in `test_operation_receiver`, including a coordinated change to that use’s type and a valid pair with different parameters.

One patch under operations.gyld.py. Reuse the existing expression result type and applied identity declaration. No schema revision or new query rule. Recheck the two counterexamples on one committed revision via the same reviewers and rerun the gates.
