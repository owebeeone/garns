# Component transport design verdict

Status: **accepted at root `5b2d54a39b7d7c8d25efb60f3cebe56e522aca00`, GARNS `f07930e9976830749d69a5a48155618d95c34eea`, Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a` after ReviewConsistency-2.md and ReviewSafety-2.md both reported GO; this accepts the component transport design only.**

Object: Resolver-Application-ComponentTransport-DRAFT.md at that exact tuple. Substantial uncommitted native and Python implementation was explicitly excluded from review. Neither source acceptance nor phase-three completion is claimed.

Two merged document remediations were required. Both original axes converged on missing lookup continuation and failure/completeness semantics; Consistency also found coordinate-dependent identity. Replacement reviewers independently closed these after the first correction. Safety found a bounded inventory-completeness omission, corrected by exact metadata-derived ordered inventory closure in remediation two. Both replacement axes retraced the original counterexamples and returned GO, classifying the final correction as bounded and establishing no new architectural root.

Implementation may now change the GARNS-owned graph schema, checked-in generated Rust/Python transport/runtime, publisher, importer and immutable views to realize this design, with specified live/imported parity and corruption tests. Use the pinned repository Taut compiler without upstream changes. Grammar/parser behavior and dependencies remain reference-only. V1 behavior remains unchanged; v2 explicitly carries the additional metadata and must not be downgraded lossily.

The source implementation requires its own settled-tree review and executable acceptance gates. Decimal/null transport, remaining native semantic coverage, naming continuity and production consumer activation remain separately unfinished phase-three work.
