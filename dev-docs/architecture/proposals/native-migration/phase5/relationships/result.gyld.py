"""Focused Phase 5 follow-up to ../switch_checkpoint.gyld.py Findings and ../../plan.gyld.py Switch."""
from gyld import Component, model, use


class Authority(Component):
    owner = 'After b4605fb8b2494f46688ffdb2d71b8b0f12f7b91a the owner requested a focused fix for relationship publication. Support identity fields, inverse relationships and deletion properties across live and imported graphs, add regression tests, commit and run review-loop before moving on.'
    scope = 'Rust selected graph retention, allocation, publication and linking, Taut schema and generated records, graph probe contract, Python graph readers, native graph bindings, tests and review evidence. native/parser/src/resolved_graph.rs contains the Python graph binding only. Parser, language policy, backend, dependency changes, broader parity, execution and Phase 6 remain outside this fix.'


class Contract(Component):
    cause = 'Analysis resolved the selected resource and authored properties, but the checked graph discarded that edge and tried to publish the target as an ordinary type. Additional modifiers failed the plain-field guard. Keep that resolved edge by field and environment. Allocate all checked providers before linking. No extra resolution or inferred backend behavior.'
    model = 'For selected record fields, both parent:identity[Rows] and identity parent:Rows denote an applied identity type whose argument is the concrete resource. Share a type within a target and distinguish different creation instances. Preserve the field origin, inverse and deletion paths and optional modifier. Expose relationship_target, inverse, deletion and relationship_optional on Field and inverse_fields() on Resource. Reverse links are indexed in Rust from forward links in logical path order.'
    wire = 'Use a new relationship arm in the existing extensible declaration union. Keep ordinary field records and historical JSON unchanged. Resource and declared_type are graph references. Validate relationship shape, field ownership, property paths, target category and agreement with the type argument before use. Structural validation cannot attest source truth. Require graph binding API 4 to reject stale extensions. Regenerate via tools/generate_resolved_graph.py and tools/probes/explicit_graph_contract.py.'
    limits = 'This publishes checked selected facts. It does not evaluate inverse queries, execute deletion, introduce language rules for duplicate modifiers, or extend unsupported declarations. Record analysis and library root selection are different routes. No claim of full Phase 5 parity. Draft pending independent Code and State verdicts in verdict.gyld.py.'


@model
class RelationshipResult(Component):
    authority = use(Authority)
    contract = use(Contract)
