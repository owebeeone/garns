"""Phase 6 | Inherited contract remediation following triad.gyld.py"""
from gyld import Component, model, use


class Record(Component):
    evidence = """Triad-ReviewCode.md and Triad-ReviewState.md identify five separate defects at cf821cf1. Triad-RemPlan.md maps their six findings to control pairs. Retest both library checking and selected analysis on the corrected native implementation."""
    fixtures = """Two synthetic native tests used an unnamed inherited branch for concrete storage. Their intended checks concern distinct instance identities and reference paths. The earlier Python validator frontend/inheritance.py validate_aliases and the named inheritance negative controls require an explicit name at instantiation. Retain this historical rule for parity, including ordinary builds, pending any different owner decision. Use as stored in both examples, retaining unqualified lookup and asserting both distinct qualified paths. No change to the Python compiler, the 1457 source comparisons, application data or runtime. The retained historical test tree differs only by the same two test fixtures. The earlier unmodified run records both failures."""


@model
class TriadRepair(Component):
    record = use(Record)
