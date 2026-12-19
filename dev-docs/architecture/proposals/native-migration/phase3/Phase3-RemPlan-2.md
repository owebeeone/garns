# Phase 3 second merged correction

Evidence for result.gyld.py following f4e2479. Accept both NO-GO reports. Preserve all earlier controls. Protected access now asks the scheduler for the resolved base, so review the new dependency edge with fresh independent reviewers.

| Finding | Disposition | Closure test |
| --- | --- | --- |
| Code P2-1 and State P2-6 | Follow the resolved base identity through aliases and preserve requester identity. | test_resolved_base_access checks direct and aliased bases plus outside denial in both orders. |
| Code P2-2 | Carry pending key status separately from valid and invalid. | test_generic_source_key checks strict 3, Integer admission and list rejection with E_COLLECTION_KEY. |
| State P2-5 | Schedule the bound owner including its bases and body requirements before recursing into the members. | test_bound_owners checks E_MEMBER, E_INSTANCE_IDENTITY and equal component success. |

No changes to supported commands, other repositories, evidence pins or existing bindings in this correction.
