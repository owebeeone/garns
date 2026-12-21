"""Owner disposition following recursiveunionsverdict.gyld.py."""
from gyld import Component, model, use


class Decision(Component):
    source = 'Owner voice discussion on 22 December 2026 following review of recursiveunions.gyld.py Classification.limits. Owner explicitly classified type J = optional[J] as an error.'
    rule = 'Reject direct optional self recursion. Absence terminates one case but presence checks the same value against J again. Optional alone provides no descent into a smaller value. This resolves the direct optional example left open in the reviewed draft and verdict.'
    evidence = 'Historical Python accepted the example. Native library checking reported E_ALIAS_CYCLE in the design probes. Treat rejection of this example as an approved correction. Preserve ordinary optional types. A separate list or object value descent still counts on its own merits.'
    boundary = 'This record captures the optional ruling only. No compiler changes, extension to other constructors, generic convergence decision or phase exit.'


@model
class OptionalCycle(Component):
    decision = use(Decision)
