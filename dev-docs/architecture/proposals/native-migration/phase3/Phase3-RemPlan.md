# Phase 3 merged review dispositions

Evidence for result.gyld.py at GARNS 3ff2fd3 and GWZ a28b8b9. Both reviewers returned NO-GO. The following items are accepted for one correction and independent recheck.

| Finding | Local correction | Closure test |
| --- | --- | --- |
| Code P2-1 and State P2-4 | Compute protected access using lexical ownership and transitive ancestry without impersonating the base. | test_transitive_protected_access, authorized alone and both orders with an outsider |
| Code P2-2 | Resolve stored key components, reject repeats and require present stable scalar source keys. | test_key_paths_and_types, including id.bad, id,id, nested valid path, optional, list and record |
| Code P2-3 | Wait for the child to acknowledge each closed reader before polling again. | test_no_native_source_reopen, repeated eight-control and zero-normal runs |
| State P2-1 | Distinguish symbolic substitutions from unresolved inputs to pending bases. | test_pending_bases_and_concrete_nested_fields checks D.Bad obligation and strict 3 |
| State P2-2 | Carry bound environments through nested declarations. | Same method verifies E_MEMBER and exit 1 for applied R.id |
| State P2-3 | Resolve both module equality operands and compare identities or retain obligations. | test_body_requirements checks two missing names, equal and distinct instances |

Additional lane checks in the same patch cover pack index obligations, missing base names and typed field defaults. No public switch or change to reference evidence.
