"""Phase 5 | Translation boundaries for defaults and host routing"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """DRAFT following operationsverdict.gyld.py. Owner approved correcting these translations under strict typing. Scope covers the affected public schemas, their mapping evidence and renderer, scoped manifest pins and regression tests. Upstream software, host implementations, compiler, dependencies, test expectations and historical reports stay unchanged in this translation slice."""
    normalization = """Three Open edX Boolean fields keep Django's integer zero as source_literal alongside normalized false. Email and its CourseEmail subtype require a host binding to the identity of user PK 1 in the selected auth resource. Explicit null stays valid. CAPE Task.route maps false to no override, preserving the different meaning of the string false. This is a logical correction, without claims about database driver coercion. See the affected README files and mapping policies for source evidence."""
    storage = """Two OSF CedarMetadataTemplate fields and Plane SocialLoginConnection.medium are required in storage. The models accept None during construction. Require a value by persistence time and count the three unimplemented construction defaults as explicit mapping gaps. OSF Region now binds the WaterButler setting separately from its field. The original OSF renderer pin matched 4ac3f01. Reviewed the intervening bracket syntax change at 45a74c1 and the new default rendering changes for the current manifest. No historical result has been retargeted."""
    runtime = """TenantMind database.py lines 13–18 and 31–35 normalize and select the database at runtime. The host reuses one routing instance per canonical database name and binds that instance's resources separately from the central platform. The translation requires a stable host input and describes one partition. A static module does not implement that runtime registry."""
    gates = """Verify source and stored literal distinctions, typed user binding, required fields, runtime routing, inventory accounting, syntax, and all 26 compiler modes against the 69 diagnostics at 78c0c66. The translation-only scan removes the 22 targeted reports and exposes an unsupported executable reference in TenantMind analysis at persistence.garns line 90. Library checking already rejects that predicate at line 89. Investigate executable predicate references separately. Plane library checking retains four dependent obligations even with zero diagnostics. Neither finding blocks these translation corrections. No phase exit."""


@model
class TranslationDefaults(Component):
    ledger = use(Ledger)
