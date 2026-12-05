"""Current-state subject kinds. Authored vocabulary, not runtime implementations."""
from gyld import Component

class StateSubject(Component):
    """Common captured subject; membership never establishes truth or conformance."""

class Artifact(StateSubject):
    """A provenance source with identity and limits, not its endorsement."""

class Outcome(StateSubject):
    """Desired consumer result, distinct from work and observed completion."""

class Requirement(StateSubject):
    """Source-qualified contextual obligation, not a satisfaction flag."""

class Contract(StateSubject):
    """Responsibility, inputs, outputs, preconditions and outcome obligations."""

class Decision(StateSubject):
    """An attributed adopted choice; its scope and supersession remain explicit."""

class Alternative(StateSubject):
    """An offered answer, not a selected design merely because it is recorded."""

class Ruling(StateSubject):
    """An authority's explicit disposition, distinct from a review recommendation."""

class Observation(StateSubject):
    """What was inspected or reported, with method, source identity and exclusions."""

class Evidence(StateSubject):
    """Scoped support or counterevidence; unknown is distinct from pass or failure."""

class Finding(StateSubject):
    """A defect, limitation or risk with impact and qualified supporting evidence."""

class Question(StateSubject):
    """An unresolved decision or investigation; not automatically a work blocker."""

class WorkPackage(StateSubject):
    """Bounded work responsibility; recording proposed work does not authorise it."""

class Claim(StateSubject):
    """Claim: qualified captured information, not automatic conformance."""

class Invariant(StateSubject):
    """A property that must hold within an identified contract and context."""

class Boundary(StateSubject):
    """Authorised effects and exclusions; discovery does not expand this scope."""

class RetrospectiveRequirement(StateSubject):
    """RetrospectiveRequirement: qualified captured information, not automatic conformance."""

class SourcePassage(StateSubject):
    """A linked continuation of a source passage, not an independently adopted rule."""

class Assumption(StateSubject):
    """A premise whose uncertainty and conditions must remain inspectable."""

class Deliverable(StateSubject):
    """Consumer-facing product with content, representation and acceptance meaning."""

class CheckSpecification(StateSubject):
    """A scoped check contract; declaring or linking it does not execute it."""

class Scenario(StateSubject):
    """A required or illustrative source-to-consumer path, not a passing result."""

