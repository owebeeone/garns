# Grouped declaration failures

Round 2 at b314899b closed the five original defects. Diagnostics-ReviewCode-2.md P2-4 shows that direct declaration consumers still render only the first grouped failure. Diagnostics-ReviewState-2.md approved the first correction.

- Apply the existing grouped presentation to declaration consumers that record errors. Keep the single-error API and avoid emitting failures on speculative paths.
- For type defaults and operation parameter types, require Missing and Absent exactly once each at their written locations. Check open and created variants, valid controls and neighboring declaration forms. Preserve the accepted treatment of dependent checks.
- Re-run the prior guard, forwarding, mutation and shared-provider controls. Check ordinary and strict library diagnostics, selected routes and the original historical and application inputs.
