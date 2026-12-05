"""Combining independent report roots is not approving their content."""
from reviewer_directory_concepts import Contract, Addresses
from reviewer_directory_requirements import DirectoryInputs, ReviewIntegrity, SafeRepeatability
class ReviewRootContract(Contract):
    """A reviewer directory owns its testimony and imports the immutable review target through declared dependencies."""
    fields = 'review identity/axis; target pins; scope/coverage; verdict and rationale; findings and closure criteria; limitations; local concept proposals'
    architecture_links = 'findings reference actual declaration/record identity with field or relation locator when possible; descriptive citations remain qualified text'
    concepts = 'new reviewer-local concept has definition, justification and concrete use; state proposed/local; no automatic promotion into shared vocabulary'
    unsupported_concept = 'if restricted authoring cannot express a proposed concept, record its meaning as data using a supported generic proposal record; do not execute new Python'
    authority = 'a valid reviewer directory is attributed review testimony; owner disposition and vocabulary adoption remain separate later records'
    addresses = Addresses[ReviewIntegrity]
class CombinedRootContract(Contract):
    """Use an explicit composition descriptor to attach each report once and retain one shared architecture target."""
    composition_descriptor = 'selected bundle identities/root exports; unique reviewer attachment slots; shared architecture root; proposed output identity'
    preferred_shape = 'one canonical architecture occurrence tree plus reviewer record containers; review targets point into that canonical tree'
    no_duplicate_tree = 'do not attach two complete reviewer roots that each embed the architecture and then infer clone equivalence'
    implementation_candidate = 'generate an inert wrapper root over reusable reviewer containers and one shared base; prove actual restricted capture support first'
    fallback = 'if safe shared-root attachment cannot be represented, return independently validated snapshots plus a linked collection receipt; label it collection, not unified structural composition'
    semantic_separation = 'do not deduplicate findings by text, fuse verdicts, resolve disagreements or turn proposed concepts into approved ones'
    addresses = Addresses[DirectoryInputs, ReviewIntegrity]
class InterfaceIntent(Contract):
    """Expose directory loading and explicit combination without adding a review orchestration service."""
    validate_operation = 'accept one or several selected bundle directories and explicit dependency locations; structurally validate each declared root independently'
    compose_operation = 'accept an explicit composition descriptor and local bundles; verify target agreement and construct the requested combined root'
    inspection_operation = 'return root identities, dependency graph, coverage of loaded inputs and diagnostics; readable rendering is a projection'
    spelling = 'tentative CLI: gyld validate DIRECTORY... and gyld compose COMPOSITION_DESCRIPTOR; entry-point placement and exact flags are open'
    validation_not_composition = 'validating multiple directories does not automatically merge them'
    determinism = 'sort module inventory/diagnostics; stable encoding and receipt independent of input directory order or physical checkout location; no timestamps in content identity'
    receipt = 'tool version; descriptor/input identities; selected roots and dependencies; context; snapshot digest; explicit structural-only result'
    addresses = Addresses[DirectoryInputs, SafeRepeatability]
