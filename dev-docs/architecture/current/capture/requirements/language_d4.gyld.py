"""requirements/language_d4: scoped records; follow typed links for supporting context."""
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

class LanguageD4(Requirement):
    """
    Full source-qualified text is retained in the linked LanguageD4Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_id = 'D4'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

class LanguageD4Part1(SourcePassage):
    """
    ### D4. Deduction and ordering for pack patterns (draft decision 4)
    
    Representation decision, which keeps every existing positional consumer correct:
    
    - A pattern/term has **one child per primary formal**, as today. The pack formal's
      child is a **sequence term** `('sequence', fixed_children, tail)`, where `tail`
      is either `None` or one pack variable.
    - `Ref.args` likewise keeps one entry per primary formal; the pack formal's entry is
      a pack binding (D6). The existing `zip(primary.formals, ref.args)` in
      `resolved_graph/adapter.py` and both routes' `zip(candidate.patterns, patterns)` stay valid.
    
    Matching a sequence pattern `(p1..pk, tail)` against a concrete sequence `(a1..an)`:
    
    - With no tail: `n == k` and each `pi` matches `ai` under existing first-order matching.
    - With a tail: `n >= k`, each of the first `k` matches, and the tail binds `(ak+1..an)`,
      possibly empty.
    - Kind domains (`kind_domain`/`accepts_kind`) apply per fixed position. A pack
      variable's domain is every category.
    - If the same pack variable occurs twice in one candidate's pattern, both
      occurrences must bind equal sequences: the same length and pairwise-equal identity.
      This extends the existing repeated-capture equality.
    - Sequence terms may appear at any nesting depth, e.g. `F[Box[Head, Tail...]]`.
      The rule is the same at every level.
    - A candidate may contain several pack variables, each the tail of a different
      sequence term, e.g. `F[Tuple[A...], Tuple[B...]]`. Each sequence is matched on its
      own, so its pack's binding never depends on another sequence's length. Every
      pack formal in the specialization header must occur as such a tail. Otherwise it
      is unused and reuses the existing unused-capture error.
    - Two tails in one sequence (`F[A..., B...]`) or a tail that is not last
      (`Tuple[A..., Integer]`) is `E_PACK_PATTERN`: the split point is not deducible.
    - On a failed match, captures are discarded; existing rollback owns this.
    
    Subsumption (G is at least as general as S), used by the existing `most_specific`:
    
    - G has no tail: S must have no tail, the same length, and pairwise unify.
    - G has a tail with prefix `k`: S's fixed prefix length is `>= k`, the first `k`
      unify, and G's tail binds S's remaining fixed children plus S's tail (if any).
    - G has no tail and S has one: G does not subsume S.
    
    Ordering is the existing rule over this relation: a unique undominated candidate
    wins, otherwise `E_SPECIALIZATION_AMBIGUOUS`. There is no counting of fixed
    parameters, no declaration-order preference and no condition-strength ranking.
    Worked outcomes (each one becomes a test):
    
    | Candidates | Actual | Result |
    |---|---|---|
    | `[T, Rest...]` vs `[T, U]` | `[A, B]` | `[T, U]` (strictly more specific) |
    | `[T, Rest...]` vs `[Integer, Rest...]` | `[Integer, B]` | `[Integer, Rest...]` |
    | `[Integer, Rest...]` vs `[T, U]` | `[Integer, Text]` | ambiguous (neither subsumes) |
    | `[]` vs `[T, Rest...]` | `[]` | `[]` (the other does not match) |
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[LanguageD4]
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

