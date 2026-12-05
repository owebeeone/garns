from graph_spec_concepts import Subject, InSpec
from graph_spec_identity import SharedReferenceSpecification

class CrossLanguageAcceptance(Subject):
    'Conformance corpus for all targets and both formats.'
    matrix = 'For each format, every one of the nine encoders feeds all nine decoders: 81 directed combinations per format, 162 format/target combinations per fixture. Reuse one compiled runner per target; do not rebuild once per pair.'
    identity_cases = 'Single node; distinct equal nodes; diamond; long/shared lists/maps; multiple typed targets; optional absent links; self/mutual cycles; root backreference. Verify value contract, same-node aliasing, distinct-node separation and lifetime after original owner variable is dropped.'
    value_cases = 'False/zero/empty/default distinctions; i64 extremes and >2^53 exactness; byte payloads; enum names/values; selected oneof zero and contradictory oneof rejection; existing float edge cases; Unicode/control-key-shaped user names.'
    malformed_cases = 'Duplicate keys/IDs, dangling or negative refs, out-of-range CBOR sharedref, mismatched target type, mixed wrapper shapes, missing schema/root, unknown version/tag, corrupted/truncated CBOR, invalid JSON, trailing data, cross-graph handles, excessive nodes/edges/depth/bytes and repeated decoder calls.'
    determinism_cases = 'Repeat serialization after allocation perturbation and map insertion-order changes under defined map semantics. Golden bytes/text assert the profile, while independent topology/value checks assert requirements; snapshots alone do not prove completeness.'
    freeze_cases = 'Mutating a nested loaded Python record/container fails; Rust-backed setters absent; retained wrappers remain valid; no leaked mutable builder aliases; cyclic graph destruction releases ownership. Run Python API parity against both loading paths.'
    inspec = InSpec[SharedReferenceSpecification]

class DeliveryAndReviewGates(Subject):
    'Small proof before nine-target implementation.'
    gate_one = 'Review and select JSON profile, schema reference semantics, owner/handle lifecycle, schema identity, equality/container and validation policies. Review this revision, not a moving document. No implementation authority implied.'
    gate_two = 'One bounded feasibility spike for Python plus Rust with a diamond and cycle, using registered CBOR tags and the selected JSON profile. Demonstrate cross-route identical typed reads and release without leaks. Freeze release verified separately.'
    gate_three = 'Freeze the cross-language corpus and error categories. Implement shared metadata/codecs once where supported, then target adapters in bounded slices; validate each slice before parallel target work. No nine simultaneous speculative implementations.'
    gate_four = 'Run full 162-combination corpus, pipeline growth counters and API freeze checks. Only then select the feature for the new resolved-graph architecture. AST reuse remains a separate decision.'
    pending_choices = 'Minimal custom JSON versus JSON-LD; exact schema DSL and exported contract identity; unknown residual policy; default limits; supported schema evolution/version negotiation; native ownership representation per language; direct JSON runtime dependencies.'
    completion_claim = 'Passing this proposal capture proves record structure/pins only. No encoder, decoder, nine-language parity, whole-graph performance or freeze feature is implemented or proven here.'
    inspec = InSpec[SharedReferenceSpecification]
