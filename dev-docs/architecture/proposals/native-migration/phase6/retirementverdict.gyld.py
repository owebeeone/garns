"""Phase 6 | Retirement decision after retirementrepair.gyld.py."""
from gyld import Component, model, use


class Withdrawal(Component):
    scope = """Accept the owner-directed withdrawal at GARNS 6e11839062d021fc2db83fc27d94a6b25d1c38db and GWZ 1dd1b1eab2481cc5ca87ee99a6ced3c8589fbd4a. Retirement-ReviewCode-2.md and Retirement-ReviewState-2.md both GO. Both distinct discovery and replay findings closed. See retirement.gyld.py for the four dispositions and archived sources. This accepts removal only. Keep wider Phase 6 acceptance open for findings below."""
    tests = """All 1286 unit tests passed, preserving all 1278 retained IDs and adding eight. Separate legacy group passed with the original 354 IDs. Seven application tests passed including 26 check and analysis outcomes. Selection counts unchanged at 1495 with 2101 references and zero diagnostics. The fresh release wheel SHA256 73acb5fe60a8ca62c187aec7b340b5b1cd51ee9d32545790e126932579ddb194 passed source and package boundary checks. 443 installed migration tests passed with legacy imports blocked. An overlapping historical switch replay passed 454 installed tests after supplying its test-only exit_profiles helper, adjacent backend fixtures and the wheel site path for the no-site subprocess. Missing and stale extension environments returned status 2 for parse, check and analyze. No runtime legacy fallback."""
    timing = """Phase 5 measure.py on the same machine with the prior installed wheel d9eeb802864015f1ce5615fffa09cb7fe20e027134a6086754b99a8905336a19 then the retirement wheel. Cold check median 75.61 to 71.15 ms and analyze 70.92 to 70.42 ms. Repeated command medians 2.27 to 2.25 ms and 2.81 to 2.69 ms. Local samples only. All 102 original growth pairs passed with 60 metrics per size using the resolver-execution phase4 driver and original plan digest. All eight resolver_slice orders controls passed at both sizes in six orders. Parser scaling passed in unit tests. No speed claim or new threshold."""


class Followup(Component):
    graphs = """Separate installed-wheel check for each public application main.garns via resolve_garns, to_json, from_graph_json and byte comparison on re-export. Identical outcomes before and after removal. Eight complete round trips. B2B Outreach, OSF and Documenso fail import for redirected qualified query selection. TenantMind fails import for callable use as data context. Open edX fails resolution for missing retained field type. This limits whole-application graph use despite successful check and analysis. Reproduce the three categories with synthetic inputs and compare publisher and importer ownership, callable classification and field retention before widening support. Do not bypass validation. These pre-existing gaps do not require keeping the Python compiler."""
    conformance = """The unchanged native workspace still needs the archived causal contract at its former path for the conformance crate. Used a disposable copy with the exact SHA256 verified per phase1/inventory.gyld.py. Release cargo test workspace excluding the separately built parser binding, no-fail-fast, reported 1253 passed, one ignored timing probe and one failing source structure lint. The tree lint flags unchanged engine file and function sizes, glob imports and unreachable code among other findings. No native changes versus the retirement parent. Repair the fixture path with pin verification and review the structural violations separately before claiming a green workspace. Neither prevents building the production wheel or removing the old compiler."""


@model
class RetirementVerdict(Component):
    withdrawal = use(Withdrawal)
    findings = use(Followup)
