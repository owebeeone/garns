"""Phase 6 | Consumer re-review following consumers.gyld.py."""
from gyld import Component, model, use


class Repair(Component):
    scope = """Consumers-ReviewCode.md, Consumers-ReviewState.md and Consumers-RemPlan.md record three issues on 48960e265d464016e659f09403caab37c548d460. Remain within test and audit scope. Prior checkpoint results apply to unchanged compiler and applications. Preserve the removal hold."""
    evidence = """Restore both typo-message checks and isolate each use-site check by diagnostic code via legacy_resolution. In-memory mutations replaced each typo message with generic text, reassigned the member error to E_NAME and moved the second instantiation link to an unrelated E_MEMBER. Each failed its intended assertion. Strict audit now exits two on unreadable root and nested directories. The four split controls replace the single provenance method. The residual inventory now spans 425 method definitions in the same 32 modules. Do not retire these assertions as part of this checkpoint."""


@model
class ConsumersRepair(Component):
    closure = use(Repair)
