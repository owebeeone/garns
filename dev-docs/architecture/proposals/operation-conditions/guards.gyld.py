"""Native operation conditions. Implementation evidence and an open unit question."""
from gyld import Component, model, use


@model
class GuardEvidence(Component):
    scope = """The owner requested operation preconditions. Grammar already admits one or more expressions in a require section. At 021de70 the executable walker rejected even require { true }. The change checks every expression as Boolean in the operation parameter environment and shares the check with conditional effects. Authority and filtered writes keep their own contexts. This is static checking. Runtime failure and rollback behaviour remain outside this change."""
    evidence = """See native/resolver/tests/operation_preconditions.rs. Exercise ordinary and strict library checking, selected analysis and graph reimport. Retain resource access and lexical binding for existential reads. Check each required relationship hop against its receiver. Reject an unbound alias on import. Keep separate enum and identity domains distinct. For an open component the public contract can establish an integer field type without inventing a selected resource identity."""
    arithmetic = """For guard comparisons, addition of matching integer intents preserves the shared unit. This establishes no range proof for writes. The different_units_are_not_interchangeable test keeps unrelated integer intents distinct. Whether a time point plus a duration yields a time point remains open. An explicit typed function or a specific operator signature could express it. Shared integer storage alone cannot determine that rule."""


@model
class OperationConditions(Component):
    findings = use(GuardEvidence)
