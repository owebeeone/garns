"""requirements/variadicacceptance: scoped records; follow typed links for supporting context."""
from garns_state_types import SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_requirements_variadicacceptance import (
    VariadicAcceptance,
)
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class VariadicAcceptancePart2(SourcePassage):
    """
    
    ### 5.4 Indexing and builtins
    
    - `pack_length` in a family guard and a local guard.
    - `Args...[I]` and `pack_element[I, Args...]` return the same type, value, family and
      bound-module elements. Cross-form tests compare result identity, diagnostics and
      pending state for every index case.
    - `Box[Args]...[0]`, indexing a zipped multi-pack pattern, and length mismatch before
      indexing.
    - `pack_element[I, Integer, Rest...]` over a concatenation.
    - `Args...[0]...` and `...[0]` on a pattern with no pack: both `E_EXPANSION_NOT_PACK`.
    - Non-Integer index and out-of-range index: explicit (hard) and inside an immediate
      substitution (nonviable).
    - `Args...[0]` is not an unexpanded use.
    - Builtins shadowed by a user declaration, while `...[` keeps working.
    - H6 constant list indexing, in both routes and in every constant context: value
      template argument, `requires` clause, guard, concept clause and pack element.
      Each context covers:
      - first, last and chained (`m[0][1]`) index;
      - negative and out-of-range (`E_CONSTANT_INVALID_VALUE`), Text index (`E_INDEX_TYPE`),
        `xs[]` (`E_INDEX_EMPTY`) and `xs[0, 1]` (`E_ARITY`);
      - each error explicit (hard) and inside immediate substitution (nonviable);
      - pending list and pending index stay pending, then resolve;
      - the element type checked against an expected type (`E_CONSTANT_OPERAND_TYPE` on
        mismatch);
      - a runtime list or catalogue receiver in a pack element stays
        `E_PACK_ELEMENT_RUNTIME`; a string receiver is rejected.
    - `F[Limits[0]]` and `F[10]` are the same instance.
    
    ### 5.5 Representation and graph
    
    - Pending pack never treated as empty; arity hard-versus-pending per D6.
    - Identity: empty versus unbound; repeated elements.
    - `Pack` views from `bindings`/`arguments`; `template_requirements` on variadic
      specializations.
    
    ### 5.6 Consumption
    
    - The H1 family-in-pack-to-module mismatch next to the unchanged scalar auto-apply.
    - Every H2 worked row, in both routes.
    - H2 completion: `M[Boolean]` through `module M[type T, type U=Text]` gives
      `Pair[Boolean, Text]` for `Pair[type T, type U=Integer]`, and gives `Tuple[Boolean, Text]`
      for `Tuple`; also with a pending expansion `M[Xs...]`, where completion waits for the
      length.
    - A body writing beyond the formal's signature (`M[Text, Text]` against
      `module M[type T]`) is `E_ARITY` even when the supplied family would accept it.
    - H2 ordering: `specialize[module N[type T]] X[N]` with `specialize[module N[...Xs]] X[N]`.
      `Box` selects the first, `Tuple` selects the second (more specific), and two
      equivalent signatures are `E_SPECIALIZATION_AMBIGUOUS`.
    - A family-kind pattern variable whose signature the family does not satisfy is not
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[VariadicAcceptance]
    cites = Cites[VariadicRules]

class VariadicAcceptancePart3(SourcePassage):
    """
      viable (retained rejection evidence).
    - A supplied family's failing `requires` clause is still reported at selection.
    - `structural` surface checks with family-kinded requirements use `satisfies`.
    - D8 intent consumption: success, `E_CONSTRAINT` and an unsupported constraint giving a
      hard `E_CONSTANT_UNSUPPORTED`.
    - The D7 `Typed[[]].V` route next to the untyped-empty-list error.
    
    ### 5.7 Limits
    
    The depth setting and its general tests belong to the Rust plan (R4). Variadic adds:
    - pack-peeling recursion (`Pairs`, `FieldsFrom`) at 2, 40, 1,000 and 65,536 levels,
      meeting the Rust plan's R2 linearity check; 65,537 gives the positioned budget
      diagnostic;
    - one budget shared across capture, alias expansion and nested applications, never
      reset per element;
    - a 65,536-element flat pack captured and forwarded without per-element recursion.
    
    ### 5.8 Elaboration seam
    
    A fixture equivalent to Elaboration-DRAFT.md's `FieldsFrom`, using only variadic
    features, without `include` or computed names. A `module First` formal consumes
    `Field["id", Integer]` bound-module elements, `First.Name` and `First.Item` resolve,
    and recursion ends at `[]`. This shows that variadics supplies everything elaboration
    consumes from it.
    
    ### 5.9 Regression
    
    The full database-free suite, plus the template acceptance suite named in TEMPLATES.md,
    are unchanged except for intentionally updated expectations, each listed with its reason.
    """
    part = 3
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[VariadicAcceptance]
    cites = Cites[VariadicRules]

