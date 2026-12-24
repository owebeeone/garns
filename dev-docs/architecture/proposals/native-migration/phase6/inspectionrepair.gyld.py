"""Phase 6 | Inspection remediation after inspection.gyld.py."""
from gyld import Component, model, use


class Revision(Component):
    authority = """The owner requires Python implementation checks to stay active in a separate legacy suite and observable behavior to move to Rust. This updates inspection.gyld.py after member 66b2ab5bafedc3ab1a8974dc826c233b43bb09e5. See Inspection-RemPlan.md and Inspection-ReviewCode.md and Inspection-ReviewState.md. Change only repository tests, inspection, test discovery and audit tools, review evidence and the workspace pin. No removal, compiler change, package API or new dependencies."""
    discovery = """Run tools/run_tests.py unit legacy on the intact tree. The legacy group and all retain the 31 reference-dependent modules and helper. Preserve historical parity capture and template probe discovery across both directories. Compare combined IDs with the prior checkpoint, including duplicates. Rehearse tools/run_tests.py unit without the old packages and compare to intact unit discovery. The 354 legacy tests remain active until explicit retirement. Separating files does not establish equivalent coverage."""
    selection = """Follow local world creations and qualified inherited resources. Include required relationship declarations and optional modifiers. Reject incomplete checks even when a selected generic build yields a concrete instance. On the public corpus compare 1495 selected entries and 2101 references. The additional 48 required references plus 46 optional references relative to the legacy audit were checked against source fields and target names in B2B Outreach. No application material is included."""
    limits = """See inspection.gyld.py Remaining.gaps. test_native_diagnostic_evidence checks native positions, related declarations, application selection and corrected controls. Rejection reasons and all shared creation sites are still unavailable in those reports. Preserve the original tests. Before retirement resolve diagnostic fidelity and complete the behavior inventory of mixed legacy modules. Discovery independence alone cannot close the retirement gate."""


@model
class InspectionRepair(Component):
    revision = use(Revision)
