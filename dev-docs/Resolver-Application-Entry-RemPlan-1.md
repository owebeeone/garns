# Native library entry remediation 1

Scope: GARNS publication/import checks and synthetic regressions only. Taut, grammar, dependency manifests and production application switching remain unchanged.

Both reviewers independently found P2-1: imported contexts default their role, so role cannot establish plain module identity. Reject module roots with arguments or bindings; do not claim the wire encodes an unrepresented role. Contexts without any encoded distinction cannot be identified from opaque IDs. Existing alias-target contextual nodes remain supported.

Code P2-2: enforce supported nominal categories before cache reuse. Record aliases remain unsupported in this bounded slice, consistently in either authored order. This avoids expanding the accepted alias representation during remediation.

Closure: mutate the existing defaults fixture into an applied-module root, and a bindings-only module root, requiring E_GRAPH_FORMAT. Preserve plain module round trips and contextual alias goldens. Exercise record/alias order permutations with a healthy sibling, requiring E_GRAPH_UNSUPPORTED for both. Run focused Rust and real-extension Python suites; return the settled revision to the originating reviewers.
