# Phase 4 focused depth correction after 7675a97

State reported GO. Code closed both previous P2s and found one local P2-1 regression. The shared relation helper resets queue depth. This bypasses the existing selected closure guard on chains of external views. Under review-loop step 5.6 the third correction is restricted to this non-architectural issue.

Carry the current queue depth into relation scheduling from reads, removals, view dependencies, declared dependencies and relationships. Preserve the same increment for component calls. No public API, graph, output policy or scheduler key changes. The new 18-relation regression failed on the candidate. Require E_CREATION_LIMIT and blocked coverage at depth 3, complete coverage at 128, then the same failure at 3. Repeat both focused verdicts and full regressions.
