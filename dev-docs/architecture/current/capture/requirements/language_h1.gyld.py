"""requirements/language_h1: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class LanguageH1(Requirement):
    """
    ### H1. Consumption never re-forms (found in `templates.formal_argument`)
    
    The scalar route forms an actual from syntax for its formal. For a `module` formal it
    **implicitly applies** an unapplied family whose formals all have defaults. Pack
    elements are already formed (amendment), so consumption must not call
    `formal_argument`. That gives one intentional divergence from scalar binding, stated
    in TEMPLATES.md:
    
    - An unapplied family captured in a pack, consumed by a `module M` formal, is a kind
      mismatch: nonviable in deduction, hard at a concrete forwarding use or behind
      a reached non-alias body barrier. A selected body's member alias is transparent
      to evidence and can reject an enclosing probe when the mismatch is genuinely
      dependent; the selected inner family is never retried (D-25, 1 November 2026). The spelling that works is `F[]`. A scalar `module M` actual written
      as bare `F` keeps its existing auto-apply behavior.
    
    Operator decision (31 October 2026): **keep this divergence.**
    - Scalar auto-apply is unchanged, so existing sources need no migration.
    - Packs never auto-apply. Removing auto-apply everywhere, and applying it at capture,
      were both considered and rejected.
    - Diagnostic: when the mismatch is hard, the `E_ARGUMENT_KIND` message names the
      family and suggests `F[]`, with a note at the element's capture site. D-23
      (1 November 2026) gives scalar and captured arguments the same final
      first-provenance anchor and forwarding/formal/declaration notes; Phase 6 owns
      complete presentation, and temporary Phase 3 bracket positions remain explicit
      limitations rather than permanent pack-specific anchors.
    - Required tests (section 5.6):
      - the same family passed directly (`Uses[Store]`, auto-applied) and through a
        forwarding pack (error suggesting `Store[]`);
      - `Store[]` passed through the pack, which succeeds;
      - a deduction candidate consuming `Store` with `module M` (nonviable) next to one
        consuming it with a family formal (selected).
    """
    source_id = 'H1'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

