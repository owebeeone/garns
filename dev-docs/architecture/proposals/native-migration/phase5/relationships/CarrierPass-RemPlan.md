# CarrierPass joint remediation

Both reviews rejected a5013e6 / 154ecb6. Merge duplicate findings into three local corrections, preserving the design and full regression gates.

| Findings | Correction | Focused regression |
|---|---|---|
| Code P2-1, State P2-2 | Inspect underlying intent requirements beneath constrained wrappers without authorizing outward projection or widening fallback admission. | test_constrained_wrapper |
| Code P2-2, State P2-1 | Key intent visits by declaration and environment. Preserve cycle detection. | test_repeated_generic |
| Code P2-3 | Alternate transparent and optional peeling for literal defaults. | test_alias_optional |

Recheck the patched commit with both axes and compare both corpus modes to the original baseline.
