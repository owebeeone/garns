# Runtime948 remediation 1

Both axes independently demonstrated the same malformed link. Merge the following corrections in one patch against ebc85ee.

- Accept Code P2-1 and State P2-2. Require intermediate suffixes to have no result type, matching the producer. RuntimeRepairs.test_projection must reject the copied final result and round-trip both intact paths.
- Accept State P2-1. Compare against the intrinsic Boolean after resolving transparent aliases. RuntimeRepairs.test_context and test_predicate must reject a record named Boolean and retain ordinary calls in both modes.

Rerun the full suite, application comparison and both independent reviews.
