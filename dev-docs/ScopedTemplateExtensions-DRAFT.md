# Scoped Template Extensions

Status: discussion draft, 29 October 2026. Not implemented or reviewed.
This document records a proposed extension to GARNS specialization semantics.
Examples illustrate proposed syntax. Grammar, resolver and backend code remain
unchanged by this draft.

## Purpose

Allow an application to augment a library's platform or database behavior and
replace selected implementations without editing the library or affecting its
other consumers. A local template view retains an original template family and
its inherited candidates, plus explicitly declared local extensions.

## Explicit selection

An alias selects the inherited view before the enclosing module can extend it:

```garns
module C inherits A {
    public alias A.B as B

    specialize module B<1, 2, 3> {
        // Application-specific implementation.
    }
}
```

The alias creates a local extension view, not a new primary template, component
or storage allocation. Existing aliases without extensions continue to refer
to their original entities. Visibility controls whether descendants or external
consumers may access the selected view.

Inheriting A without a local alias still permits ordinary access to A's B and
its existing specializations. Declaring a new primary B in C instead hides the
inherited name and starts a separate family.

## Downward visibility

C's additions and replacements are visible through C's view and descendants
that inherit or explicitly select that view. They do not modify A or siblings.
Aliases of C.B must preserve its selected view and enclosing template bindings;
they must not collapse it back to the original unextended family.

Bodies defined in A keep their original lexical bindings. A reference to B
inside an inherited A body does not automatically select C's extensions.
Descendant-dependent late binding is excluded from this feature.

## Specificity first and scope tie breaking

Operator clarification: consider viable local and inherited specializations
together. Apply ordinary specialization specificity first. A closer scope only
breaks a tie between equivalent specialization patterns; it does not outrank a
more-specific inherited candidate.

A matching full specialization in A therefore wins over a matching partial
specialization in C. If C and A provide equivalent viable partial patterns,
C's candidate wins. The same rule lets C replace an equivalent inherited full
specialization. Pattern equivalence ignores formal parameter spelling and uses
the shared matching machinery.

Incomparable patterns do not become equivalent merely because both match one
application. Existing ambiguity rules continue to apply to those patterns.
Scope precedence follows the selected view's ancestry, not declaration order,
inheritance-list order or an arbitrary traversal distance.

Ancestor candidates remain intact. If a local guard rejects its candidate, the
inherited candidate can still participate. Local hard errors remain errors and
do not trigger a retry. Duplicate declarations within one local scope remain
subject to existing duplicate and guarded-candidate rules.

Within one scope there is no scope-based tie breaker. Identical declarations
are rejected as duplicates. Distinct guarded candidates may coexist, but an
application with multiple equally best viable candidates is ambiguous and fails.
A full and a partial specialization may coexist in that same scope: the matching
full specialization wins by specificity. The new rule changes only equivalent
ties between a descendant view and its ancestor, not these same-scope rules.

## Combining branches

Select one branch, an explicit list, or every inherited view of the name:

```garns
alias X.B as B
alias X.B, Y.B as B
alias all B as B
```

These are alternatives, not three declarations to place together. The list and
all forms are new syntax proposals. The all form collects the view exposed by
each direct base, respecting visibility and hiding. It does not excavate hidden
declarations from arbitrary ancestors.

All selected views must originate from the same original B declaration with
identical enclosing bindings. A common ancestor module or matching spelling is
insufficient. Independently declared Bs cannot be merged. For a non-template B,
repeated references to the same bound declaration simply deduplicate; arbitrary
module bodies or record fields are not combined.

For the diamond A -> X/Y -> C:

- Shared candidates with identical bindings count once.
- Each branch's independent additions remain available.
- A more-specific candidate wins regardless of its local or inherited origin.
- For equivalent viable patterns, a descendant candidate wins over the candidate
  in its selected ancestor view.
- Independent sibling replacements for the same pattern conflict. Neither
  inheritance-list order nor traversal order selects a winner.
- C can select one branch or supply its own equivalent or more-specific
  specialization to resolve the application.

Branch aliases with distinct local names can retain both views separately.

## Requirements and selection

Use shared requirement filtering and specialization ordering across the selected
view. After ordinary viability and specificity, resolve equivalent-pattern ties
using descendant-over-ancestor provenance. Node kinds do not get separate
selection algorithms. Family-wide requires all conditions remain mandatory.
Local requirements do not relax the family's contract. Existing hard-error and
substitution-failure boundaries remain in force.

A false local guard makes its candidate ineligible; it does not suppress a viable
inherited candidate. Requirements do not acquire a strength ordering. Once a
candidate is selected, an error in its body is a hard error, not a reason to try
an ancestor implementation. The original primary remains the fallback under
the existing family rules.

## Implementation boundary

Represent a selected view separately from the original declaration family.
Preserve its parent views, enclosing bindings, candidate scope origins and their
provenance. Keep ancestor candidate registries immutable during extension.
Selection and application cache keys must distinguish views and bindings;
consumer-facing graph access must retain the selected implementation and origin.

This draft is independent of the ongoing parser transition. Syntax examples do
not authorize grammar or resolver changes. Implementation planning must inspect
the settled frontend and reuse shared binding, substitution and selection code.

## Minimum acceptance cases

1. Inheriting A preserves access to A.B and its specializations.
2. Declaring a new primary B hides A.B without merging candidates.
3. An explicit alias allows C to add a specialization; A and siblings remain
   unchanged, regardless of resolution order.
4. C's viable local full or partial specialization wins over an equivalent
   inherited candidate, including patterns with renamed formals.
5. Descendants and aliases retain C's view and equivalent-pattern precedence.
6. A shared diamond candidate deduplicates; branch additions survive a merge.
7. Equivalent conflicting sibling candidates remain ambiguous unless C selects
   a branch or supplies a viable equivalent or more-specific specialization.
8. Unrelated families and different enclosing bindings reject merging.
9. A matching inherited full specialization beats a local partial. A strictly
   more-specific inherited partial also beats a broader local partial.
10. A false local guard leaves inherited candidates eligible. Family requirements,
    local duplicates, incomparable-pattern ambiguity and selected-body errors
    retain their rules.
11. Resolution caches do not leak selections between A, C, siblings or bindings.
12. Inherited bodies retain their original lexical resolution.
13. In one scope, identical declarations fail as duplicates and distinct guarded
    candidates that remain equally best fail as ambiguous at the application.
    A full specialization still beats a matching partial in that same scope.

## Details still to settle

- Confirm the illustrative alias-list and alias-all spellings.
- Specify the detailed merge algorithm for parent views with different lineage
  depths, using ancestor provenance rather than numeric depth for equivalent ties.
- Specify which structural merge conflicts must be reported earlier than an
  application-specific sibling ambiguity.

The core decisions are explicit, downward-only extension, specificity-first
selection and descendant precedence for equivalent specialization patterns.
These details refine that behavior.
