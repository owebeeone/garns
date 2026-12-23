"""GARNS documentation site | Plan review checkpoint"""
from gyld import Component, model, use


class Disposition(Component):
    accepted = """Accepted for planning only. DocumentationSite-ReviewConsistency.md
and DocumentationSite-ReviewSafety.md independently returned GO on
documentation-site.gyld.py at GARNS 3271eed5a8a9b28cc0ff15562daa71a3f75eac27
and GWZ b05ff141112f31f349301b071687550285a57e98. One review round, no blocking
findings, no remediation rounds. Both reviewers identified the need to verify
the availability of guide material before reuse. The owner authorized the plan
and review commits. Site development and publication remain separate decisions."""
    followup = """Safety P3-1 remains a nonblocking example-authoring follow-up.
Temporary directories can inherit a real connection. Prefer checking write examples
without execution. If execution is authorized, provision an isolated disposable
database with synthetic data, ignore inherited connection settings and refuse to
execute when isolation is uncertain. Test with a second disposable decoy target
configured as the default. Confirm that only the intended target changes.
No write examples were executed during this review."""


@model
class DocumentationSiteVerdict(Component):
    disposition = use(Disposition)
