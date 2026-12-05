"""requirements/quality_r6: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)

class QualityR6(Requirement):
    """
    **R6. External contracts.**
    - The resolved-graph API classes in `resolved_graph/api.py` (`ResolvedGraph`, `World`,
      `Declaration` and subclasses, `Expression`, `Requirement`, `TargetAttachment`),
      implemented by an adapter over the Rust results.
    - `resolve_garns`, `from_documents`, the validator, the analyzer, and the report
      schema `garns.frontend.v1`.
    - The Python entry points keep their names and call shapes, including a
      `Resolver(documents).run()` facade, so the harness records the Rust resolver without
      changes.
    - The expression syntax the backends walk (the PostgreSQL probe uses `boolean_chain`,
      `reference_spine` and `ExpressionVisitor`).
    - Diagnostic codes, messages, positions and order.
    """
    source_id = 'R6'
    status = 'operator-approved requirement, subject to named amendments'
    acceptance_status = 'not inferred from capture'
    cites = Cites[ResolverPlan]

