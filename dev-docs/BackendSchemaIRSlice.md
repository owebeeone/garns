# Initial logical schema IR slice

Status: draft semantic contract for design review, not an implemented or frozen
wire format. This deliberately small slice gives three independent backend
implementers a common validation oracle. Broader GARNS types and operators can be
added as lowering is implemented; they are not implicitly admitted here.

## Identity and completeness

`SchemaIRV0` contains a format discriminator `schema-ir-v0`, a selected world ID,
type registry, resource registry, expression registry and provenance registry.
Every record has a unique ID in its registry. References use IDs, not display names.
Type identities include their selected owner and bound arguments; equal carriers
or aliases do not merge distinct nominal types or component creations. Provenance
maps each record ID to its source declaration, selected instance and bindings.
These IDs identify this model; persistent cross-version migration identity is
deferred. A model digest covers all semantic records, including bound identities.

All references must resolve and all type/domain parameters must be concrete.
Missing records, unresolved parameters, cycles in derived expressions and unknown
variants refuse admission before any backend-specific mapping. Unknown format
revisions refuse rather than decoding as this version. The validation order is
common-model validation, requirement derivation, backend admission, then lowering.

## Admitted type and resource records

The initial scalar is `BoundedInteger {id, kind, minimum, maximum}`. Bounds are
inclusive exact base-ten integer values; minimum must not exceed maximum. They
are logical domains, not a request for a particular database carrier. Missing
bounds are incomplete. Known unbounded Integer is outside this slice and returns
unsupported-domain, rather than being silently narrowed to a machine integer.
Other scalar/type variants, including Text, remain unsupported in this slice.
This is a deliberately small design oracle, not the current parser's type limit.

`Resource {id, fields, identity}` is an owned logical collection. Each field has
`{id, type, presence, nullable, initialization}`; type is a registry reference.
Field IDs belong to one resource. Identity is a nonempty ordered list of that
resource's field IDs. Identity fields are required, nonnullable, and supplied in
this slice. Generated identity and other resource/key/relationship variants are
outside the slice; refuse them until their tagged contracts are added. This does
not remove them from GARNS or from the broader IR design.

`presence` is `required` or `optional`; `nullable` is an explicit boolean.
Missing and null are distinct states. Null is allowed only when nullable is true;
missing input is allowed for optional fields or when initialization supplies the
value. An optional field with no initializer retains logical Missing on omission.
Backend mapping must preserve that state or reject; SQL NULL is not an implicit
encoding for both states.

Initialization is exactly one tagged variant:

- `None`: no default or derivation.
- `Default {expression}`: supplies a value only for Missing, never replaces an
  explicit null. The initial default must be a ConstantInteger of the field type.
- `Derived {expression}`: computed from the row; explicit caller assignment is
  rejected. The initial expression must be pure and reference only this resource.
  Its root expression's result_type must equal the destination field's type by
  exact nominal ID. A mismatch is a common-model initialization/type error before
  physical mapping or backend admission, even if the numeric bounds are identical.
  No implicit assignment conversion, widening or narrowing is admitted. A future
  conversion requires an explicit, separately admitted expression variant.

Conflicting default/derived state, omitted presence/nullability, an absent
initializer tag, or an invalid null/default combination is an error. A nullable
field may use None; null defaults require a future explicit constant-null variant
and are unsupported in this first slice.

## Expression records

Every expression has `{id, kind, result_type}` and the operands for its variant.
The closed initial vocabulary is:

- `ConstantInteger {value}`: exact integer inside result_type's domain.
- `FieldValue {resource, field}`: the field belongs to that resource and its type
  equals result_type by nominal ID. Within a derived field it must refer to the
  current resource; cross-resource navigation is not an implicit join.
- `AddChecked {left, right}`: both operands and result have the same bounded
  integer type. Evaluate left then right, add exact mathematical integers and
  return the result if it is inside the declared domain. Otherwise produce
  `ValueOutOfRange`; do not wrap, saturate, coerce to floating point or truncate.

The first arithmetic slice rejects nullable/optional operands unless a future
explicit presence-handling node establishes a value. Failure produces no result;
an operation containing it follows its explicit effect/error/transaction contract.
Unknown operators fail as unsupported; missing or inconsistent operands are
invalid. Physical lowering must prove this behavior or refuse even if the engine
has a similarly named operator.

## Complete model example

The following semantic notation is complete for this slice; it is not a JSON wire
format freeze. All fields are required and nonnullable, so there is no implicit
presence convention. Provenance is shown separately by ID.

```text
format: schema-ir-v0
world: application
types:
  I32 = BoundedInteger(minimum=-2147483648, maximum=2147483647)
resources:
  rows:
    identity: [id]
    fields:
      id:      type=I32, presence=required, nullable=false, initialization=None
      value:   type=I32, presence=required, nullable=false, initialization=None
      doubled: type=I32, presence=required, nullable=false, initialization=Derived(sum)
expressions:
  input = FieldValue(result_type=I32, resource=rows, field=value)
  sum   = AddChecked(result_type=I32, left=input, right=input)
provenance:
  application, I32, rows, id, value, doubled, input, sum:
    source=synthetic-design-fixture, instance=[application,data], bindings={Data.T:I32}
```

Each listed ID has a provenance record with those explicit common values. Registry
keys are the record IDs. No default is implied for id/value and no storage layout
is selected. The model passes common validation for all three plugins; a separate
mapping/admission step may accept or refuse its representation and checked
arithmetic implementation. None of the existing primitive capability probes
certifies that those lowerers exist. The current `derived-scalar.garns` fixture
uses general Integer, so it is not already proof of membership in this bounded
slice; selecting a bounded domain requires evidence, not a compiler guess.

## Common negative conformance cases

Apply each mutation independently to the complete model. Every backend must reach
the same common validation outcome before physical mapping:

| Mutation | Required outcome |
| --- | --- |
| Remove I32.maximum or leave Data.T unresolved | Incomplete-domain/reference error; no artifact |
| Add another valid resource with distinct field IDs, then set input.resource to it while field=value remains owned by rows | Invalid field-owner error; no implicit cross-resource lookup |
| Replace AddChecked with unknown expression kind | Unsupported-expression error; no guessed behavior |
| Give doubled both Default and Derived, or omit presence/nullable/initializer tag | Invalid initialization/presence error; no default convention |
| Add Small=BoundedInteger(0,10) with provenance, change only doubled.type to Small and retain the I32 sum | Common initialization/type error before mapping; no artifact, including when value=12 would produce 24 |
| Add U8=BoundedInteger(0,255) with provenance, change only doubled.type to U8 and retain the I32 sum | Common initialization/type error before mapping; no artifact, including when value=128 would produce 256 |
| Add a distinct nominal I32Twin with the same bounds and provenance, then change only doubled.type to I32Twin | Common initialization/type error before mapping; equal carriers do not permit implicit nominal conversion |

Additional arithmetic oracle: with value=1073741824, evaluating doubled produces
ValueOutOfRange on every admitted backend. With value=12, it produces exactly 24.
This oracle defines semantics for future executable tests; it is not a claim that
the initial profile scaffold evaluates these models today.
