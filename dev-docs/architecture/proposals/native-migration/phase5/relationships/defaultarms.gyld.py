"""Phase 5 | DefaultArms"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """DRAFT following expressionverdict.gyld.py and carrierrules.gyld.py. Owner approved letting zero select the uniquely applicable ExactNumber arm while preserving range and scale, and admitting empty stored text when the declared length bound permits it. Preserve optionality and defaults. Rust stored default checker, internal sharing of existing expression proofs, synthetic tests and review records only. Applications, parser, Python product, dependencies and SQL are reference only. No Phase 5 exit or publication changes."""
    evidence = """At 6c27902, two modes report 26 KubeRiva defaults via SqlNumericValue in relational.garns and four OSF defaults via BoundedLowercaseEmailText254 in schema-types.garns. OSF bc997fb7aed9eee273cb941191d07e25d66024ff osf/models/institution.py:116 and institution_affiliation.py:25 retain blank defaults. Only sso_mail allows null. osf_tests/test_institution.py:76 verifies blank and api_tests/institutions/views/test_institution_auth.py:1500 verifies absence. No email syntax inference or conversion of blank to null."""
    rules = """Prove a numeric literal can select intrinsic ExactNumber against disjoint arms. Do not select among competing numeric carriers. For guarded intents reuse resolved singleton narrowing and prove signed literal comparisons and decimal power-of-ten divisibility under conjunction without binary conversion. Prove built-in length comparisons on decoded text literals for intents over Text formats. No external codec execution, general constraint interpreter, changes to template admission or new rounding. Unknown shapes retain previous path."""
    gates = """Repeated library and selected positive and negative controls. Compare all 26 reports to 180 diagnostics at 100 locations. Run release native, unit, clean installed, fixture tests and independent Code and State reviews. Preserve existing graph limitations and other application failures."""


@model
class DefaultArms(Component):
    ledger = use(Ledger)
