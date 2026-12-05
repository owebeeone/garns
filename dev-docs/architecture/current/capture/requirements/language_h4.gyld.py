"""requirements/language_h4: scoped records; follow typed links for supporting context."""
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

class LanguageH4(Requirement):
    """
    ### H4. Recursion depth (RustResolver-ImplementationPlan-DRAFT.md, R4)
    
    Variadic templates loop by recursion, so instantiation depth equals pack length.
    Probing the Python resolver showed depth limits (12 and 32), crashes, quadratic cost
    and two correctness errors (findings in ResolverDepthAndPerformance-Plan-DRAFT.md
    section 1). Operator decision (31 October 2026): the resolver is redeveloped in Rust,
    with variadic from the first commit. Depth is governed by that plan's R4:
    - one `--max-template-depth N` setting (default 2\\*\\*16 = 65,536, operator decision of
      30 October 2026) replacing every existing limit;
    - resolution on a thread sized from the limit, with a depth counter that reports the
      budget diagnostic before the stack can run out;
    - cycle detection by instance identity.
    
    Cost is governed by its R1 (no quadratic algorithms) and R2 (complexity tests).
    
    Variadic-specific requirements within that design:
    - **Budget sharing.** One depth budget is shared across capture, alias expansion and
      nested applications, and is never reset per element (amendment).
    - **Flat packs.** Capture is iterative over elements. A flat pack of 65,536 elements is
      captured and forwarded without recursing per element.
    - **Pack-driven depth tests.** Peeling recursion (`Pairs`, `FieldsFrom`) at 2, 40,
      1,000 and 65,536 levels, meeting R2's linearity check.
    """
    source_id = 'H4'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

