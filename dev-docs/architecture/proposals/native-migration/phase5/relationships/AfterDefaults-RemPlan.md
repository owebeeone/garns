# Application checks remediation

Both independent reviews of 0518a1e found local P2 issues. The owner scope remains unchanged.

* Code P2-1. Apply distinct output label validation to single-source declarations as well as joins. Verify duplicate and distinct labels in both modes. Existing single-resource behavior is separate.
* State P2-1. Compare field declarations before checking numeric orderability in resource rules. Test all four operators with distinct intents, equal intents, literals and Boolean fields. Keep the existing record behavior outside the newly supported resource rules.
* Installed regression. The query host-call path classified an unsupported builtin length call as a type error. Retain the original unsupported diagnostic for builtin calls. Keep the existing public parity test unchanged.

Repeat the focused probes, both full scans, broader gates and independent reviews. The resource marker in keyless.gyld.py is a design alternative only.
