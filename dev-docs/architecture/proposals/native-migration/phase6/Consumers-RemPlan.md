# Consumer review remediation

The candidate remains blocked pending both re-verdicts. See Consumers-ReviewCode.md and Consumers-ReviewState.md. Retire nothing.

1. Code P2-1 and State P2-2 require both offending identifiers to remain observable in Python. Restore the matching diagnostic message checks and demonstrate failures for generic replacements. Keep the native column assertions.
2. Code P2-2 and State P3-1 require provenance on the right diagnostic. Restore the original code-filtered rejection helper and test a changed code and a displaced use-site link.
3. State P2-1 requires the audit to fail on traversal errors. Exercise root and nested permission failures under strict mode.

Scope remains tests and audit tooling. Rerun the affected tests, discovery rehearsal and boundary checks. Carry forward compiler and corpus checks only if unaffected. Approval applies solely to the migration checkpoint.
