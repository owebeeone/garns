# Relationship publication review disposition, second correction

Both reviews closed the previous findings at 195f92b. Both returned NO-GO. Three local P2 reports identify two reproducible defects in the relationship import contract in result.gyld.py.

* Code P2-1. Reject swaps between identically named worlds. Preserve the checked target scope in the new relationship arm and compare it with actual component paths and world membership on import. A blanket same-world restriction would break explicit external references. Exercise test_import_rejects_relationship_swaps_between_identically_named_worlds and test_relationship_shared_and_external_providers.
* Code P2-2 and State P2-1. Reject multiple applied identity declarations for a single resource in the Rust importer. Exercise test_import_rejects_split_identity_applications.

Both negative regressions failed before correction. All 81 focused tests pass after regeneration and correction. An internally consistent rewrite cannot be authenticated against absent source. No change to language rules. Replace both reviewers for round three because the new wire arm changed. Replay all counterexamples and recheck the focused contract.
