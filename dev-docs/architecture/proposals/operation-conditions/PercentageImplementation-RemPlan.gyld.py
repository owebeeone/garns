"""First review corrections to percentage constants and committed reads."""
from gyld import Component, model


@model
class PercentageRepair(Component):
    scope = """The isolated percentage snapshot 9f2aa41344f7b4c4ca522b1dde23540aa9885d4b is based on isolated operator snapshot f339833. Refer to PercentageImplementation-ReviewCode.md and PercentageImplementation-ReviewState.md. Changes remain within the approved compiler and graph tests."""
    constraints = """State P2-1. Check transparent_row before accepting Integer or an intent. A constrained wrapper over the builtin must never authorize a value merely because it has an integer carrier. Test rejected unused constants. State P2-2 and Code P2-1. Normalize parentheses and singleton Boolean layers around validation operands. Exercise both comparison orders, bounds and bad graph mutations."""
    phase = """State P2-3. Check both directions of the section invariant. A phase token requires a structural operation section with its matching effect block. A relabelled section must fail when both expression and syntax are changed. Keep nested effect blocks valid."""
