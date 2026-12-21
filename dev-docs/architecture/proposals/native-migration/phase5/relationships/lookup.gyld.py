"""Focused lookup follow-up to investigation.gyld.py. Separate from verdict.gyld.py ordering."""
from gyld import Component, model, use


class Authority(Component):
    owner = 'Following the four-file walkthrough the owner agreed to proceed with the lookup fix. At use time filter by exact target and visibility, deduplicate aliases, report E_MEMBER for zero, select one, report E_INVERSE_AMBIGUOUS identifying distinct matches for multiple. No winner by sort order. No error for duplicate inverse names solely at publication.'
    boundary = 'Rust library and selected analysis, graph builder and import checks, regression tests and decision evidence. Use existing static query selection paths, including identity parameters. No change to parser, dependencies, SQL, execution, inverse enumeration order, unrelated documentation or Retirement. The prior external ordering NO-GO still applies.'
    basis = 'See investigation.gyld.py, ../../../phase1/routes.tsv row R, FRONTEND_STRUCTURE.md Relationship ownership and aliases and tests/test_relationship_instances.py. The existing Rust query selection route supported only direct relation reads. Ordinary row field lookup is needed to preserve precedence. No full query language or generic constraint redesign authorized.'


class Contract(Component):
    resolution = 'On a single static selection ending in a member of a concrete resource or identity parameter, check the ordinary row first. Search selected visible resource providers, using exports, lexical selections and scheduled component access. Match the relationship field endpoint in its bound environment. Distinct source resources or fields count independently. Use the selected child resource as the read dependency.'
    transport = 'The graph path names the read resource, its final suffix links the selected field, and an identity parameter root links to its local parameter. A row member yields its declared type. An inverse yields list[identity[child resource]]. After Lookup-RemPlan-2.md a projection arm in the extensible expression union carries the source resource, receiver and direction. This distinguishes an imported alias read from an identically spelled projection even if type or field links are lost. Preserve existing plain reads and regenerate both bindings. Import validates the linked field, parameter and result shape without language evaluation. Old readers cannot consume the newly supported projection forms. No old valid graph requires them.'
    evidence = 'tests/test_inverse_lookup.py covers direct and parameter cases, field precedence, declaration order, imports, reexport aliases, hidden and inherited providers, instance identity, source dependencies and graph damage. The exact replay from Relationship-External-Replay.md with the lookup in investigation.gyld.py now yields E_INVERSE_AMBIGUOUS. Broader from/show queries and previously blocked component constraints remain independent follow-ups. Typed identity endpoints without rows support lookup but their preexisting graph publication restriction remains. Draft pending review in lookupverdict.gyld.py.'


@model
class RelationshipLookup(Component):
    authority = use(Authority)
    contract = use(Contract)
