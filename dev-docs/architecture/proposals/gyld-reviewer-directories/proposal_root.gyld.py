"""A separate draft proposal; does not alter Draft Architecture One."""
from gyld import Component, model, use
from reviewer_directory_proposal import OwnerRequest, ExistingCapture, ExistingCommands, ReviewContext, ReviewerDirectoryProposal
from reviewer_directory_requirements import DirectoryInputs, ReviewIntegrity, SafeRepeatability
from reviewer_directory_options import ProjectHarness, ReviewSpecificEngine, DeclaredBundles
from reviewer_directory_loading import BundleDescriptor, ClosureResolution, DirectoryDiagnostics
from reviewer_directory_composition import ReviewRootContract, CombinedRootContract, InterfaceIntent
from reviewer_directory_acceptance import DirectoryAcceptance, CompositionAcceptance, BoundaryAcceptance, OpenChoices
@model
class ReviewerDirectoryEnhancement(Component):
    """Recommendation and open questions, not approved enhancement implementation."""
    owner = use(OwnerRequest)
    capture_evidence = use(ExistingCapture)
    cli_evidence = use(ExistingCommands)
    review_context = use(ReviewContext)
    proposal = use(ReviewerDirectoryProposal)
    directory_requirement = use(DirectoryInputs)
    review_requirement = use(ReviewIntegrity)
    safety_requirement = use(SafeRepeatability)
    harness_option = use(ProjectHarness)
    kernel_option = use(ReviewSpecificEngine)
    bundle_option = use(DeclaredBundles)
    descriptor = use(BundleDescriptor)
    closure = use(ClosureResolution)
    diagnostics = use(DirectoryDiagnostics)
    review_root = use(ReviewRootContract)
    combined_root = use(CombinedRootContract)
    interface = use(InterfaceIntent)
    directory_tests = use(DirectoryAcceptance)
    composition_tests = use(CompositionAcceptance)
    boundary_tests = use(BoundaryAcceptance)
    questions = use(OpenChoices)
