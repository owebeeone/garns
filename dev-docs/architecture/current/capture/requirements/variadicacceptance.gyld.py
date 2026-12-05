"""requirements/variadicacceptance: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement, SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class VariadicAcceptance(Requirement):
    """
    Full source-qualified text is retained in the linked VariadicAcceptancePart records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    status = 'controlling language/acceptance source passage; no execution inferred'
    cites = Cites[VariadicRules]

class VariadicAcceptancePart1(SourcePassage):
    """
    ## 5. Acceptance evidence
    
    Every case in the draft's "Minimum acceptance examples" and "Amendment-specific
    closure cases" lists is required. The cases below are added by this plan's closing
    rules. Each must run in **both routes** wherever the route supports the construct,
    with matching diagnostics.
    
    ### 5.1 Grammar
    
    - Accepted forms:
      - `F[]`;
      - `[...Args]` headers;
      - `Args...`, `... Args`, `Args ...`, `Args...]`;
      - `Args...[0]` in an argument list and in an `evaluate(...)` expression;
      - `Box[Args]...[0]`;
      - `C[N > 0]` inside an expansion pattern, and `A | Args...`.
    - Unaffected forms: `M.enabled` next to `Args...`, and `.*` imports.
    - `Typed[[]]` and nested list literals `[[1, 2]]` still parse as before.
    - Parse errors: `Args... [0]` (spaced), and `...` in a call, list literal or record
      body.
    - Parse-time and semantic outcomes: a pack not last and two packs fail exactly as
      D1–D3 state.
    - Strict conflict-free grammar; byte-identical Python/native CST.
    
    ### 5.2 Expansion
    
    - Direct, elementwise and zipped expansion with empty, one-element and many-element
      packs.
    - Concatenation `A..., Integer, B...`.
    - Length mismatch: concrete → hard; pending → pending, then rechecked.
    - Every error from D3's restriction list.
    - Receiver dispatch of a bracket containing `...`:
      - family receiver → accepted;
      - indexable value (`xs[Args...]`) → `E_PACK_EXPANSION_CONTEXT`;
      - pending receiver → pending, then rechecked after binding.
    - `F[]`: on a family, a defaulted, a required (`E_ARITY`) and a variadic family; on an
      indexable value, `E_INDEX_EMPTY`; with a pending receiver, pending.
    - `F` and `F[]` keep distinct identities.
    
    ### 5.3 Ordering
    
    - The seven D4 table rows.
    - Nested sequence patterns `F[Box[H, T...]]`.
    - Several specialization packs: `specialize[...A, ...B] module F[Tuple[A...], Tuple[B...]]`
      with empty, one-element and many-element bindings for each, independently. Also
      the same pack variable in two sequences (equality), a declared pack that occurs in
      no sequence (unused-capture error), and `F[A..., B...]` / `Tuple[A..., Integer]` in a
      pattern (`E_PACK_PATTERN`).
    - Repeated pack-variable equality.
    - Duplicate-pattern registration via sequence subsumption.
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[VariadicAcceptance]
    cites = Cites[VariadicRules]

