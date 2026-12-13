"""Local planning vocabulary. All relations describe this proposal."""
from gyld import Component, Relation, OneOrMore, role

class Record(Component):
    """One subject in the resolver execution proposal."""

class Source(Record):
    """Evidence with a bounded use. A citation grants no authority."""

class Policy(Record):
    """A shared constraint or proposed coordination practice, qualified by origin."""

class Question(Record):
    """An unresolved decision with a consumer, alternatives and a due point."""

class Package(Record):
    """A proposed handoff. The lead owns the named output, subject to phase approval."""

class Gate(Package):
    """An integration checkpoint whose result is still unknown."""

class Cites(Relation):
    targets = role(Source, cardinality=OneOrMore)

class Follows(Relation):
    """Every named predecessor delivers before this package can close."""
    targets = role(Package, cardinality=OneOrMore)

class Applies(Relation):
    targets = role(Policy, cardinality=OneOrMore)

class Raises(Relation):
    """An issue to track. Its due point, not this link, governs when to stop."""
    targets = role(Question, cardinality=OneOrMore)
