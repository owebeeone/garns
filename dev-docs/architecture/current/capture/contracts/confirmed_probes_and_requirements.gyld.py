"""contracts/confirmed_probes_and_requirements: scoped records; follow typed links for supporting context."""
from garns_state_types import Contract, SourcePassage
from garns_state_relations import Cites, Constrains, PartOf
from garns_state_purpose_outcomes import (
    NativeCompletion,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection2(Contract):
    """
    Full source-qualified text is retained in the linked TransportSection2Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_heading = 'Confirmed probes and requirements'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

class TransportSection2Part1(SourcePassage):
    """
    ## Confirmed probes and requirements
    
    All fixtures are synthetic, parsed normally and inspected through the source-only reference 
    adapter. They do not authorize changes to that adapter.
    
    | Probe | Confirmed public observation | Required consequence |
    | --- | --- | --- |
    | `record Row{id:Integer}; source Items of Row{key(id)}` in a created world | Items is generic
     Declaration, kind source, without Resource properties. Items.id and Row.id share 
    symbol/type/path/origin but have different identity; Items.id has role owner Items. | Relation
     transport cannot impersonate Resource or normalize contextual identity away. |
    | `resource Rows of Row{identity(id) supplied unique(id)}` | Resource.fields returns canonical
     Row.id; World.find(Rows,id) returns a contextual Field with role Rows. | Keep public fields 
    and namespace-selection identity separate. |
    | `extern resource R{identity Text}` with **no declared row** | R.row_type is None and 
    R.fields() is empty; World.find(R,key) is Field Text, path `(app,R,key)`, origin the identity 
    clause, role owner R. | An empty Resource.fields sequence does **not** mean an empty resource 
    namespace. The canonical key is an actual resource-owned field, not a row field. |
    | Row contains Detail-valued detail | Items.detail is contextual; Items.detail.value is the 
    ordinary canonical Detail.value. | Role context applies to the selected operation, not every 
    later suffix. |
    | Created `Data[Text]` owns Row; a different created App owns Items/Copy/Rows of `data.Row` | 
    Contextual fields retain Data's exact field symbol, T=Text, data instance, 
    arguments/path/origin/type. Only role owner is the App relation/resource. | Never rebind a 
    selected field into the relation owner's environment. |
    | Data versus Data.Surface | Distinct module facade identities; Surface.Row and Row share 
    canonical identity. Surface.Surface is idempotent. | A projection is a distinct non-owning 
    namespace view, not a new component or copied members. |
    | Public alias A points to unmarked/private formal T | Surface.A can succeed and return T 
    while direct Surface.T is excluded. | Partition raw source candidates by name before 
    dereference; do not filter selected targets. |
    | Named Base[Text] as base owns leaf | Both unqualified leaf and base.leaf resolve to the same
     component. | A named base contributes inherited names **and** its alias. |
    | Two distinct Base[Text] providers expose the same formal T | T is ambiguous despite equal 
    final actual Text. Repeated edges/diamond to the same provider deduplicate. | Candidate 
    context includes selected owner/definition/full bindings, not just final actual type. |
    | Unapplied `Left[component C]{public shared inherit C}` | Left and Left.Surface are 
    inspectable declarations; C is known private under either; T and arbitrary Future report 
    unresolved shared members. | Preserve terminal inspection, known negative results and a 
    pending unknown-name remainder. |
    | `concept C=evaluate(false) and evaluate(1)` | Both literals remain LiteralExpression with 
    values False and Decimal('1'), but result_type is None, including evaluated false. Condition 
    root is Boolean. | Payload availability is independent of observed type/evaluation. |
    | Runtime `check(1)` and qualified `data.ok(1)` | Full path is CallExpression with actual 
    return type. Raw name/member prefixes remain structural, with actual Callable/instance 
    Declaration result references. | Preserve visitor class separately from reference/result 
    category. |
    | `world App[value N:Integer]{} create App[1] as app` | Old arguments and binding actuals are 
    Declaration `<constant>`, kind value, with typed IntegerValue through constant_value. 
    Installed native views returned bare IntegerValue instead. | Correct the actual-view boundary;
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection2]
    cites = Cites[TransportContract, TransportAcceptance]

