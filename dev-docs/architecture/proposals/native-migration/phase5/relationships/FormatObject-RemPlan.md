# Defaults review remediation

Code P2-1 blocks acceptance of 77cfb80. State reported GO. The first release candidate accepted both an empty object and an empty list nested under a byte-limited format. Those defaults require a proof that the compiler cannot currently provide. Use the same property check whenever an empty or populated collection traverses a format, including standalone and nested traversal. Keep supported metadata and reject unproved limits. No change to codec execution.

Closure requires both modes in repeated and reversed order to reject both limited children and accept the corresponding unlimited children. Compare all application diagnostics with the first candidate, run the broader suites and obtain both independent re-verdicts. This is one localized correction to the scope of formatobject.gyld.py.
