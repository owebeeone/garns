"""Explicit relation contracts; traversal semantics are not universally transitive."""
from gyld import Relation, OneOrMore, role
from garns_state_types import (StateSubject, Artifact, Requirement, Outcome, Question,
                               WorkPackage, Deliverable, CheckSpecification, Scenario)

class Cites(Relation):
    """Provenance, not acceptance or conformance."""
    targets = role(Artifact, cardinality=OneOrMore)

class Supports(Relation):
    """Evidence or obligation relevant to this claim; scope remains explicit."""
    targets = role(StateSubject, cardinality=OneOrMore)

class Contradicts(Relation):
    """Observed state does not satisfy this target; not a new requirement."""
    targets = role(Requirement, cardinality=OneOrMore)

class Affects(Relation):
    """Relevant impact; not automatically transitive."""
    targets = role(StateSubject, cardinality=OneOrMore)

class Constrains(Relation):
    """An applicable contract or limitation."""
    targets = role(StateSubject, cardinality=OneOrMore)

class Serves(Relation):
    """Intended contribution, not proof of completion."""
    targets = role(Outcome, cardinality=OneOrMore)

class Produces(Relation):
    """A work responsibility; not an achieved output."""
    targets = role(Deliverable, cardinality=OneOrMore)

class RequiresDecision(Relation):
    """Actual prerequisite decision before dependent work."""
    targets = role(Question, cardinality=OneOrMore)

class DependsOn(Relation):
    """Recorded necessary work prerequisite; not an exhaustive schedule."""
    targets = role(WorkPackage, cardinality=OneOrMore)

class Addresses(Relation):
    """Finding or observation this proposed work addresses."""
    targets = role(StateSubject, cardinality=OneOrMore)

class Answers(Relation):
    """An offered answer, not a selection or ruling."""
    targets = role(Question, cardinality=OneOrMore)

class PartOf(Relation):
    """Continuation of one source passage split for bounded retrieval."""
    targets = role(StateSubject, cardinality=OneOrMore)

class MustMeet(Relation):
    """Applicable obligations; this edge does not establish satisfaction."""
    targets = role(Requirement, cardinality=OneOrMore)

class RequiresDefinition(Relation):
    """Material unanswered product questions; distinct from implementation work."""
    targets = role(Question, cardinality=OneOrMore)

class RequiredCheck(Relation):
    """Acceptance checks required for this product or work, not passing evidence."""
    targets = role(CheckSpecification, cardinality=OneOrMore)

class Assesses(Relation):
    """Exact subject assessed; evidence scope may cover only part of that subject."""
    targets = role(StateSubject, cardinality=OneOrMore)

class HasScenario(Relation):
    """Concrete required/illustrative paths; presence is not execution evidence."""
    targets = role(Scenario, cardinality=OneOrMore)

