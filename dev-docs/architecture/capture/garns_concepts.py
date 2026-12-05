"""GARNS capture-practice vocabulary. Inert authored declarations, not kernel additions.

Question/alternative/ruling and requirement distinctions adapt the inspected Gyld example
vocabularies, whose sources are pinned in the manifest. Relation annotations are explicit.
"""
from gyld import Component, Relation, OneOrMore, role

class CaptureRecord(Component):
    """Common subject of capture assertions; not a runtime base class."""

class SourceArtifact(CaptureRecord):
    'A referenced source or attributed conversation summary; records pin limits explicitly.'

class Outcome(CaptureRecord):
    'A desired consumer result, not an implementation claim.'

class WorkPackage(CaptureRecord):
    'A bounded authorised deliverable with exclusions.'

class Deliverable(CaptureRecord):
    'A product with purpose, consumer, required definition and acceptance meaning.'

class Requirement(CaptureRecord):
    'A contextual obligation. Inspired by the existing requirement vocabulary; not a satisfaction result.'

class ConceptDefinition(CaptureRecord):
    'An inspectable definition of proposed/adopted capture vocabulary, not a new Gyld kernel type.'

class CaptureDimension(CaptureRecord):
    'A presentation dimension mapping to the same shared concepts.'

class Refinement(CaptureRecord):
    'An attributed change to the capture practice, distinct from its adoption.'

class Question(CaptureRecord):
    'A decision or investigation; follows the inspected question/alternative/ruling distinction.'

class Alternative(CaptureRecord):
    'An offered answer; being present does not select it.'

class Ruling(CaptureRecord):
    'An explicit owner decision, not a reviewer recommendation.'

class CheckSpecification(CaptureRecord):
    'A check or protocol contract with execution status; declaring it does not execute it.'

class Scenario(CaptureRecord):
    'A scoped illustrative or required path; observed effectiveness is separate.'

class Finding(CaptureRecord):
    'An authored observation or limitation, not a duplicated derived readiness flag.'

class Cites(Relation):
    'A provenance link; citation does not imply approval or conformance.'
    targets = role(SourceArtifact, cardinality=OneOrMore)

class Serves(Relation):
    'The deliverable serves this outcome; not evidence that the outcome is achieved.'
    targets = role(Outcome, cardinality=OneOrMore)

class Produces(Relation):
    'The work package is responsible for producing these deliverables.'
    targets = role(Deliverable, cardinality=OneOrMore)

class MustMeet(Relation):
    'The owner is constrained by these obligations; no compliance result is asserted.'
    targets = role(Requirement, cardinality=OneOrMore)

class RequiresDefinition(Relation):
    'A material definition question must be disposed of for the stated purpose.'
    targets = role(Question, cardinality=OneOrMore)

class UsesConcept(Relation):
    'Definitions used by this view or specification; not code dependency.'
    targets = role(ConceptDefinition, cardinality=OneOrMore)

class Refines(Relation):
    'A directed refinement of these concepts/practices; no automatic replacement.'
    targets = role(Component, cardinality=OneOrMore)

class Offers(Relation):
    'Known alternatives, not a selection.'
    targets = role(Alternative, cardinality=OneOrMore)

class Decides(Relation):
    'This ruling answers the named question.'
    targets = role(Question, cardinality=OneOrMore)

class Selects(Relation):
    'The alternative explicitly selected by this ruling.'
    targets = role(Alternative, cardinality=OneOrMore)

class Adopts(Relation):
    'The owner adopts these attributed practices; automation remains separately scoped.'
    targets = role(Refinement, cardinality=OneOrMore)

class Illustrates(Relation):
    'An example explains these requirements/checks; not prevention evidence.'
    targets = role(Component, cardinality=OneOrMore)

class Constrains(Relation):
    'A limitation bounds these claims or deliverables.'
    targets = role(Component, cardinality=OneOrMore)
