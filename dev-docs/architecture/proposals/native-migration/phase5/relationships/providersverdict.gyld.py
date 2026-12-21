"""Switch decision on providers.gyld.py with Providers-Review reports and Providers-RemPlan."""
from gyld import Component, model, use


class Resolution(Component):
    status = 'Focused GO at GARNS a5242f7f6c18331121ac6012fd370fbd8611f6cc and GWZ fcd62bceb751108eeec75fc10076c03b3c0f545e. Both peer-blind reviewers passed 97 focused tests each. Round one at cece13b found one local Code P2 on transitive world import. Round two closed it on both axes after one importer correction. No known escapes.'
    verification = '1136 Python unit tests, 834 reviewed variadic cases. 154 blocked-import tests on a clean macOS arm64 CPython 3.13.12 installation of the release wheel SHA256 0723c3c49f3e6da223f83f94f0db85a98d8dafb3040e18796a56ee3e8a367fe8. Previous 31 publication failures across 27 methods passed the adapted live and JSON harnesses. Historical setup and internal Symbol prelude excluded as in publication/verdict.gyld.py.'
    open = 'Broader clean-install probes redirected analysis to checked snapshots and parser helpers and value imports to the thin public route in memory. 100 of 101 methods passed across analysis, references, renamer mapping, PostgreSQL probe, native graph and backends. Backend fixture test stopped at atomic-writes.garns. Separate check and analyze on derived-scalar.garns also reject unchecked derived bodies. State noted path alias d.Rows as rr publication failure. See providers.gyld.py for further limits. No whole-phase acceptance.'


@model
class RelationshipProvidersverdict(Component):
    resolution = use(Resolution)
