"""requirements/quality_r4: scoped records; follow typed links for supporting context."""
from garns_state_types import Requirement
from garns_state_relations import Cites
from garns_state_sources_ResolverPlan import (
    ResolverPlan,
)

class QualityR4(Requirement):
    """
    **R4. Depth.**
    - One setting, `--max-template-depth N` (default 2\\*\\*16 = 65,536), on
      `python -m garns parse`, `check` and `analyze`, and a `max_template_depth` keyword on
      the Python entry points. It replaces the alias and concept limits (32) and the owned-
      creation limit (12). Each path keeps its diagnostic code, positioned at the recursion
      site, naming the limit and the option. Inheritance, which has no limit code today,
      gets `E_INHERITANCE_LIMIT` (lane amendment, `46c327e`, 31 October 2026; ratified by
      the operator 1 November 2026 (D-8 (1)); evidence: runaway inheritance growth hangs the
      Python reference, RustResolver-Phase0-Log.md sections 2 and 8). Zero, negative or
      non-integer values are usage errors before input is read.
    - Resolution runs on a dedicated thread whose stack is sized from the limit and the
      measured stack cost per level, with margin. A depth counter raises the budget
      diagnostic before the stack can run out.
    - **Sizing rule** (amended 1 November 2026, D-7 (a), G0-6): the reservation is at least
      the limit times the worst-case stack per counted level, plus margin. The worst case
      includes the deepest source-shaped nesting between two counted entries (bounded by the
      parser's `MAX_CST_DEPTH`, 128), and it is measured in debug and in release builds.
      The Gate 0 document (RustResolver-Gate0-Checkpoint.md, decision 3) records the
      measurement and the resulting reservation.
    - **Spawn failure** (amended 1 November 2026, D-7 (a), Gate 0 Safety P3-5): if the sized
      thread cannot start, resolution returns `E_INTERNAL` with a message naming the
      reservation in bytes, the limit and `--max-template-depth`, with no panic and no
      abort. Platform assumption: a 64-bit address space with lazily committed thread
      stacks; an address-space limit below the reservation, strict overcommit or a 32-bit
      target gives that diagnostic. The option keeps no upper bound. The Cargo manifests
      declare `rust-version = "1.96"`, and a test pins the behavior on the toolchain that
      runs it.
    - A stack overflow aborts the process in Rust, so it must be impossible by
      construction. A test drives every recursion path to the limit.
    - Cycle detection uses instance identity: a request already in progress is a cycle.
    """
    source_id = 'R4'
    status = 'operator-approved requirement, subject to named amendments'
    acceptance_status = 'not inferred from capture'
    cites = Cites[ResolverPlan]

