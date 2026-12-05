"""contracts/expressions_constants_and_occurrence_observations: scoped records; follow typed links for supporting context."""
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

class TransportSection7(Contract):
    """
    Full source-qualified text is retained in the linked TransportSection7Part records. Apply the parent authority and supersession qualifiers to every part; splitting does not create additional independent requirements.
    """
    source_heading = 'Expressions, constants and occurrence observations'
    status = 'saved contract passage; accepted tuple is distinct from later dirty clarifications'
    implementation_status = 'specified, not proof of producer completeness'
    cites = Cites[TransportContract, TransportAcceptance]
    constrains = Constrains[NativeCompletion]

class TransportSection7Part1(SourcePassage):
    """
    ## Expressions, constants and occurrence observations
    
    Expression.view and result_type are independent checked observations. Preserve 
    structural/name/call/ConceptApplication/literal/input classes, ordered raw children, actual 
    references, local binder identity and immutable syntax/tokens/spans. A structural raw callee 
    or namespace prefix may carry the actual Callable/instance Declaration result reference. It 
    does not become NameExpression or acquire the completed call's return type. Actual Name and 
    Call results still require their checked type/reference relationship; this is not blanket 
    permission for arbitrary wrong-category edges.
    
    Literal payload is parsed from its immutable admitted token without evaluating its enclosing 
    expression or a skipped branch. A known literal remains LiteralExpression even with 
    result_type null. None must stay None, not inferred Integer/Boolean/Text/null. If Some is 
    present, validate the actual intrinsic relationship and reject module/callable/wrong-node or 
    wrong-intrinsic results. Runtime NUMBER's existing Integer semantic intrinsic is unchanged 
    when observed; exact Decimal tuples preserve scale and exponent without float/rounding. Null 
    value, structural no-value body and missing type observation remain distinct. Root 
    alias/template scalar constant categories are not widened to decimal/null. Python 
    literal.value remains Decimal/bool/str/None; alias.constant_value remains the typed Value API.
     Extreme Decimal accessor failure stays lazy.
    
    Scalar actuals in Declaration.arguments/bindings must be actual declaration views, not a bare 
    typed Value returned in place of a Declaration. Use existing Declaration/Constant records and 
    preserve `<constant>` kind value, constant_value, actual origin and binding position. Runtime 
    local parameters/binders remain kind local Field views, not template formal descriptors. 
    Template formal validation continues requiring actual formal/base metadata.
    
    For ViewConstant only, public Declaration.identity is canonical value-semantic identity; 
    distinct occurrence declaration records/portable IDs retain their own origins. Equal payloads 
    in redundant external Value records still share that public semantic identity. Other 
    declaration identities are not changed by that correction. Expression/syntax occurrence IDs 
    remain distinct and coordinate-independent. ValueView record identity is a separate API 
    nuance; no unreviewed policy change is implied.
    
    ### Semantic references and occurrence declarations — settled shape
    
    The simpler existing-record candidate kept one canonical Concept plus 
    ConceptExpressionDetails.arguments and wrapped `.concept.arguments` with that per-use pack. A 
    bounded probe demonstrates why that alone is insufficient:
    
    ```garns
    module Box[value N:Integer] {}
    world App {
      concept C[module M]=evaluate(true)
      predicate p()=C[Box[1]] and C[Box[1]]
    }
    create App as app
    build mainBuild {world app}
    ```
    """
    part = 1
    status = 'source-qualified passage continuation, not independent adoption'
    partof = PartOf[TransportSection7]
    cites = Cites[TransportContract, TransportAcceptance]

