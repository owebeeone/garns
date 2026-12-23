# Native diagnostics correction and recheck

Review of d12efe27 recorded Code and State P2-1 together, plus two further findings on each axis. Keep the original diagnostics.gyld.py mandate.

- Both P2-1 findings require both independent guard names at their own locations exactly once in open and instantiated ordinary and specialized modules.
- Code P2-2 requires all three independent missing names in nested arguments. Code P2-3 requires both concrete locations across a transparent alias without losing forwarding notes.
- State P2-2 requires independent parameter failures alongside read-only mutation targets in both orders. State P2-3 requires inherited providers to be recognized through visible bases with cycle guards and absent members to stay missing.
- For 826 avoid a second error on the field label when the declaration already has an invalid field type. Full general support for structural operation inputs is outside this correction.
- The original first 1456 serialized inputs are independently replayable. Use the original synthetic test_validation_cli.py test_imported_template_and_inherited_substitution to reconstruct line 1457, whose temporary-file source text was absent in the trace.

Recheck both review axes on the same candidate and repeat the historical, installed and public routes.
