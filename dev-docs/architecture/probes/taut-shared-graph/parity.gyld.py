"""Direct generated-field API audit; evidence is not a production architecture decision."""
from gyld import Component, model, use

class Audit(Component):
    """Owner requested actual generated Python versus Rust/PyO3 field parity."""
    scope = 'synthetic parity.taut.py only; Taut 0.11.1; no production or dependency changes'
    evidence = 'parity-generated/python/api.py; parity-generated/rust/api.rs; src/parity.rs; test_parity.py; receipt.json'
    authority = 'bounded probe and audit only; no chosen production interface or redesign'
    measured = '13 direct API audit tests plus earlier 13 graph tests pass'
    exposure = 'all PyO3 classes/getters in src/native.rs and src/parity.rs are handwritten; Rust Taut structs alone expose no Python objects'

class Fields(Component):
    topic = 'field names and nested messages'
    generated_python = 'Packet.child/maybe/values/labels/choice/text/count/boolean; Child.label; attribute reads'
    generated_rust = 'same schema field names; public struct fields; Child value nested inside Packet'
    python_exposure = 'direct handwritten getters preserve packet.child.label and all eight field names; nested wrapper retains same Arc owner'
    status = 'tested matching field values and access syntax; classes are distinct Python types'
    adapter_needed = 'one scalar getter per field, nested owner-plus-path handle; no second payload or graph convenience layer'

class Optional(Component):
    topic = 'nullable, absent and constructor defaults'
    generated_python = 'maybe: str|None still required constructor argument; oneof text/count default None and keyword-only'
    generated_rust = 'Option<String>/Option<i64>; derive Default gives None, empty strings/collections, zero/false and first enum variant'
    python_exposure = 'JSON null or omitted nullable maybe gives None on both tested JSON routes'
    status = 'tested; Rust Default and Python dataclass constructors do not have matching defaults'
    adapter_needed = 'specify constructor/default contract explicitly if construction is public; readonly loading need not expose constructors'

class Sequences(Component):
    topic = 'list and sequence field access'
    generated_python = 'values is list[int], supports indexing, negative indices, slicing, equality and mutation'
    generated_rust = 'values: Vec<i64>'
    python_exposure = 'owner-retaining Values wrapper supports len, integer indexing, negatives and sequence iteration without copying Vec'
    status = 'tested matching reads; wrapper is not list, has no slice/append or structural equality'
    adapter_needed = 'readonly sequence operations and equality can be added explicitly; matching mutable list behavior would contradict freeze requirement'

class Maps(Component):
    topic = 'map field access'
    generated_python = 'labels is dict[str,int], preserves insertion order; keys/items/get and mutation'
    generated_rust = 'labels: BTreeMap<String,i64>, sorted by key'
    python_exposure = 'Labels wrapper supports len, key lookup, missing-key KeyError, keys; keys are sorted; no full map payload copy'
    status = 'tested key values match; type, ordering and items/get/general mapping protocol differ'
    adapter_needed = 'readonly mapping protocol and chosen iteration order; public mutation cannot match intentionally immutable API'

class Enums(Component):
    topic = 'enum representation'
    generated_python = 'Choice(Enum): empty/text/count, with .name and .value; schema wire names lower case'
    generated_rust = 'Choice::Empty/Text/Count; wire()/from_wire(i64); PascalCase Rust variant names'
    python_exposure = 'handwritten getter explicitly calls generated Python Choice(wire_value), returning identical Python enum singleton'
    status = 'tested enum identity, name and value match after adapter; not automatic PyO3 enum exposure'
    adapter_needed = 'publish/reuse one Python enum class and map wire values; no semantic payload conversion'

class Oneofs(Component):
    topic = 'nonvirtual oneof field shape and validation'
    generated_python = 'choice Enum plus separate optional text and count fields; not a Python tagged-union class'
    generated_rust = 'choice Enum plus separate Option fields; not Rust enum carrying payload'
    python_exposure = 'identical choice/text/count reads; selected count=0 is preserved, inactive text=None'
    status = 'tested inconsistent text plus count survives both tested decoding/hydration routes; these field APIs do not automatically enforce oneof'
    adapter_needed = 'explicit shared validation policy is separate from field getter parity; no claim that descriptor validation facilities are absent'

