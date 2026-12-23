# Combined library review, first remediation

Evidence for bodiesrepair.gyld.py. Both first-round reports concern garns 21e3e4c7 at GWZ 8120036d. Reproduce on the original candidate and replay on the new release wheel.

- Code and State P2-1. Compare resolved policy parameter types across frames. Different aliases of the same type must work. Identically named aliases with incompatible types must fail.
- Code and State P2-2. Local policy parameters shadow outer context names. A scalar receiver fails. Renaming it restores access to the context.
- Code P2-3. Check policy header target categories before application. Reject a Boolean in row and Integer in context. Keep valid policy headers usable.
- Code P2-4. Resolve task keys in the task input scope. Reject a missing key even when the enqueue payload is correct. Check the corresponding well-formed declaration.
- State P2-3. Inspect both arms of unions and nested evidence paths. Reject ordinary operation inputs or source data containing host evidence and accept ordinary scalar unions.

Repeat both checks on the scoped controls, the strict completion probes and the full suite. Both axes must reassess against the pinned revision.
