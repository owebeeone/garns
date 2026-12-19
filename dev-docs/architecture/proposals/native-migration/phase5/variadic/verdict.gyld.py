"""Variadic checkpoint linked to result.gyld.py and ../publication/verdict.gyld.py."""
from gyld import Component, model, use


class Disposition(Component):
    status = 'NO-GO at GWZ d0b598b0ab1cec86d00343f8a69a54eb6a108d14 and GARNS 18c0045a9eba3028a93146e5d2091034f39e904a. Variadic-ReviewCode-4.md and Variadic-ReviewState-4.md independently block acceptance. All three named rows pass on this candidate. No advance of accepted scope.'
    boundary = 'The owner ruling in result.gyld.py covers the three named scheduler_variadics rows and diagnostic provenance. It leaves language semantics and depth policy unchanged. The broader Switch remains on hold, including the other conformance gaps and outstanding parity and performance evidence. No migration Phase 6 authority.'
    process = 'Four peer-blind Code and State rounds. Read Variadic-ReviewCode and Variadic-ReviewState reports in this directory, unnumbered then -2, -3 and -4, with Variadic-RemPlan through -3. Replacement pairs checked the changed call paths and replayed earlier findings. The last correction used the local-only exception. No further remediation in this loop.'


class Ledger(Component):
    baseline = 'GWZ 861be648c2bcf7337a21d47dbb514d8014e39fb3 and GARNS b3c27ed141bccc94535ef8ae9649fd621371bda9. Local commits only. No known release escapes.'
    first = '52dbf9e / a00e25f. NO-GO. Three P2 reports, two distinct defects. Both axes found lost inherited callers. Code also found invalid empty-application advice for required arguments. A separate Rust unit exposed diagnostic lookup on an opaque test fault. Corrected the guard. A coarse clock test failed during concurrent wheel construction. Retained the threshold and reran separately.'
    second = 'eee9185 / fe3bd6f. NO-GO. Original findings closed. Three local P2s in inherited nested constructor leaves, enclosing module bindings and relative module-formal paths. Preserved the capture through ordinary and compressed binding views.'
    third = '862c8d7 / 13fe0a3. NO-GO. Earlier findings closed. Three local P2 reports, two distinct defects. Both P2-4 findings concern an inherited alias returning a module formal. Code P2-5 concerns a relative path encountered after forwarding. Project the actual child view and retain relative inputs at each hop. Added inherited formal-to-formal controls after reproducing the same loss there.'
    final = 'd0b598b / 18c0045. Prior findings closed. Code P2-6 and State P2-5 are the same local defect. Eleven P2 reports over four rounds, eight distinct review defects, one still open. No P0, P1 or P3 reports.'
    blocker = 'In native/engine/src/db/capture.rs at 184 to 187 inherit_capture retains only direct captures when carrying enclosing bindings onto a nested module. A module formal can itself contain a captured pack. The nested member then loses the caller and Ys hop. The library collapses distinct failures into one. This violates original argument attribution even though the three requested cases pass.'
    reproduction = 'Independently repeated both final reports with release extension and clean wheel. Both orders, live and JSON, return 80 twice instead of 220 and 246 for H[M].I.Q.R and 224 and 248 for H[M].I.R. Library returns one 80 for each pair. Direct Base controls report 225 and 257, and 229 and 259, respectively. See final reports for sources.'
    decision = 'Recommend a separately authorized correction preserving enclosing module binding views across lexical descent, with both reproductions and direct controls as regressions. Recheck that inheritance and direct selection retain the same origin chain without changing semantic proofs. The alternative is explicit owner acceptance of this diagnostic limitation. Neither is assumed.'


class Verification(Component):
    native = '568 release tests passed with cargo test --locked --offline --release -p garns_engine -p garns_resolver --tests --no-fail-fast, including the coarse clock and the opaque fault regression. Depth limits 4, 5 and 6 anchor to columns 112, 132 and 152. Good and completed reads remain reusable in the same session. The tested source snapshot matched every changed product and test path. The temporary build supplied the existing causal contract at its historical include location. No tracked dependency changes.'
    cases = 'native/conformance/phase6/variadic.py --replay passed 834 cases under the recorded order classes with cold and warm passes. Historical selection remains 831 reviewed and 155 gaps. The overlay leaves 152 gaps including 27 superseded captures. No Python variadic oracle.'
    public = 'Full Python unit run passed 1108 tests. The focused graph and library run passed 29 tests. The final review probes are additional counterexamples outside these passing suites.'
    wheel = 'Clean CPython 3.13 macOS arm64 abi3 wheel SHA256 bfb338cab5682a0314106edc728bffb1427ff5a4f60fbf6c2475d3ac64469749 passed 127 tests including 22 fixtures with Lark, frontend, values and legacy graph adapter imports blocked in the test process. Separate analysis_fixtures/main.garns smoke parsed and analyzed both targets. As expected by test_library_world_obligations, whole-library check reported two E_WORLD_INCOMPLETE diagnostics at 16 and 22 and four dependent obligations. No wider parity claim.'
    diagnostic = 'The command garns check --diagnostic-format jsonl --json on the synthetic forwarding source exited 1 with byte-identical stdout and stderr for cache disabled, cold and warm. E_ARGUMENT_KIND points to 1:348. Related columns are 229, 330, 93, 1, 184 and 219. JSONL retains the existing declaration label prefix on notes. The graph preserves ordered owners, receiving parameter, family, pack and forwarding site in A-first, F-first and D-only runs.'
    historical = 'The historical reviews.tsv, captures, graph fixtures and switch-goldens.tsv are unchanged. Keep the prior application offset adjustment. In the live forwarded-family fixture the corrected message, primary, related origins and resulting diagnostic ID and root reference change together. Historic JSON still round-trips unchanged. See result.gyld.py Decisions for the separate evidence and reasoning on each row.'


@model
class VariadicVerdict(Component):
    disposition = use(Disposition)
    ledger = use(Ledger)
    verification = use(Verification)
