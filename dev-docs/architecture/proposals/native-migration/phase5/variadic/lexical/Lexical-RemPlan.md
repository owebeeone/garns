# Enclosing formal inheritance after 38fed17

Both reviewers confirmed the previous examples closed. Accept Code P2-1 and State P2-1 as one local defect under the same owner ruling. Nested inheritance from a module formal has no explicit child bindings at the point of lookup. Derive relative bindings from the receiver just as ordinary selection does, preserving explicit inputs when present.

- Code P2-1 closes on DE and ED at 215/239, with the direct control at 220/250.
- State P2-1 closes on AB and BA at 217/241, with the direct control at 222/252.

The expanded test_inherited_lexical_module_keeps_enclosing_actual reproduced all four failures before correction. Require ordered hops, per-root ownership and distinct library diagnostics. The 30 focused tests pass after correction. Repeat the independent review with fresh reviewers for the new call from inherited lookup to relative_bindings. Check both prior reports and the original examples.
