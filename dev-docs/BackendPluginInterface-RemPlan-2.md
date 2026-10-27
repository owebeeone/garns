# Backend design remediation — round 2

Status: proposed closure; independent re-verdicts required.

Both replacement reviewers independently closed every original finding and found
the same local omission in the new IR slice. Both explicitly classified it as
non-architectural. This is the second and final planned remediation round.

| Finding | Disposition | Correction | Closure oracle |
| --- | --- | --- | --- |
| Consistency P2-3 | Accept | Derived result type must equal destination field type by nominal ID before mapping | I32 expression into Small(0..10), or into a distinct same-bounds type, refuses |
| Safety P2-3 | Accept, same root | Same exact nominal destination-type rule; no implicit conversion | I32 expression into U8(0..255), or into a distinct same-bounds type, refuses |

Add both narrow-range examples and the equal-carrier nominal example to the
common negative cases. Keep the existing positive model and arithmetic behavior.
Any future conversion requires an explicit admitted node, not destination coercion.
Only BackendSchemaIRSlice.md changes semantically; no code or fixtures change.

Continue the same replacement reviewers for focused re-verdicts with their
context intact. They must retrace their P2-3 counterexamples and verify prior
closures remain intact. Exactly two reviewers cover this revision; no supplementary
axis or implementation work is authorized. Apply the review-loop stop rule if a
reviewer identifies a new architectural root cause beyond the bounded process.
