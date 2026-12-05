"""requirements/quality_r1: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)

class QualityR1(Requirement):
    """
    **R1. No quadratic algorithms.**
    - No algorithm worse than O(n log n) in program size or instantiation depth, unless it
      is a **documented exception** (reason, bound, and a test of its expected growth).
    - Every search uses hash sets or hash maps. No linear scan of a growing collection:
      no membership test on a list, no walk of the active-instance stack, no scanning a
      log for duplicates.
    - **Interned identities.** Symbols, scopes, instances, argument terms (including packs
      and sequence terms), types and constant values get small integer IDs from interners
      (hash-consing). Equal structure gets the same ID, so equality and hashing are one
      integer comparison. Structural comparison happens once, at interning.
    - Cost may grow with the work the program itself demands (for example, two packs of 10
      expanded into 100 distinct types). The implementation may not add its own factor on
      top: no re-scanning, re-resolving or comparing everything with everything where a
      lookup would do.
    - Known pairwise checks are handled explicitly:
      - duplicate-specialization detection hashes each normalized pattern, so it is linear;
      - ambiguity checking among the candidates that match one application is pairwise by
        nature: a documented exception, bounded by the number of matching candidates.
    """
    source_id = 'R1'
    status = 'operator-approved requirement, subject to named amendments'
    acceptance_status = 'not inferred from capture'
    cites = Cites[ResolverPlan]

