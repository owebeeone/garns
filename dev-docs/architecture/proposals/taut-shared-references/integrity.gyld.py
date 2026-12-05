from graph_spec_concepts import Subject, InSpec
from graph_spec_identity import SharedReferenceSpecification

class DecodeAndAdmission(Subject):
    'One private construction path, one validated publication boundary.'
    pipeline = 'Check profile/schema identity and bounds; parse into private typed candidates; register nodes; collect/fix references; validate every reference and schema rule; publish immutable owner. On failure discard the entire candidate; never expose partially linked graphs.'
    schema_identity = 'The envelope identifies a schema contract and root type resolved against caller-supplied local descriptors. IDs are not class names to import or arbitrary constructors to execute. Exact contract fingerprint/export rules must be specified before implementation.'
    failures = 'Errors include category, JSON pointer or CBOR byte/field path, reference ID if applicable, expected and observed type, and violated bound. Equivalent input errors have equivalent categories in every target; error strings need not be byte-identical.'
    residuals = 'Existing Python JSON bridge does not preserve unknown residual fields. Revision-one graph JSON makes no unknown-data round-trip promise. Unknown fields/references in graph CBOR must fail closed until safe residual/reference-table interaction is specified; opaque residuals cannot silently retain tags whose reference indices would change.'
    lifetime = 'Handles from another graph or builder must be rejected, not reinterpreted as local node numbers. Builder finish consumes mutable capabilities; foreign references require explicit graph import/remapping, not accidental pointer reuse.'
    depth = 'Distinguish syntactic nesting bounds from logical reference-chain length. Deep valid chains must use bounded explicit stacks; cycles are not automatically invalid or endlessly traversed.'
    inspec = InSpec[SharedReferenceSpecification]

class ComplexityContract(Subject):
    'Whole-pipeline costs, not only resolver costs.'
    bound = 'For V distinct reachable nodes, E reference edges and B scalar/collection bytes, graph traversal, fixup and validation target O(V+E+B) time and O(V+E) indexing/fixup space, apart from explicitly accounted deterministic map sorting O(sum k log k). No graph-isomorphism pass.'
    encoding = 'Register each node once; repeated edges only encode references. Never repeatedly rescan all prior nodes or copy transitive descendants. Hash/interner lookups must not trigger recursive structural hashing.'
    views = 'A field or reference getter does not copy an entire graph/subtree. Small owner-retaining wrappers are allowed. Full export/copy is explicit and its cost documented.'
    measurement = 'Add deterministic work counters for nodes visited, edges processed, payload bytes copied, fixups and allocation/destruction. Growth tests cover build, both encoders/decoders, freeze, wrapper navigation and destruction; timing alone is insufficient.'
    fixtures = 'Long chain, wide fan-out, repeated diamond, dense shared graph, self-cycle and mutual cycle. State expected counts and wire size; increase input at fixed ratios and assert justified linear or sorting bounds.'
    inspec = InSpec[SharedReferenceSpecification]

class CompatibilityAndScope(Subject):
    'Explicit opt-in profile; no accidental wire reinterpretation.'
    contract = 'Graph profile is selected explicitly by caller/schema/runtime and carries a version. Existing tree JSON/CBOR remain their current profile; tag28/29 must not be accepted silently in legacy tree decode.'
    old_decoder = 'Older tree-only decoders should reject graph envelopes/tags, not return a misleading partial tree. Version negotiation and generated descriptor contract identity must diagnose incompatible artifacts.'
    no_garns_legacy = 'Keeping Taut tree encoding for unrelated consumers does not imply a second legacy GARNS resolved-graph format. GARNS can select one current graph profile.'
    exclusions = 'No automatic semantic evaluator, parser rewrite, remote references, polymorphic object instantiation, weak links, cross-document identity, arbitrary object graphs, schema migration, new RPC integration or freeze implementation in this task.'
    ast = 'The same message-reference facility can represent AST nodes and source links if selected later. Do not duplicate a parser CST merely to claim Taut coverage. Evaluate direct generated AST payload feasibility as a named later design choice.'
    inspec = InSpec[SharedReferenceSpecification]
