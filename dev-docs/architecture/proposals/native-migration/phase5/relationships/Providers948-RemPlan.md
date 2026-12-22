# Providers948 remediation 1

Accept both independent findings on 3446a3b and correct them in one patch.

- Code P2-1. Defer arguments whose data types depend on unresolved substitutions. Providers.test_deferred_context must show an open obligation and recheck Text and Integer bindings in repeated calls.
- State P2-1. Inspect nested type arguments for signatures. Providers.test_context must reject direct, optional, list and union cases in both modes and preserve optional Text.

Repeat suites, corpus comparison and independent reviews.
