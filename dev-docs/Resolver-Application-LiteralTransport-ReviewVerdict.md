# Authored literal transport design verdict

Status: **accepted at root `09c87c78a74a94994f02c1664e719656eb9423be`, GARNS `96d92c68ced70a2b617ab158cef192633c0db994`, Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a` after ReviewConsistency.md and ReviewSafety.md both reported GO; this accepts the literal transport design only.**

Object: Resolver-Application-LiteralTransport-DRAFT.md and its linked NumericLiteralTransport finding at that tuple. This is a separate object from the accepted component metadata design. Both literal reviewers reported zero findings in the initial round; no remediation was required. Dirty component/report/runtime/Python source was explicitly excluded. No source acceptance or production cutover is claimed.

Implement the localized GARNS graph literal payloads, exact validation/materialization and genuine native null identity/assignability needed for existing consumer parity. Preserve NUMBER runtime Integer typing, Decimal tuple scale and lazy out-of-range accessor behavior, present null versus absent/no-value, and existing digit-only root/template constant admission. Coordinate one final v2 schema with component metadata; no independent incompatible v2 allocation or lossy downgrade. Upstream Taut, parser/grammar behavior and dependencies remain reference-only.

Executable acceptance requires the draft's native/Python/JSON/CBOR and malformed/category-confusion matrix, followed by settled-source review. The original finding is a confirmed coverage limitation until that implementation passes; its design approval does not retroactively fix the source.
