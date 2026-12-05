"""requirements/language_h6: scoped records; follow typed links for supporting context."""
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

class LanguageH6(Requirement):
    """
    ### H6. Compile-time constant list indexing (found in `values/evaluator`)
    
    Operator decision (31 October 2026): **add list indexing to the constant-evaluation
    whitelist.** This closes the item the square-bracket switch left outside the
    whitelist (SquareBracketTemplates-Verdict.md; TEMPLATES.md). Without it, H3 would reject
    `Limits[0]` as runtime even when `Limits` is a known constant.
    
    The rule is language-wide, not pack-only. There is one constant evaluator, shared by
    both routes, and it serves value template arguments, `requires` clauses and guards,
    concept clauses and pack elements. `xs[i]` is a compile-time constant in all of them
    or in none. A pack-only rule would accept `Tuple[Limits[0]]` but reject
    `F[Limits[0]]` for `module F[value N: Integer]`.
    
    **Evaluation.** In a constant context, a bracket step is decided by its receiver,
    left to right, as in H3:
    
    - template family: application, as today;
    - a receiver that evaluates to a constant list: indexing;
    - a known string receiver: `E_CONSTANT_OPERAND_TYPE` (D-18, 1 November 2026);
    - other receivers: the appropriate existing outcome, with pending only where
      unknown information is needed to determine it (D-17).
    
    **Rules.**
    1. **Lists only.** The receiver must be a `list` constant. Strings are not indexable
       (there is no character type); they report `E_CONSTANT_OPERAND_TYPE` (D-18).
       Catalogues have no compile-time constant form.
    2. **Index type.** The index must be a compile-time Integer constant. Any other type is
       `E_INDEX_TYPE`, the code runtime list indexing already uses.
    3. **Range.** 0-based. A negative or out-of-range index is `E_CONSTANT_INVALID_VALUE`,
       with no counting from the end. This matches `Args...[I]` (D5).
    4. **Exactly one index.** `xs[]` is `E_INDEX_EMPTY` (D1) and `xs[0, 1]` is `E_ARITY`,
       in constant and runtime contexts. Empty indexing is new syntax; the old
       runtime arity check is not an existing-program compatibility exception (D-18).
    5. **Result.** The selected element, with the list's element type, checked against
       any expected type as usual. Chained indexing (`m[0][1]`) works.
    6. **Dependence.** Report a failure already determined by known operands now,
       classifying hard versus soft by its decisive evidence and boundary. Otherwise,
       when an unknown list or index is needed, retain a pending result and recheck
       after binding (D-17, 1 November 2026). Dependence comes only from the operand
       properties that decide the result; `expression_dependence` visits bracket arguments.
    7. **Failure boundary.** The existing rule applies: an index failure caused by a
       substituted argument during immediate substitution rejects that candidate
       (`can_reject`). Otherwise it is a hard error.
    8. **Identity.** The result is an ordinary constant, so `F[Limits[0]]` and `F[10]` are
       the same instance. There is no new identity kind.
    9. **Runtime agreement.** Compile-time and runtime list indexing must agree on 0-based
       positions and on rejecting negative indexes. Phase 0 confirms the runtime rule in
       the backends. Any disagreement is a blocking finding before Gate A, not something
       to work around.
    
    *Changed existing behavior.* Programs that index a constant list in a constant context
    currently fail with `E_CONSTANT_UNSUPPORTED` ("nested application needs binder
    resolution") or `E_CONSTANT_RUNTIME`. Under H6 they are accepted. No accepted program
    changes meaning. TEMPLATES.md's whitelist paragraph is updated (Phase 8).
    """
    source_id = 'H6'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

