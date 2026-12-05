# Argument-classification amendment verdict

Status: **amended exploratory contracts accepted** at member
`759e3bb747c3aaa59df5329704b980420d9a2460` / workspace
`ce461c48ccd9d858edfc71eb7bd0dc4ccfcbb41b` after the independent reports
VariadicsElaboration-ClassificationReviewConsistency.md and
VariadicsElaboration-ClassificationReviewSafety.md returned separate GO verdicts
for both documents. Not an implementation-ready specification or syntax freeze.

| Document | Consistency | Safety | Disposition |
|---|---|---|---|
| Variadic templates | GO, one P3 | GO | Accept classification amendment within exploratory scope |
| Elaboration | GO | GO | Accept matching dependency/staging amendment |

Both verified all comment dispositions, no reinterpretation, lexical binding,
family/application identity, nested formation failure ownership, pending state,
defaults, sequence-pattern arity and the elaboration seam. Exact reviewed draft
blobs are in their verbatim reports. No blocking findings. This is the initial
review of a new post-acceptance amendment with two replacement reviewers; zero
remediation rounds used. Original exploratory reports are retained unchanged.

## Nonblocking maintenance: Consistency P3-1

The reviewed intent paragraph overstated the current unsupported-intent diagnostic.
Corrected after review without changing classification, qualifier policy or code:

- Promoted formal_argument in templates.py resolves a value constraint through
  constant_values.value_type_identity. That helper calls templates.canonical,
  which can unwrap an intent to its underlying scalar. After formation,
  templates.apply checks compatible; its intent branch is nominal and a mismatch
  may report E_CONSTRAINT. Thus low-level unsupported-type handling is not the
  whole promoted admission path.
- Candidate creation_binding.constant_parameter_type resolves the constraint,
  passes a TypeValue description to values.types.constant_type_identity, and
  reports unsupported shapes/constructors through its diagnostic owner.
  creation_binding.check_kind separately checks the constant's kind. These are
  static traces, not an executed intent cross-route probe or a global parity claim.
- The draft now labels fail-closed checks for future pack consumption as proposed
  implementation obligations, not an existing blanket diagnostic guarantee.
  Arbitrary intent-predicate evaluation remains open.

The post-review text correction is tracked as nonblocking maintenance, not a
claim that reviewers executed a new compiler implementation. No production code
was edited or repaired under this review.

## Next action and retained limits

A sendable clarification is in VariadicsElaboration-ClassificationResponse.md.
Resolve remaining ordering, advanced-expansion, pending-pack API and composition
policy questions before implementation planning. Optional qualifiers remain
unselected; neither ordinary lowering nor fixed schemas depend on this feature.
Both initial and amendment GO results must retain their exploratory qualification.
