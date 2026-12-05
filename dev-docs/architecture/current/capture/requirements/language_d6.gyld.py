"""requirements/language_d6: scoped records; follow typed links for supporting context."""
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

class LanguageD6(Requirement):
    """
    ### D6. Representation of known, dependent and unknown-length packs (draft decision 6)
    
    Promoted (`Ref`) route:
    
    - A concrete pack binding is an immutable `Ref` whose symbol kind is `'pack'` and whose
      `args` are the element Refs, in order. Each element keeps its own provenance,
      `substituted` set and identity. `substituted` of the pack is the union.
    - A pack of known length with dependent elements is still a `'pack'` Ref; its
      elements are dependent Refs.
    - A pack of **unknown length** (the formal of an unapplied template, or an expansion
      of one) is a `'dependent'` Ref flagged `'pack'`. Any application receiving it is
      deferred through the existing `_dependent_application` path. It is never
      treated as length zero.
    - Arity with an unknown-length expansion: if the explicit fixed actuals alone already
      exceed a non-variadic receiver's formal count, the error does not depend on the
      pack, so it is a hard `E_ARITY` at declaration. Otherwise the application is pending.
    
    Candidate (creation) route: add `PackValue(elements: tuple[Argument, ...])` and
    `DependentPack(formal_id)` argument values. `argument_kind` returns `'pack'` /
    `'dependent'`. Argument `key`s: `('pack', tuple(element keys))`.
    
    Canonical identity in both routes: `('pack', (element identity, ...))`. An empty pack is
    `('pack', ())`, which differs from an omitted/unbound formal. Per-use origin is not
    part of identity (existing rule).
    
    Graph API (`garns/resolved_graph`): pending packs never reach the graph, because the
    graph exposes selected worlds and open templates have no bindings. Concrete packs are
    exposed as:
    
    - `Declaration.bindings`: the pack formal pairs with a `Pack` view.
    - `Declaration.arguments`: still one entry per primary formal; the pack formal's entry
      is the `Pack` view.
    - `Pack` view: `kind == "pack"`, `elements` (a tuple of declaration views, each with its
      own `constant_value`), and `length`. No repeated formals are invented, and nothing is
      truncated.
    - This is an additive public API change and is documented in TEMPLATES.md and
      ResolvedGraphAPI.md. No wire format exists, so none is frozen.
    """
    source_id = 'D6'
    authority_note = 'language rules retained; replace both-routes/Python implementation wording per ResolverPlan and D-31; H4 uses R4'
    cites = Cites[VariadicRules, ResolverPlan, OperatorDecisions]

