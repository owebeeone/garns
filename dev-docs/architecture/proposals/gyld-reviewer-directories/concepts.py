"""Proposal-local vocabulary; no shared Gyld vocabulary is adopted here."""
from gyld import Component, Relation, OneOrMore, role
class Subject(Component):
    """Source-qualified proposal information; existence is not approval."""
class Proposal(Subject):
    """Enhancement candidate with an explicit authority boundary."""
class Evidence(Subject):
    """A bounded inspected source or attributed owner direction."""
class Requirement(Subject):
    """Desired outcome and its provenance, not an implementation choice."""
class Option(Subject):
    """A possible implementation route, not an owner decision."""
class Contract(Subject):
    """Proposed interface or invariant, not an implemented guarantee."""
class Acceptance(Subject):
    """Proposed test scenario, not an executed enhancement test."""
class Question(Subject):
    """An unresolved choice and its practical effect."""
class Cites(Relation):
    """Provenance supporting the statement, not adoption."""
    targets = role(Evidence, cardinality=OneOrMore)
class Addresses(Relation):
    """Proposal obligation or subject being addressed; not proof of satisfaction."""
    targets = role(Subject, cardinality=OneOrMore)
