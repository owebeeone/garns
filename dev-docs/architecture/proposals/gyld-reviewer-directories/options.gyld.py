"""Alternatives and rationale; recommendation remains unapproved."""
from reviewer_directory_concepts import Option, Addresses, Cites
from reviewer_directory_requirements import DirectoryInputs, ReviewIntegrity, SafeRepeatability
from reviewer_directory_proposal import ExistingCapture, ExistingCommands
class ProjectHarness(Option):
    """A GARNS script could assemble existing module maps and invoke capture without changing Gyld."""
    benefit = 'small local experiment; existing explicit capture API available'
    drawback = 'does not provide the requested reusable Gyld directory interface; every project repeats loading and diagnostics'
    disposition = 'feasible fallback, not selected; owner explicitly redirected work to a Gyld proposal'
    addresses = Addresses[DirectoryInputs]
    cites = Cites[ExistingCapture]
class ReviewSpecificEngine(Option):
    """Add review finding/verdict/adoption semantics to the Gyld core."""
    benefit = 'centralizes one review workflow'
    drawback = 'unnecessary kernel scope; couples generic capture to unsettled reviewer vocabulary and approval policy'
    disposition = 'not recommended; no demonstrated need for kernel changes'
    addresses = Addresses[ReviewIntegrity]
class DeclaredBundles(Option):
    """Add a thin application loader for declared source bundles and an explicit composition operation over their roots."""
    benefit = 'one and many directories share dependency resolution, identity checks and diagnostics; capture stays the structural authority'
    implementation_intent = 'reuse capture and encoding; add explicit descriptor adapter rather than assume existing project manifests are identical'
    combination = 'load each logical dependency once; compose selected roots with a declared shared base and reviewer slots'
    unresolved_feasibility = 'prove root attachment and cross-root reference behaviour in a tiny synthetic spike before enhancement implementation'
    disposition = 'recommended for owner consideration; not a decision'
    addresses = Addresses[DirectoryInputs, ReviewIntegrity, SafeRepeatability]
    cites = Cites[ExistingCapture, ExistingCommands]
