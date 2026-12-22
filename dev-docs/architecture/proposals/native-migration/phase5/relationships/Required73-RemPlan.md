# Required73 joint remediation

GARNS 090c66c and GWZ 8773f30. Code NO-GO, State GO. One local change under the existing scope.

| Finding | Disposition | Regression |
|---|---|---|
| Code P2-1 | Read the direct optional modifier on the field block or field. Use the same rule for terminal equality and navigation, preserving the separate optional type check. | RuntimeRepairs.test_relationship_modifier_scope covers policy.optional in both spellings, graph recovery and actual optional rejection. |

State found no blocking issue. Track ordering on explicit identities separately from equality. Repeat both reviews and suites.
