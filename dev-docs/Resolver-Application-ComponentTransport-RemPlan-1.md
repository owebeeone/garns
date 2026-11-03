# Component transport design remediation 1

Object: document-only correction to ComponentTransport-DRAFT at 5db41cd4a709224fefb79160fc23db9a78db9a92. All in-flight implementation remains outside this review. Upstream Taut/compiler, parser/grammar and dependencies remain reference-only; no schema/generated implementation is authorized by this correction alone.

| Finding | Disposition | Closure evidence |
| --- | --- | --- |
| Consistency P2-1 and Safety P2-1 | Correct | Found targets are declarations with explicit continuation_view, selected base facade/component distinctions and fixed root_world access context. Named Base[Text]/Base[Integer] same-creation example specifies terminal and continued identities, plus swapped continuation rejection. |
| Consistency P2-2 and Safety P2-2 | Correct | Exact TypeError/LookupError/code behavior matrix for every first/intermediate outcome. Structural complete name domain and exposed-context closure require one outcome per name; missing/extra/duplicate entries fail import. No arbitrary ambiguity recovery or private-context escalation. |
| Consistency P2-3 | Correct | Semantic edge/lookup identity keys explicitly exclude origin/coordinates/observational data. Equal-key occurrence ordinal counts only identical semantic edges. Blank-line/comment and unrelated-declaration acceptance tests require unchanged IDs with changed origins. |

Two independent axes converged on two lookup roots; a third distinct identity-policy root was Consistency-only. This is one merged bounded document remediation. No implementation or old-vs-new language behavior is being accepted. The original reviewers must verify their counterexamples on the revised exact document before schema work begins.


## Coherence refinement before replacement review

The revised document now fixes one facade per view, separates raw authored-definition identity from bound public facades, and makes every immediate owner a DeclarationRecord. Base-body members belong to that exact base facade. Base facades belong to the canonical creation and require an explicit owned-base route; this preserves a single owner when a diamond shares the same bound view. Uncreated definition views have null canonical component rather than fabricated creation.

The cold adapter route also establishes that initial World.find lookup has enclosing lexical fallback while later member lookup does not. The draft therefore adds explicit initial/member modes and ordered captured lexical scope inputs, retains fixed root-world access, and derives required entries from those structural sources. Publicly reached record/resource/field suffix transitions participate in exposed-context closure; richer namespace members cannot disappear into a field-only fast path. Lookup selected-source and explicit alias/binding relations distinguish the reachable candidate from its dereferenced public destination. A pending/unsupported query has a defined unavailable outcome and cannot fabricate selected success.

Validation distinguishes category/ownership/completeness consistency from proving the compiler's semantic outcomes. Checked expressions/types may legitimately reference lexical helpers, builtin declarations and captured actuals outside the component inventory; public membership reachability is not imposed on those private checked references. Coordinate-independent semantic identity also specifies acyclic view/facade key dependencies. No schema fields/tags, generated outputs or source semantic features are implemented by this document refinement.
