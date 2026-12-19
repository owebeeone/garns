# Phase 4 remediation after bd21a9c

Both reports are NO-GO. All eight P2 reports are grounded in Targets, caller visibility, or safe proposal output. Two pairs independently identify the same defects. Address these in one GARNS patch with synthetic tests and no change to the production switch.

| Report | Correction and closure test in test_native_selected.py |
|---|---|
| Code P2-1 | Follow external relation owners in the selected queue. Verify a missing field type blocks coverage and a valid external read appears in the inventory and edges. |
| Code P2-2 and State P2-1 | Request executable members through the Rust scheduler with the requesting scope and environment. Reject private predicates and allow public equivalents. |
| State P2-2 | Bind named arguments by formal, reject unknown and repeated names, and accept a reordered heterogeneous call. |
| Code P2-3 and State P2-3 | Check direct projection fields, types, output completeness and key preservation. Reject unchecked filters and dependencies. Verify all counterexamples plus a simple valid view. |
| State P2-4 | Reject unhandled resource members and validate identity shape and type. Require blocked coverage on the unresolved rule. |
| State P2-5 | Reject invalid quoted renamer scalars before decoding. Verify malformed surrogate input produces no proposal and ordinary proposals reparse. |

The lane owner independently reproduced Code P2-1 and found a second instance-identity problem. Two creations of a derived module collapsed to one inherited resource without a creation path. Retain the source component frame in the member query and selected base walk. Test two instances with a read of only the first. Shared components retain their own creation.

The member query key and executable call graph change, so fresh Code and State reviewers must inherit verification of all prior findings. Recheck the full test suites and reviewed conformance replay.
