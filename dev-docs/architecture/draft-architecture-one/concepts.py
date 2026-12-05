"""Local authored design vocabulary, not Rust implementation or new Gyld primitives."""
from gyld import Component, Relation, OneOrMore, role
class Subject(Component):
    """A qualified design assertion; existence is not approval or conformance."""
class Proposal(Subject):
    """Named architecture candidate with explicit authority and revision."""
class SourceArtifact(Subject):
    """Source-qualified requirement or lesson; not an implementation dependency."""
class Obligation(Subject):
    """Applicable requirement and its provenance, not a passed check."""
class SourceFile(Subject):
    """Proposed file, its interface responsibility and lifecycle; no source is created."""
    shared_handle_invariant = 'typed IDs carry arena/session identity; published references borrow a frozen owner, never a growable arena'
    shared_copy_invariant = 'small handles may copy; semantic declaration/type/sequence/proof payloads are not duplicated per caller'
class BoundaryContract(Subject):
    """Producer/consumer obligations across a named boundary."""
class DesignQuestion(Subject):
    """Unsettled choice whose affected files remain explicitly provisional."""
class AcceptanceCase(SourceFile):
    """Proposed executable acceptance file; declaration is not a passing test."""
class InProposal(Relation):
    """Every proposed element belongs to this draft; not an approval edge."""
    targets = role(Proposal, cardinality=OneOrMore)
class Cites(Relation):
    """Provenance, not adoption or execution evidence."""
    targets = role(SourceArtifact, cardinality=OneOrMore)
class Requires(Relation):
    """Obligations that apply; not proof of satisfaction."""
    targets = role(Obligation, cardinality=OneOrMore)
class Uses(Relation):
    """Conceptual file dependency; never an ownership or acceptance claim."""
    targets = role(SourceFile, cardinality=OneOrMore)
class Producer(Relation):
    """File responsible for supplying the contracted result."""
    targets = role(SourceFile, cardinality=OneOrMore)
class Consumer(Relation):
    """File consuming a result under this contract."""
    targets = role(SourceFile, cardinality=OneOrMore)
class HasQuestion(Relation):
    """Affected unresolved interface/design detail; not an invented global blocker."""
    targets = role(DesignQuestion, cardinality=OneOrMore)
class Assesses(Relation):
    """Subject of a proposed check; does not imply it has run."""
    targets = role(Subject, cardinality=OneOrMore)

class RuleAllocation(Subject):
    """Draft ownership/allocation of a captured rule group, not proof of its implementation."""
class DesignAnalysis(Subject):
    """Concrete proposed mechanism with rationale, consequences and unresolved details."""
class OwnsRules(Relation):
    """Authoritative rule-service responsibility under this draft."""
    targets = role(RuleAllocation, cardinality=OneOrMore)
class TestsRules(Relation):
    """Proposed requirement-derived acceptance, without a Python evaluator oracle."""
    targets = role(RuleAllocation, cardinality=OneOrMore)
