"""contracts/confirmed_probes_and_requirements: scoped records; follow typed links for supporting context."""
from garns_state_types import SourcePassage
from garns_state_relations import Cites, PartOf
from garns_state_contracts_confirmed_probes_and_requirements import (
    TransportSection2,
)
from garns_state_sources_TransportAcceptance import (
    TransportAcceptance,
)
from garns_state_sources_TransportContract import (
    TransportContract,
)

class TransportSection2Part2(SourcePassage):
    """
     keep root constant_value's typed Value API separate. |
    | Two explicit C[1] uses and implicit C with default 1 | Constant argument and formed Concept 
    public identities are equal across uses, but argument origins differ, including through 
    `.concept.arguments`. Expression occurrences are distinct. | Separate semantic identity from 
    occurrence observations; do not merge away origins. See the settled semantic-reference route 
    below. |
    
    The cross-owner fixture is:
    
    ```garns
    module Data[type T] {public record Row {field:T}}
    create Data[Text] as data
    world App {
      source Items of data.Row {key(field)}
      view Copy of data.Row {key(field) select {from Items as item show field=item.field}}
      resource Rows of data.Row {identity(field) supplied unique(field)}
    }
    create App as app
    build mainBuild {world app}
    ```
    
    The rowless-key fixture is:
    
    ```garns
    world App {extern resource R {identity Text}}
    create App as app
    build mainBuild {world app}
    ```
    
    The native regressions 
    `scheduler_composition::inherited_lexical_names_and_named_base_views_keep_owner_context` and 
    `shared_formal_ambiguity_preserves_provider_identity_before_dereference` establish the named-
    base/provider rules above. The latter checks equal-binding distinct providers, repeated same-
    provider edges and a same-provider shared diamond without extra warm-run instance allocation. 
    Tests of scaffolding alone do not replace the source-to-import proof requirements.
    """
    part = 2
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection2]
    cites = Cites[TransportContract, TransportAcceptance]

