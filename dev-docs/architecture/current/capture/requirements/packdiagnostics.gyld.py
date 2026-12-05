"""requirements/packdiagnostics: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_VariadicRules import (
    VariadicRules,
)

class PackDiagnostics(Requirement):
    """
    ## 3. Pack-specific diagnostics
    
    New codes, each positioned at the offending token or element, with notes for the formal
    and the element's origin: `E_PACK_POSITION`, `E_PACK_MULTIPLE`,
    `E_PACK_PUBLIC`, `E_PACK_UNEXPANDED`, `E_EXPANSION_NOT_PACK`, `E_PACK_NESTED_EXPANSION`,
    `E_PACK_EXPANSION_CONTEXT`, `E_PACK_PATTERN`, `E_PACK_LENGTH_MISMATCH`,
    `E_PACK_ELEMENT_RUNTIME`, `E_PACK_ELEMENT_UNTYPED`, `E_PACK_INDEX`, and
    `E_INDEX_EMPTY` (empty brackets on an indexable value, D1). Misplaced `...` and a spaced
    `... [` are parse errors with the existing positioned syntax diagnostics.
    
    Reused unchanged: `E_ARITY`, `E_ARGUMENT_KIND`, `E_CONSTRAINT`, `E_CONSTANT_*`
    (including `E_CONSTANT_INVALID_VALUE` for an out-of-range constant index, H6),
    `E_INDEX_TYPE` (non-Integer constant index, H6),
    `E_FAMILY_SIGNATURE`, `E_NO_SPECIALIZATION` (with retained rejection evidence),
    `E_SPECIALIZATION_AMBIGUOUS`, `E_TEMPLATE_REQUIREMENT`, the alias/concept cycle and
    budget diagnostics. For existing programs, the Rust resolver produces the same codes and positions as
    the Python reference (Rust plan R3).
    """
    status = 'controlling language/acceptance source passage; no execution inferred'
    cites = Cites[VariadicRules]

