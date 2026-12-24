"""Phase 6 | GraphClose review checkpoint after graphpositions.gyld.py."""
from gyld import Component, model, use


class Checkpoint(Component):
    status = """Open. GraphClose-ReviewCode-4.md and GraphClose-ReviewState-4.md both report NO-GO for GARNS 2cf3636643cf4724474b9267267ed6995c766889 at GWZ d109b896ab10d2823cad6c44ed33a51526ab11e3. Four reviews including three local corrections. No acceptance or push."""
    coverage = """Five originally failing application graphs now complete. All thirteen public applications resolved and reimported with byte-identical JSON under the installed release wheel. Seven public tests including all 26 command checks passed. Inspection counts unchanged. Unit 1287 and isolated legacy 354 passed. Overlapping installed replays passed 443 migration tests and 454 route tests. Native release workspace excluding separately wheel-built parser extension passed 1260 including the structure lint and 13 context_graphs cases. One load-sensitive timing probe ignored by default. The wheel and source passed native boundary validation. All 102 growth pairs and ordering output matched retirement. Local cold check and analyze medians about 73 ms, repeated 2.33 and 2.71 ms."""
    remaining = """Review closed the detached nested provider defect and confirmed rejection of direct, missing and permuted local bindings. P2-1 persists when inner bindings and the query are redirected together for a component captured from an outer module. Both reviewers reproduced a mismatch with the enclosing creation. Compare captured formal identity and actual to their declaring ancestor, preserving valid nested round trips. Exercise both generic and non-generic inner cases in a further focused review. Existing graph records appear sufficient. This blocks accepting graph ownership validation."""


@model
class GraphCloseVerdict(Component):
    checkpoint = use(Checkpoint)
