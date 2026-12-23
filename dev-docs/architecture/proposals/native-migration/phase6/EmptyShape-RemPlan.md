# Empty structural type review correction

Code P2-1 and State P2-1 reproduce the same loss of declared type in callable checks. Direct constraints reject the distinct value declaration, but probing a call unwraps it and chooses the specialization.

Preserve the declared operand for empty structural matching. Cover direct references and function results in both check and analyze. A distinct value over a record must fall back, while a record and transparent type alias should select. Retain ordinary scalar compatibility and type versus value dispatch.

Rebuild, rerun both review examples, check historical differences and all regression suites, and request independent re-review against the original criteria.
