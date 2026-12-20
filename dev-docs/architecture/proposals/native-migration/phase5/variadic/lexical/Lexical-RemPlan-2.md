# Bound module receivers after 48c8618

Both reviewers confirmed closure of all earlier cases. Accept both local P2-2 findings as one omission from relative receiver projection. When an actual is a nested module, its lexical parents supply bindings too. Include those inputs relative to the receiver, preferring the nearest binding and preserving explicit arguments. Use these paths also for failures through a bound signature receiver.

- Code P2-2 closes on K at 235/259 inherited and 240/272 direct.
- State P2-2 closes on Via at 256/285 inherited and 261/296 direct.

The new test_bound_module_actual_keeps_enclosing_inputs failed on all four before correction. Check each in both orders with distinct owners and hop notes across live roots, imports and library results. All 31 focused tests passed after correction. Replace the pair for the changed projection call graph. Require independent replay of both findings with previous controls, plus the full regression gates.
