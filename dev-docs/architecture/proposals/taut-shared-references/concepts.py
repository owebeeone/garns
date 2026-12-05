"""Local proposal vocabulary; no shared Gyld kernel change."""
from gyld import Component, Relation, OneOrMore, role
class Subject(Component):
    """A source-qualified draft specification subject."""
class Specification(Subject):
    """Draft contract, not implementation approval."""
class InSpec(Relation):
    targets = role(Specification, cardinality=OneOrMore)
