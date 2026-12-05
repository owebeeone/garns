"""requirements/language_h2: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement, SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class LanguageH2(Requirement):
    """
    Full source-qualified text is retained in the linked LanguageH2Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_id = 'H2'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

class LanguageH2Part1(SourcePassage):
    """
    ### H2. Family formals and variadic families (found in `specialization.match_family`)
    
    `match_family` compares parameter counts, so it has no answer once one side has a pack.
    Probing the current compiler also found four existing holes that this rule closes:
    
    - nested family formals (`module M[module G[type T]]`) are never compared;
    - a specialization pattern variable's family signature is never checked;
    - the candidate route compares kinds only, ignores defaults, and cannot apply a
      family parameter at all ("not yet supported");
    - when a family formal declares a default, the *supplied* family's default value is
      used, and the formal's value is ignored.
    
    Operator decision (31 October 2026): **relaxed family matching**, in the spirit of C++
    P0522. It is defined by one relation, used everywhere a family is checked against a
    family signature.
    
    **The relation.** Family A *satisfies* signature S when every argument list a body can
    write against S, completed with S's defaults, is an argument list A accepts. With
    S = `s1..sn [, ...P]` and A = `a1..am [, ...Q]`, A satisfies S exactly when all of
    these hold:
    
    1. **Length.**
       - If S has a pack, A has a pack, and A's pack starts at or before S's (`m <= n`).
       - If S has no pack, A has a pack or `m >= n`.
       - A's fixed parameters past position `n` all have defaults.
    2. **Kinds.** For each `i <= n`, A's slot at `i` (`ai`, or `Q` once `i > m`) accepts
       `si`'s kind under `accepts_kind`. A pack slot accepts every kind. S's pack
       elements map only to A's pack.
    3. **Constraints.** A's slot is unconstrained or token-identical to `si`'s
       constraint. This is today's conservative proof, kept unchanged. Pack slots are
       unconstrained (D7).
    4. **Nested families.** When `si` and A's slot are both family formals, the check
       recurses with the direction reversed: S's nested signature (as the supplied side)
       must satisfy A's nested signature (as the formal). Recursion follows the syntax
       depth of the headers, so it terminates.
    
    A failure of any rule is `E_FAMILY_SIGNATURE`, naming the rule and the position. The
    family-versus-instance check (`E_FAMILY_ARGUMENT_KIND`) is unchanged.
    
    **Completion.** A body's application `M[...]` of a family formal is first completed
    against **the formal's** signature: missing trailing arguments take S's defaults, and
    the length is checked against S (`E_ARITY`). The completed list is then passed to the
    supplied family. So `M[Boolean]` means the same thing whichever family is passed. When
    the list contains an expansion whose length is pending, completion and the length
    check run once the length is concrete; until then the application stays pending (D3).
    
    *Changed existing behavior.* Today the supplied family's default wins. For example,
    with `module C[module M[type T, type U=Text]]` and `Pair[type T, type U=Integer]`,
    `M[Boolean]` currently gives `Pair[Boolean, Integer]`. Under this rule it gives
    `Pair[Boolean, Text]`. Phase 0 scans the corpus and tests for family formals with
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[LanguageH2]
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

