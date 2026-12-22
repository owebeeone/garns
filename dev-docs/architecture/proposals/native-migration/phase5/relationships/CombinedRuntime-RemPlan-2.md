# CombinedRuntime remediation 2

Against e57f8ee, retain the five closed regressions and complete the two partially fixed invariants in one importer patch.

- Code P2-5. Unwrap transparent key aliases independently with bounded work. Round-trip direct and nested text keys with aliased payloads. Reject mismatches and malformed cycles.
- State P2-2 and Code P2-6. Validate the actual resource edge for direct, enclosing and qualified component paths including unused aliases. Exercise both reports, intact imports, redirects across different and same-named resources, and alias controls. Preserve provider identity.

Rerun the combined gates and both reviews. No public contract changes or widening to external dependencies.
