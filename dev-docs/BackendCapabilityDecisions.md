# Backend capability decisions

## Required nullable fields: expected adapter difference

Operator-confirmed decision, 28 October 2026: rejection of required-nullable
fields by the current PostgreSQL physical adapter is **expected behavior**.
It is not an open adapter defect or a requirement to add presence encoding now.

Required means the field must be supplied; nullable means an explicitly supplied
value may be null. MongoDB's validator enforces both. Ordinary nullable PostgreSQL
columns accept omission as NULL, so this adapter refuses the representation rather
than silently weaken the required-presence contract. This decision concerns the
current lowering/physical representation, not a claim that PostgreSQL could never
support it through an additional representation or controlled write interface.

Existing regression coverage in `tests/test_live_migrations.py` records both
expected results:

- `test_required_nullable_representation_is_rejected_before_bootstrap`: PostgreSQL
  refuses before publishing a table or state marker.
- `test_required_nullable_field_distinguishes_omission_from_explicit_null`:
  MongoDB accepts explicit null and rejects omission.

No compiler, adapter or test change is required by this clarification. Historical
review reports remain unchanged: they describe the earlier false admission that
was corrected, not an outstanding demand to implement this representation.
