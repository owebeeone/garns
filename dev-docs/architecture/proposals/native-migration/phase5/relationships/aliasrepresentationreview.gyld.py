"""Phase 5 | Independent applied alias design review and open choice"""
from gyld import Component, model, use


class Disposition(Component):
    result = """Design GO from Consistency and Safety on aliasrepresentation.gyld.py at GARNS e05f3406922e822a41ad20d589f796188cf78fd6 and GWZ 96302cc169eb319595f078a3210f7242b60668b3. See AliasRepresentation-ReviewConsistency-1.md and AliasRepresentation-ReviewSafety-1.md with addenda. One independent review round, no blocking design findings and two P3 controls. Both axes independently concluded that importer changes alone miss four failures. C1 through C5 remain open product criteria under switchexitaliasitemsverdict.gyld.py. No change to Phase 5 status, no implementation or release decision."""
    provenance = """Against the R12 synthetic world, compare from_documents on the Phase 4 reference environment and the installed 81ef4d9 native candidate. Phase 4 keeps the L name in grouped fields and both union orders, exposes Const's unused list argument and shares the concrete L[Integer] application across records. Compare arm observations through the native tuple pack. Do not change public collection shapes merely to reproduce a legacy layout."""
    choice = """Consistency P3-1 supplements C2 and C5. With alias L[type U]=list[U] and alias Const[type U]=Text, use x:Const[L[T]] y:Const[list[T]] in R[type T] and inspect Rows of R[Integer], then swap fields. Phase 4 shares the outer handle in both orders and exposes list for both actuals. Concrete spellings on the native candidate expose list but give distinct live handles. The draft instead distinguishes declared arguments. Recommend preserving shared canonical identity for transparent nested actuals in Phase 5 while keeping the named field alias and union arm observations. Alternative is explicit source-sensitive application identity with distinct handles and retained nested L. Owner decision required before fixing this expectation. Apply the choice consistently to live keys, wire identities and imported sharing. Separately retain distinct Const[Text] and Const[list[T]] even with the same target."""


class ImportFinding(Component):
    observation = """Safety P3-1 supplements C1. Confirmed product defect in the R12 build. Export a world containing alias Same[type U]=U and x:Same[Integer]. Change only its argument sequence's sole declaration reference to the applied alias node itself. Keep the target Integer. from_graph_json accepts the graph and the argument's identity equals the alias's own. This permits a cyclic identity dependency despite an acyclic alias target. The draft already requires bounded identity dependency validation. Track this for Phase 5 verification separately from the five R12 findings. Require E_GRAPH_FORMAT before access for the mutation, preserving unmodified import and legal guarded recursion. This blocks claiming malformed input coverage, not the design review."""


@model
class AliasRepresentationReview(Component):
    disposition = use(Disposition)
    finding = use(ImportFinding)
