"""Proposed enhancement checks, not claimed executed tests."""
from reviewer_directory_concepts import Acceptance, Question, Addresses
from reviewer_directory_loading import BundleDescriptor, ClosureResolution, DirectoryDiagnostics
from reviewer_directory_composition import ReviewRootContract, CombinedRootContract, InterfaceIntent
class DirectoryAcceptance(Acceptance):
    """One reviewer validates against a pinned external architecture dependency; neither directory is changed."""
    positive = 'synthetic architecture + local reviewer finding + declared annotations resolves cross-file typed links'
    negatives = 'missing dependency, modified source with stale pins, wrong target revision, missing annotations, unsupported syntax and unresolved target each fail with location'
    safety = 'an embedded side effect is rejected without execution; escaping paths/symlinks and an undeclared dependency fail; existing capture resource limits remain enforced'
    addresses = Addresses[BundleDescriptor, ClosureResolution, DirectoryDiagnostics, ReviewRootContract]
class CompositionAcceptance(Acceptance):
    """Two independent synthetic reviewers share a target once; findings retain distinct provenance and meaning."""
    identity = 'combined tree has exactly one canonical target, two report identities and correct finding links; original reports and proposed concepts remain unchanged'
    order = 'reversed input order and relocated equivalent directories yield identical content identities and snapshot encoding'
    conflicts = 'different target pins, duplicate reviewer identity/attachment slot, colliding logical modules and conflicting annotations are explicit failures'
    no_implicit_merge = 'multi-directory validation returns independent results until composition is explicitly selected'
    local_vocabulary = 'reviewer-defined proposed concept validates locally and survives combination without being marked adopted'
    addresses = Addresses[ClosureResolution, CombinedRootContract, InterfaceIntent, ReviewRootContract]
class BoundaryAcceptance(Acceptance):
    """Existing demos and capture remain unchanged, and failure leaves no misleading combined artifact."""
    checks = 'existing capture/demos retain their contracts; bad review prevents combined success; no partial overwrite or input mutation; structural report cannot claim semantic approval'
    boundedness = 'large directory trees with tiny declared closure load only declared files; limits fail predictably before unbounded work'
    evidence = 'record actual command/version/input pins/results after implementation; these declarations are plans, not passing evidence'
    addresses = Addresses[DirectoryDiagnostics, InterfaceIntent]
class OpenChoices(Question):
    """Resolve these choices in a small design/spike before approving an implementation task."""
    root_composition = 'can capture attach independent containers while preserving canonical target occurrence identity; inspect with minimal synthetic roots, not full GARNS tree'
    descriptor_format = 'new small generic descriptor versus adapter interface for existing manifests; select one canonical identity calculation'
    command_placement = 'add subcommands to current composition entry point or a supported public executable; no installation work authorised by this proposal'
    locality = 'whether portability permits dependency aliases outside root; recommendation is explicit caller alias map, no embedded machine paths in identity'
    policy = 'required review response vocabulary/profile and whether target mismatches block independent validation or only composition; recommendation block verdict certification whenever target identity mismatches'
    next_gate = 'owner selects proposal; scoped feasibility spike proves shared-root behaviour; only then implementation plan and approval'
    addresses = Addresses[CombinedRootContract, BundleDescriptor, ReviewRootContract]
