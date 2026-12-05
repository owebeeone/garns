"""requirements/language_d1: scoped records; follow typed links for supporting context."""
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

class LanguageD1(Requirement):
    """
    Full source-qualified text is retained in the linked LanguageD1Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_id = 'D1'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

class LanguageD1Part1(SourcePassage):
    """
    ### D1. Syntax (draft decision 1)
    
    Grammar changes to `garns/grammar.lark` (one strict LALR grammar shared by Python Lark and
    the native parser via `table.json`):
    
    Baseline: the accepted square-bracket switch (lane merge `16d477f`). Headers and
    applications use `[...]`. Indexing and application share the `bracket_arguments`
    postfix, and receiver resolution decides which applies (TEMPLATES.md,
    LALR-CST-Contract.md). Changes against that grammar:
    
    ```lark
    ELLIPSIS: "..."
    PACK_INDEX_OPEN: "...["
    template_parameter: [KW_PUBLIC] parameter_kind name [":" type_expr] ["=" expr]
                      | [KW_PUBLIC] KW_MODULE name _module_parameter_tail
                      | [KW_PUBLIC] ELLIPSIS name                    -> pack_parameter
    bracket_arguments: "[" [template_argument ("," template_argument)*] "]"
    ?template_argument: type_expr
                      | type_expr ELLIPSIS                           -> pack_expansion
    postfix_part: "." name | bracket_arguments | PACK_INDEX_OPEN expr "]" -> pack_index
                | "(" [argument ("," argument)*] ")" | KW_WITHOUT "{" name_list "}"
    ```
    
    - **Pack formal** `...Name`, last in a `[...]` header: `module Pairs[...Args];`.
    - **Expansion** `Pattern...`, only as a complete element of `bracket_arguments`.
      Elsewhere `...` is a parse error: call arguments, list literals, record bodies,
      expressions. The pattern is the whole argument, so `A | Args...` expands the union
      pattern `A | Args`.
    - **Pack indexing** `Pattern...[I]` is a postfix step, so it works both in argument
      lists and in expressions (`evaluate(Args...[0] == 1)`).
      - `...[` is one terminal. The lexer's longest match picks it over `...` whenever `[`
        follows immediately. Expansion (`...` followed by `,` or `]`) and indexing therefore
        never compete in the parser: no shift/reduce conflict and no lexical role trick.
      - Consequence: no whitespace inside `...[`. `Args... [0]` lexes as an expansion
        followed by `[` and is a positioned parse error. Canonical and only spelling:
        `Args...[0]`.
    - **Spacing elsewhere.** Whitespace around `ELLIPSIS` is trivia (`... Args` and
      `Args ...`). The canonical spelling has no space.
    - **Tokens.** Longest match also keeps `Args...` distinct from a member step `.`.
      `.*` (`WILDCARD_SUFFIX`) and `M.enabled` are unaffected. `[...Args]` lexes as `[`
      followed by `...`, never as `...[`.
    - **Empty brackets** `X[]` (the grammar now allows an empty `bracket_arguments`)
      dispatch on the receiver, like every bracket suffix:
      - **Family:** empty application. Defaults fill fixed formals; a required fixed formal
        gives `E_ARITY`; a pack binds empty. Bare `F` remains the unapplied family; `F` and
        `F[]` are never equal.
      - **Indexable value:** `E_INDEX_EMPTY`. Indexing needs an index.
      - **Pending receiver:** pending, rechecked after binding.
      - The list literal `[]` is an atom, not a suffix, so `Typed[[]]` is still the
        application of `Typed` to an empty list.
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[LanguageD1]
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

class LanguageD1Part2(SourcePassage):
    """
    - **`public`** is parsed on pack formals only so the semantic pass can report
      `E_PACK_PUBLIC` with a position (section 7). Packs are not members.
    - **Comparisons** need no grouping inside brackets (`C[N > 0]`), also inside an
      expansion pattern.
    - **Phase 1 grammar checks:** the strict zero-conflict check confirms both the empty
      `bracket_arguments` state and the `pack_index` postfix against the existing
      `list_literal` and index states.
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[LanguageD1]
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

