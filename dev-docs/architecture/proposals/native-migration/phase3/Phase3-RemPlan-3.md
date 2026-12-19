# Phase 3 local corrections

Both reviewers explicitly classified the remaining findings at e0243e1 as local. Apply the review-loop Step 5.6 exception for one correction confined to non-architectural issues. No phase advancement.

| Finding | Disposition | Closure |
| --- | --- | --- |
| Code P2-1 | Use existing selection answers for specialized base ownership in both lookup and protected derivation. | test_specialized_base_visibility checks explicit and inherited names, public and protected, both caller orders. |
| State P2-7 | Check shared paths in the owning environment including declarations without a local name. | test_shared_bases_and_adoption checks missing targets, wrong kind, created and bound targets. |
| State P2-8 | Explicitly reject unsupported adoption at its authored site. | Same test requires E_NATIVE_REPORT_UNSUPPORTED, failed status and incomplete result. |

Retain the existing snapshot API, request keys, diagnostic transport and cache boundaries. No changes to other features.
