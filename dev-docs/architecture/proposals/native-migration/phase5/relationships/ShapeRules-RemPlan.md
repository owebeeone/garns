# ShapeRules remediation

* Code P2-1 accepted. Read the same modifier block for check and analysis. Close with test_block_role. Also check fixed list constructors with open elements and retain obligations on unresolved parameters in test_generic_role.
* State P2-1 accepted. Make integer requirement failure local to its arm. Close with test_union_constraint in both orders, including a viable later alternative. Preserve the direct diagnostic.

Rebuild the release wheel, rerun native, unit, installed, fixture and corpus gates and obtain independent re-verdicts on the combined revision.

The full unit gate also caught an incomplete corpus discovery expectation after translations102. Require exactly both authorized corpus classes and exclude both from unit discovery. Verify test_groups_discover_only_their_explicit_cases and the unit suite. This only changes the selection test, never the runner.
