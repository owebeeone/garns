"""Phase 5 | Public read acceptance and timing checkpoint"""
from gyld import Component, model, use


class Ledger(Component):
    outcome = """See readgate.gyld.py. GARNS 18def36b6961c3ce598618dcac599101a5dd5a3c and GWZ af9aecc5895427122399b7d6f66ed3a0045c1c36. ReadGate-ReviewCode.md and ReadGate-ReviewState.md independently approved the owner-directed test correction without findings. The release from providerreadsverdict.gyld.py is unchanged. In the isolated installation all 13 library and 13 selected analysis checks passed, including the original CLI status and coverage expectations. Synthetic failures for unproved instances, mismatched counterparts and pending checks were rejected. The reviewed change covers public application read acceptance only."""
    timing = """Same output validation and measurement setup as providerreadsverdict.gyld.py. Three batch medians in ms. Cold check 67.403, 66.474, 66.618 and cold analysis 67.418, 68.677, 68.212. Repeated check 2.005, 2.024, 1.959 and analysis 2.349, 2.350, 2.336. Parser process CPU best of three at 4096 and 16384 elements measured 18.897 and 85.225 ms, ratio 4.51 below 8. Existing growth and order results remain applicable. Separate resolver timings, cross-host controls, full route evidence and whole-phase acceptance remain open."""
    followup = """Additional corpus module run exposed a temporary symlink lookup failure for the nested Open edX capture probe, which passed at the actual member path. Separate confirmed inventory failure at corpus_tests/test_public_applications.py in test_comprehensive_accounting_and_selected_resource_families. Tactical RMM mesh_provider_inventory.py and select_inventory.py hashes in examples/public-applications/coverage.json both match the parent of 1961199. That commit changed backend selector emission. Both mismatches predate this change. Direct semantic audit passed including discovery, counts and selected resources. The broader evidence check remains blocked. Review the generator change and reproduce its evidence before explicitly superseding any pin. No historical pins or examples changed."""


@model
class ReadGateVerdict(Component):
    ledger = use(Ledger)
