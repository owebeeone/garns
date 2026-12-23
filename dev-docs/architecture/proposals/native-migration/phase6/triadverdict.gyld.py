"""Phase 6 | Checkpoint following triadqualified.gyld.py"""
from gyld import Component, model, use


class Assessment(Component):
    verdict = """HOLD. Triad-ReviewCode-4.md gives GO and Triad-ReviewState-4.md keeps P2-5 open on GWZ fda4d44a25847c4bc81b8a756991fc4f6d46539e and garns c63ff1a24f17dbdb59d76ba93517b9133664f575. The original five issues and the unvisited-owner rejection are closed. Three correction passes include one local follow-up. The remaining issue involves provider equivalence, with no new architectural cause identified. Do not retire the Python reference."""
    issue = """Mid inherits Base as bb, Child inherits Mid as mid and overrides source S. With the same identity key, K and mid.bb.K pass but bb.K fails E_OVERRIDE_CONTRACT in library checking. The same applies to identity[bb.Rows]. Across 60 synthetic direct and transitive combinations of one through four levels, 22 fail strict checking. Every failure has a written label but omits the outermost direct label. No selected diagnostics in these probes and all 60 selected graphs round-trip. Graph success alone does not establish read coverage. Correct provider comparisons in declaration frames and test all reachable spellings against fresh-provider rejections before acceptance."""
    results = """Release wheel SHA256 e0da9ec1fd2f008106cc0edc3a86fad11bf14c07759e4363ea491a8fc414ccad. Passed 886 Rust release tests, 1448 unit tests, 1429 historical tests with the two fixture corrections in triadrepair.gyld.py, 539 installed tests blocking legacy imports and seven public corpus tests including all 26 application checks. The separate native substitution in 17 named-inheritance tests passed 16. One recursive creation correctly rejected with E_INSTANCE_CYCLE where the old assertion expects E_CREATION_CYCLE. Retain the original oracle until code expectations have been reviewed."""
    replay = """All 1457 historical comparisons verified by route, input, test and Python diagnostics. 728 clean on both sides, 570 matching rejection vectors, 141 differing rejection vectors, 13 Rust-only and five Python-only diagnostic cases. 37 of the 38 targeted calls now agree exactly, plus 17 other corrected vectors. Twelve other rejections changed diagnostic detail. The 54 initial presence differences become 18, including a newly exposed depth-policy difference. The new review counterexample is outside these 1457 pairs."""
    dispositions = """Retain the 16 classifications in triad.gyld.py for separate final disposition. In 15.4 a field rule now survives graph publication, mutation and reimport. Preserve this support while keeping E_COLLECTION_CONTRACT for 15.1–3 where bounds, subsets or byte limits would disappear. For 92.5 the earlier reference stops at 32 revisits. Under Quality R4 the native check rejects at a low configured depth and accepts at 128 and 65536. Do not reintroduce the old cap."""


class Boundaries(Component):
    numeric = """192 generated fractional comparisons in ordinary and strict modes matched independent rational enumeration. Grid proofs avoid binary rounding. A nonzero positive decimal shift above 65536 or an exponent outside signed 64 bits leaves the proof unavailable. No codec behavior follows from catalogue checks."""
    selected = """All five historical accepted renamer analyses are complete and reimport identically. List projection, resource identity projection and field rule controls publish and round-trip. The selected generic identity wrapper in 10.1 remains incomplete. A probe discharging its open obligation reached an unsupported alias publication path. Preserve the obligation until graph transport is established. The open declarations in 90.1 and four numeric chain checks retain pending generic inputs. Selected representation mappings, overlays and copies remain outside this library admission change. The 21 supplemental selected outcomes in bodiesverdict.gyld.py are unchanged. Plan selected publication separately before claiming route equivalence."""


@model
class TriadVerdict(Component):
    assessment = use(Assessment)
    boundaries = use(Boundaries)
