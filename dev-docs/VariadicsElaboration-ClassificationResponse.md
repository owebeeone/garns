# Response: heterogeneous pack classification

The classification rule is now explicit in the variadic draft. A concrete pack
element has one category and canonical identity obtained by compile-time evaluation
or ordinary resolution. Specialization tests that binding; it never reinterprets
the same argument as a second kind, follows a different alias target, skips a
nearer binding, or implicitly applies a family to make a candidate succeed.
An instrumented no-second-kind-retry test is part of the minimum coverage.

Ordinary names use one map per scope: duplicate type/value/module declarations
in the same slot are errors. Existing lexical shadowing chooses the binding;
existing inherited/imported ambiguity stays an error. There is no category-based
search for a different entity after matching fails.

Explicit applications are not treated as effect-free syntax inspection. Forming
a concrete nested application supplied by an external caller uses shared selection
and failure/effect owners; failures are hard before outer filtering. Genuinely
dependent applications retain their environments and remain pending. Existing
immediate-substitution permissions, selected non-alias body barriers, cycle/depth
budgets and speculative-publication rules remain in force. Budgets do not reset
at pack-element boundaries.

A bare family and an explicit empty application are distinct captured objects.
Qualifier syntax is unselected: no concrete need has been demonstrated under
single-binding resolution, so the draft neither adds it nor relies on it.
Under-specified concrete arguments are diagnosed; already-typed values can provide
needed type information, including a typed empty list.

The draft also states the pack extension to scalar pattern arity, defaulted
fixed-slot behavior, mismatch-versus-selected-body-forwarding failures, Text versus
StringValue terminology, and exact empty-application/ellipsis grammar cases.

Intent admission is separated from baseline behavior. The proposed rule does not
allow an unsupported constraint to be silently counted as proved. Today's adapters
may canonicalize and then apply nominal compatibility, or reject unsupported
constant-type shapes; no blanket current unsupported-intent diagnostic or arbitrary
intent-predicate evaluator is claimed. New predicate evaluation remains an open
extension, not a hidden part of this clarification.

The operator explicitly approved incorporating classification by resolution and
leaving qualifier syntax open. The amendment was reviewed as a new post-exploratory
acceptance object, not remediation of an earlier NO-GO. A replacement peer-blind
Consistency/Safety pair each returned separate GO verdicts for variadics and
elaboration. One nonblocking baseline-attribution issue was corrected afterward.
The original reports are preserved. No remediation rounds were used.

These are exploratory-contract verdicts, not implementation-ready approval.
Structural pack ordering and the drafts' other listed policy choices still need
resolution. No compiler implementation success is claimed.
