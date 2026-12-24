"""Phase 6 | Focused redesign following gapverdict.gyld.py."""
from gyld import Component, model, use


class Receiver(Component):
    scope = """Owner authorized focused ownership validation following Gaps-ReviewCode-4.md P2-7 and Gaps-ReviewState-4.md P2-10. Native qualified query publication, import, synthetic tests and review records only. No application, grammar, Python, SQL, dependency or wire schema changes."""
    decision = """Two imported creations can share a path prefix. Even declaration origin and bindings coincide when both create the same imported module. For package and alias paths, retain the resolved receiver on the final member label as well as the head. Check the two provider references and two member references independently. Require agreement on the component path, source enclosure and generic bindings. Keep inventory lookup for direct selections."""
    limits = """Graphs published without the receiver reference on this path require republication. The consistency checks detect independent edge redirection. They cannot authenticate a coordinated rewrite of all matching evidence for otherwise indistinguishable instances. See selected_ownership.rs for repeated names, identical origins, generic bindings and inheritance. Prior findings outside this scope remain tracked in gapverdict.gyld.py."""


@model
class QualifiedOwnership(Component):
    receiver = use(Receiver)
