"""requirements/quality_r2: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)

class QualityR2(Requirement):
    """
    **R2. Complexity tests.** Each dimension is scaled on its own, the others kept small:
    
    | Dimension | Test sizes |
    |---|---|
    | Instantiation depth (each recursion path) | up to 65,536 |
    | Pack length / number of arguments | 256 and 1,024 |
    | Packs zipped or expanded together (output-driven) | output sizes 100 and 400 |
    | Declarations in a program | 1,024 and 4,096 |
    | Instances and creations in a program | 1,024 and 4,096 |
    | Specializations per family | 64 and 256 |
    | Nested argument terms (`Box[Box[…]]`) | 256 and 1,024 |
    | Files in an import chain | 64 and 256 |
    | Matching specializations for one application | documented exception; expected growth tested |
    
    - **Work counters** are the primary check. In test builds, the resolver counts basic
      operations (lookups, pattern comparisons, interned terms, instances, frames entered).
      For a linear dimension, growing the size 4× may grow the count at most 4.5×.
    - **Wall clock** is a coarse backstop: at most 6× for 4× the size.
    - A documented exception is tested against its expected growth, so a worse regression
      still fails.
    - These tests run in the normal suite.
    """
    source_id = 'R2'
    status = 'operator-approved requirement, subject to named amendments'
    acceptance_status = 'not inferred from capture'
    cites = Cites[ResolverPlan]

