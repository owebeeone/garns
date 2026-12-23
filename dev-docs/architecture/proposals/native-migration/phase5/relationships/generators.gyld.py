"""Phase 5 | Tactical RMM inventory generator reproducibility"""
from gyld import Component, model, use


class Ledger(Component):
    authority = """DRAFT for review after readgateverdict.gyld.py. The owner authorized repairing the two generators, checking their outputs, updating their checksums and rerunning tests. Scope includes the shared CAPE emission path, public evidence index, isolated regression and review evidence. Keep all reviewed generated artifacts, external sources, compiler, dependencies and historical evidence unchanged."""
    history = """The two Tactical RMM entries in coverage.json at b5910bd match scripts before 1961199, which changed backend selectors. The original MeshCentral writer also used obsolete validation input and generic syntax. The selector still emitted an obsolete assembly and placed the world definition in CAPE deployments and 42 mappings instead of the exported instance. Follow the reviewed outputs, including backend choices and authority paths."""
    reproduction = """In separate scratch copies run mesh_provider_inventory.py then select_inventory.py with tacticalrmm and cape. Two passes including the existing external license digest reproduced both tracked directories byte for byte. Only then update the two current evidence hashes. Independently verify every listed artifact. The synthetic regression recreates both GARNS files from scratch and compares inventories and mappings after replay using a stand-in license digest. It does not assert that an external source inventory can be reconstructed from nothing."""


@model
class Generators(Component):
    ledger = use(Ledger)
