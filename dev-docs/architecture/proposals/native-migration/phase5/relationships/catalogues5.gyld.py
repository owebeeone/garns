"""Phase 5 | Representation catalogues without mappings"""
from gyld import Component, model, use


class Ledger(Component):
    scope = """Candidate following formatobjectverdict.gyld.py. The five library failures cover four TacticalRMM declarations and one CAPE declaration. All contain only empty backend blocks. Changes cover Rust resolver validation and synthetic tests. Applications, grammar, Python product, dependencies and SQL remain reference only."""
    basis = """garns/grammar.lark permits zero backends and zero mappings per backend. garns/frontend/representations.py catalogue checks a static label before iterating mappings. Native declaration collection already checks backend_decl paths through owns_static_paths and static_paths. The library visit accepts a backend only when its sole child node is a path. This preserves static path errors and leaves defaults and layouts unsupported. No provider resolution, carrier admission or codec proof follows from an empty declaration."""
    evidence = """native/resolver/tests/representation_catalogue.rs passed strict library checks for no backends, one backend and multiple backends including a dotted label. An applied label gave E_STATIC_PATH. A mapping after an empty backend and a layout each retained E_NATIVE_REPORT_UNSUPPORTED. A local library probe over TacticalRMM and CAPE found no remaining catalogue diagnostics. Other resolver work was concurrent. No phase exit or independent approval claimed."""


@model
class CataloguesFive(Component):
    ledger = use(Ledger)