class Numbers(Component):
    topic = 'precision and range'
    generated_python = 'int annotations; dataclass construction does not restrict Python arbitrary precision integers'
    generated_rust = 'INT -> i64; bool -> bool'
    python_exposure = 'same Python int reads for 9007199254740993 and i64 maximum; false and count zero preserved'
    status = 'tested 2**70 passes pure Python JSON hydration but is rejected by native CBOR route; earlier graph decimal STR preserves 40-digit value'
    adapter_needed = 'same admission/range validation on Python path, or choose decimal string payload for arbitrary language integers'

class Identity(Component):
    topic = 'object identity and equality'
    generated_python = 'p.child is p.child; dataclasses compare structurally; distinct equal Child values compare equal'
    generated_rust = 'derive PartialEq compares payload structurally; Rust storage addresses are not Python object identity'
    python_exposure = 'each child access makes wrapper; n.child is n.child is false; equality remains object-based while payload owner address matches'
    status = 'tested; shared storage does not imply Python wrapper is/equality parity'
    adapter_needed = 'define then expose equality/identity contract; wrapper interning only if Python is identity is actually required'

class Construction(Component):
    topic = 'constructors and mutability'
    generated_python = 'dataclass initializer, type hints not runtime type checking; messages and nested collections mutable'
    generated_rust = 'public struct construction/mutation before publication; Default available; no generated Python constructor'
    python_exposure = 'frozen handwritten pyclasses, no __new__; from_cbor and rust_default are explicit probe methods'
    status = 'tested intentional native mutation rejection; constructors do not match; Python raw messages remain mutable'
    adapter_needed = 'public construction is a separate choice; readonly access needs getters only; Python deep freeze remains unresolved'

class Serialization(Component):
    topic = 'serialization methods and admission'
    generated_python = 'no message .to_json/.to_cbor methods; schema-driven Python codec consumes/returns dictionaries; explicit hydration needed'
    generated_rust = 'generated to_cbor/from_cbor/decode methods, no JSON methods'
    python_exposure = 'to_cbor/from_cbor forwarded manually; JSON bridge and generated Enum/nested record hydration are handwritten plumbing'
    status = 'tested missing required boolean becomes None through pure hydration but native route rejects; missing oneof discriminator rejected on both JSON routes'
    adapter_needed = 'consistent validation entry; explicitly expose matching serialization helpers if required, rather than assuming generated method parity'

class GraphConveniences(Component):
    topic = 'earlier graph facade versus actual field API'
    generated_python = 'Graph.version, roots:list[str], nodes:list[Node]; Node.target:str|None; children:list[str]; integer:str|None'
    generated_rust = 'same payload fields using i64/Vec/Option; no Python getters generated'
    python_exposure = 'earlier native Graph hides version; roots()/nodes() return wrappers; target()/children() navigate; access.py converts integer text to int'
    status = 'source-inspected deliberate graph conveniences; those are not field-for-field generated API parity'
    adapter_needed = 'direct field getters are feasible and separately demonstrated by Packet; convenience navigation can remain separate named operations'

class Conclusion(Component):
    recommendation = 'field-name, nested attribute and value-read contract can match with thin direct getters; full raw Python API equality is not currently present'
    necessary_work = 'generate or author getters, readonly collection protocols, enum exposure, validation and chosen equality/constructor/serialization policies'
    excluded_claim = 'no claim of automatic PyO3 support, exact list/dict identity, deep frozen raw Python messages or complete Taut type coverage'
    untested = 'bytes/float, MISSING_OK presence, virtual oneof, recursive messages, message-valued maps, unknown enum values and user identifier escaping'
    caution = 'test hydration is schema-specific handwritten code; its validation gaps must not be attributed to all supported Taut entry points'

@model
class ParityAudit(Component):
    audit = use(Audit)
    fields = use(Fields)
    optional = use(Optional)
    sequences = use(Sequences)
    maps = use(Maps)
    enums = use(Enums)
    oneofs = use(Oneofs)
    numbers = use(Numbers)
    identity = use(Identity)
    construction = use(Construction)
    serialization = use(Serialization)
    convenience = use(GraphConveniences)
    conclusion = use(Conclusion)
