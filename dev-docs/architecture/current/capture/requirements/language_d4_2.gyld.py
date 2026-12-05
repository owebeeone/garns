"""requirements/language_d4: scoped records; follow typed links for supporting context."""
from garns_state_types import SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_requirements_language_d4 import (
    LanguageD4,
)
from garns_state_sources_OperatorDecisions import (
    OperatorDecisions,
)
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class LanguageD4Part2(SourcePassage):
    """
    | `[T, Label, Rest...]` vs `[T, Rest...]` | `[A, "x"]` | `[T, Label, Rest...]` |
    | `[Tuple[A...], Tuple[B...]]` vs `[Tuple[A...], Tuple[Integer, B...]]` | `[Tuple[Text], 
    Tuple[Integer]]` | `[Tuple[A...], Tuple[Integer, B...]]` |
    | `[Tuple[Integer, A...], Tuple[B...]]` vs `[Tuple[A...], Tuple[Integer, B...]]` | 
    `[Tuple[Integer], Tuple[Integer]]` | ambiguous (neither subsumes) |
    
    In the last two rows, `F` is `module F[module X, module Y]` and `Tuple` is
    `module Tuple[...Items]`. Subsumption applies sequence by sequence: G subsumes S only
    if it does so in every sequence. The module-formal correction is operator decision
    D-27, 1 November 2026; the type-formal domain is unchanged.
    
    Non-deduced contexts: value-expression positions in patterns keep the existing
    `deferred` replay. A value expression *inside* a sequence's fixed prefix is replayed
    by the same mechanism, once per position. **Operator amendment D-15, 1 November
    2026:** registration duplicates require alpha-identical patterns/signatures and
    identical normalized guards. Equivalent but non-identical family signatures tie
    at selection under H2 when both candidates are viable; mutual subsumption alone
    does not make them registration duplicates. Different guards remain permitted.
    Typed value formals retain their consuming type in the registration key.
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[LanguageD4]
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

