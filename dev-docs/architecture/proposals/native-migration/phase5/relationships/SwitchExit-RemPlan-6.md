# SwitchExit review 6 replay map

See switchexitpolicies.gyld.py for the owner decision and scope. Test each correction against the same installed candidate.

| Review 6 | Disposition and closure test |
|---|---|
| Code 6 | Fix the regression first. Prove a sibling assignment over exactly the same symbolic type, keep both fields and reject missing names. |
| Code 5 | Allow explicit full-arity arguments even when a default exists. Verify the actual type and retain default checks. |
| Code 1 | Carry callback edges into selected analysis. Require exit zero with the referenced method. |
| Code 2 | Type embedded calls in their enclosing expression and reject missing methods. |
| Code 3 | Check direct default calls against row inputs. Reject wrong argument types. |
| Code 4 | Validate every runtime list element including missing names. |
| State 1 | Admit complete value argument syntax. Corrupt operators and brackets. |
| State 2 | Validate prefixed optional types. Corrupt the prefix. |
| State 3 | Retain nonempty object bindings. Corrupt binding operators. |
