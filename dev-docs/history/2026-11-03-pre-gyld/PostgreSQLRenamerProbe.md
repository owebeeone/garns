# PostgreSQL renamer process probe

28 October 2026. Disposable integration experiment, not production acceptance.

## Exercised cycle

`test_renamer_round_trip_and_explicit_path_reconciliation` in
`tests/test_postgresql_probe.py` uses one Data creation with a Rows resource and
id/value fields. It generates the existing frontend proposal, simulates explicit
acceptance, then passes its selected table/column names into the PostgreSQL probe.
The accepted mapping validates. Renaming the creation from left to renamed
produces three unresolved old entries and three unmapped new entries. An explicit
path reconciliation preserves all old object anchors and physical values. The
resulting SQL is byte-for-byte identical to the original SQL.

The test's accepted-state transition and path replacement represent user review
decisions; neither is an automatic reconciliation algorithm. This test does not
validate a physical database baseline or apply a migration.

## Holes exposed

- The existing proposal producer inventories frontend relations and fields. It
  does not inventory the physical objects actually selected by the backend.
- The closed naming contract admits table/column properties only. Schema,
  index, primary/foreign/check constraint and function roles are absent.
- The probe still lets PostgreSQL choose primary-key constraint/index names.
  Complete name accounting requires explicit names for these emitted objects.
- Existing renamer validation resolves one mapping per logical object, preventing
  several physical roles attached to the same object. Generated helper objects
  need explicit owner/role identities, not invented GARNS declarations.
- The test's glue reads proposal entries and supplies physical mappings manually;
  there is no production adapter for accepted mappings into the lowerer.
- The frontend naming policy proposes lowercased flattened names, while the SQL
  probe accepts explicitly chosen quoted names. A single backend-owned naming
  policy must supply the SQL and proposal consistently.
- A proposed mapping is not a verified applied baseline. Database marker and
  structure checks remain separate and unimplemented in this probe integration.

## Next contract change

Have the backend report all selected physical objects and names, each addressed
by a logical owner plus physical role and an accepted continuity anchor where
available. The renamer proposal must retain unmatched old entries and distinguish
new suggestions from accepted mappings. Both the SQL emitter and proposal emitter
must consume that same selection. Extend validation to the full role vocabulary
and actual PostgreSQL namespaces before claiming complete proposal support.
